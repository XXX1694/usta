use std::path::{Path, PathBuf};

use ade_core::forge::{Followed, PrStage, Repo};
use ade_core::veil::{Values, without_keys};
use ade_core::{Lack, SessionId, StoreAsk};
use ade_forge::Draft;
use gpui_kit::{AppContext as _, Context, Task};

use super::PrDeed;
use crate::cockpit::Cockpit;
use crate::forge::{WayIn, closes};

const MOST_COMMITS: usize = 50;
const MOST_TEMPLATE: usize = 16 * 1024;
const CLOSING: [&str; 9] = [
    "close", "closes", "closed", "fix", "fixes", "fixed", "resolve", "resolves", "resolved",
];
const TEMPLATES: [&str; 5] = [
    ".github/pull_request_template.md",
    ".github/PULL_REQUEST_TEMPLATE.md",
    "pull_request_template.md",
    "PULL_REQUEST_TEMPLATE.md",
    "docs/pull_request_template.md",
];

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Drafted {
    pub repo: Repo,
    pub draft: Draft,
    pub bases: Vec<String>,
    pub secrets: Values,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Drafting {
    Here(Box<Drafted>),
    Needs(Repo, WayIn),
    OnThePage,
}

fn plain_file(root: &Path, name: &str) -> Option<PathBuf> {
    let home = root.canonicalize().ok()?;
    let path = home.join(name);
    let is_whole = path.canonicalize().ok()? == path;
    let is_a_file = std::fs::symlink_metadata(&path).is_ok_and(|about| about.is_file());
    (is_whole && is_a_file).then_some(path)
}

fn template_in(root: &Path) -> Option<String> {
    let mut texts = TEMPLATES
        .iter()
        .filter_map(|name| std::fs::read_to_string(plain_file(root, name)?).ok());
    texts.find(|text| !text.trim().is_empty() && text.len() <= MOST_TEMPLATE)
}

pub(crate) fn body_of(
    subjects: &[String],
    template: Option<String>,
    closes: Option<String>,
) -> String {
    let listed = match subjects {
        [] | [_] => String::new(),
        many => {
            let lines = many.iter().map(|subject| format!("- {subject}"));
            lines.collect::<Vec<_>>().join("\n")
        }
    };
    let template = template.unwrap_or_default().trim().to_owned();
    let parts = [listed, template, closes.unwrap_or_default()];
    let parts: Vec<String> = parts.into_iter().filter(|part| !part.is_empty()).collect();
    parts.join("\n\n")
}

pub(crate) fn holds_a_key(draft: &Draft, secrets: &Values) -> bool {
    let holds = |text: &str| {
        let shown: Vec<&str> = text.lines().collect();
        secrets.veiled(text).is_some() || without_keys(text) != shown.join("\n")
    };
    holds(&draft.title) || holds(&draft.body)
}

fn is_a_word_that_closes(word: &str) -> bool {
    let word = word.trim_end_matches(':').to_ascii_lowercase();
    CLOSING.contains(&word.as_str())
}

pub(crate) fn issue_closed_by(body: &str) -> Option<u64> {
    let words: Vec<&str> = body.split_whitespace().collect();
    words.windows(2).find_map(|pair| {
        let number = pair[1].strip_prefix('#')?;
        let number = number.trim_end_matches(['.', ',', ';']);
        number
            .parse()
            .ok()
            .filter(|_| is_a_word_that_closes(pair[0]))
    })
}

impl Cockpit {
    pub fn drafts_a_pr(&self, session: SessionId, cx: &Context<Self>) -> Task<Drafting> {
        let known = self.state().session(session);
        let git = known.and_then(|known| self.git_of(known));
        let (Some(known), Some(git), Some(doors)) = (known, git, self.doors()) else {
            return Task::ready(Drafting::OnThePage);
        };
        let place = git.repo.clone().zip(git.snapshot.branch.clone());
        let (Some((repo, branch)), Some(base)) = (place, git.base.clone()) else {
            return Task::ready(Drafting::OnThePage);
        };
        let rules = self.rules_of(&repo).cloned();
        let title = known.shown_title().to_owned();
        let root = known.project_root.clone();
        let issue = self.issue_of(session).filter(|link| link.id.repo == repo);
        let closing = issue.map(closes);
        cx.background_spawn(async move {
            let door = doors.door(repo.kind);
            let rules = door.and_then(|door| rules.map_or_else(|| door.rules(&repo), Ok));
            let rules = match rules {
                Ok(rules) if rules.is_fork => return Drafting::OnThePage,
                Ok(rules) => rules,
                Err(lack) => {
                    return match WayIn::out_of(&lack, &*doors) {
                        Some(way) => Drafting::Needs(repo, way),
                        None => Drafting::OnThePage,
                    };
                }
            };
            let subjects = ade_git::subjects_since(&root, &base, MOST_COMMITS).unwrap_or_default();
            let title = match subjects.as_slice() {
                [only] => only.clone(),
                _ => title,
            };
            let usual = Some(rules.base).filter(|usual| !usual.is_empty());
            let mut bases: Vec<String> = usual.into_iter().chain([base]).collect();
            bases.dedup();
            let draft = Draft {
                branch,
                base: bases.first().cloned().unwrap_or_default(),
                title,
                body: body_of(&subjects, template_in(&root), closing),
                is_draft: false,
            };
            let secrets = ade_git::secrets_of(&root);
            Drafting::Here(Box::new(Drafted {
                repo,
                draft,
                bases,
                secrets,
            }))
        })
    }

    pub fn create_the_pr(
        &mut self,
        session: SessionId,
        drafted: Drafted,
        cx: &mut Context<Self>,
    ) -> bool {
        let known = self.state().session(session);
        let git = known.and_then(|known| self.git_of(known));
        let is_sent = git.is_some_and(|git| {
            let own = format!("origin/{}", git.branch_label());
            git.snapshot.ahead == 0 && git.snapshot.upstream == Some(own)
        });
        let root = self
            .state()
            .session(session)
            .map(|it| it.project_root.clone());
        let (Some(doors), Some(root)) = (self.doors(), root) else {
            return false;
        };
        if !self.begins_a_deed(session, PrDeed::Creating, cx) {
            return false;
        }
        let Drafted { repo, draft, .. } = drafted;
        let begun = Followed {
            repo: repo.clone(),
            branch: draft.branch.clone(),
            number: None,
            stage: PrStage::Creating,
            seen: None,
            read_at: None,
            lack: None,
        };
        let followed = Some(Box::new(begun));
        self.write_the_prs(vec![StoreAsk::Pr { session, followed }], cx);
        let server = repo.clone();
        let made = cx.background_spawn(async move {
            if !is_sent && let Err(error) = ade_git::push(&root) {
                tracing::warn!(kind = %error.in_short(), "the branch was not pushed before its PR");
                return Err(Lack::Moved);
            }
            doors.door(repo.kind)?.create(&repo, &draft)
        });
        cx.spawn(async move |this, cx| {
            let made = made.await;
            this.update(cx, |this, cx| {
                if matches!(
                    made,
                    Err(Lack::NoSignIn | Lack::SignInExpired | Lack::NoProgram)
                ) {
                    this.forge.deeds.forgets_the_rules_of(&server);
                    this.read_the_rules(&server, false, cx);
                }
                this.pr_was_made(session, made, cx);
            })
            .ok();
        })
        .detach();
        cx.notify();
        true
    }
}

#[cfg(test)]
mod tests {
    use ade_core::veil::Reading;

    use super::*;

    #[test]
    fn the_body_lists_commits_only_when_there_are_several() {
        let subjects = |all: &[&str]| all.iter().map(|it| (*it).to_owned()).collect::<Vec<_>>();
        assert_eq!(body_of(&subjects(&["Split by percent"]), None, None), "");
        assert_eq!(
            body_of(
                &subjects(&["Split by percent", "Round the last"]),
                None,
                None
            ),
            "- Split by percent\n- Round the last"
        );
        let template = Some("## Why\n".to_owned());
        assert_eq!(
            body_of(&subjects(&["One"]), template.clone(), None),
            "## Why"
        );
        let closes = Some("Closes #12".to_owned());
        assert_eq!(
            body_of(&subjects(&["One"]), template.clone(), closes),
            "## Why\n\nCloses #12"
        );
        assert_eq!(
            body_of(&subjects(&["One", "Two"]), template, None),
            "- One\n- Two\n\n## Why"
        );
    }

    #[test]
    fn an_issue_is_closed_by_a_word_and_a_number_after_it() {
        assert_eq!(issue_closed_by("- One\n\nCloses #12"), Some(12));
        assert_eq!(issue_closed_by("This fixes: #7."), Some(7));
        assert_eq!(issue_closed_by("See #12, it closes the topic"), None);
        assert_eq!(issue_closed_by("Closes #twelve"), None);
    }

    #[test]
    fn a_key_in_the_words_is_seen_before_everybody_sees_it() {
        let draft = |body: &str| Draft {
            title: "Split by percent".to_owned(),
            body: body.to_owned(),
            ..Draft::default()
        };
        let nothing = Values::default();
        let plain = draft("Percents stop at 100.\n\nSee src/split.rs:42\n");
        assert!(!holds_a_key(&plain, &nothing));
        let key = format!("ghp_{}", "a1B2".repeat(9));
        assert!(holds_a_key(&draft(&format!("Set {key} first")), &nothing));
        let mine = Reading::of("DB_PASSWORD=correct-horse-9\n").values;
        let told = draft("The base opens with correct-horse-9 now");
        assert!(!holds_a_key(&told, &nothing) && holds_a_key(&told, &mine));
    }

    #[test]
    fn a_template_that_leads_out_of_the_project_is_not_read() {
        let folder = tempfile::tempdir().unwrap();
        let (outside, root) = (folder.path().join("netrc"), folder.path().join("app"));
        std::fs::write(&outside, "machine example login maria").unwrap();
        std::fs::create_dir_all(root.join(".github")).unwrap();
        let place = root.join(".github/pull_request_template.md");
        std::os::unix::fs::symlink(&outside, &place).unwrap();
        assert_eq!(template_in(&root), None);
        std::fs::remove_file(&place).unwrap();
        std::fs::write(&place, "## Why\n").unwrap();
        assert_eq!(template_in(&root).as_deref(), Some("## Why\n"));
    }
}
