use ade_core::forge::{Author, Issue, Repo, Standing, named, uncovered};
use ade_core::lack::Lack;
use chrono::{DateTime, Utc};
use serde::Deserialize;

use super::Hub;
use super::told::not_understood;
use crate::door::{Body, Sought};

const FIELDS: &str = "number,title,url,labels,author,updatedAt,state";
const MOST: &str = "--limit=50";
const LONGEST: usize = 16 * 1024;
const NOBODY: &str = "ghost";
const BOT: &str = "Bot";

#[derive(Deserialize)]
struct RawLabel {
    name: String,
}

#[derive(Deserialize)]
struct ListedAuthor {
    login: String,
    #[serde(default)]
    is_bot: bool,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Listed {
    number: u64,
    title: String,
    url: String,
    #[serde(default)]
    labels: Vec<RawLabel>,
    author: Option<ListedAuthor>,
    updated_at: DateTime<Utc>,
    state: String,
}

#[derive(Deserialize)]
struct RawUser {
    login: String,
    #[serde(rename = "type", default)]
    kind: String,
}

#[derive(Deserialize)]
struct Whole {
    number: u64,
    title: String,
    html_url: String,
    state: String,
    body: Option<String>,
    #[serde(default)]
    labels: Vec<RawLabel>,
    user: Option<RawUser>,
    #[serde(default)]
    author_association: String,
    updated_at: DateTime<Utc>,
    pull_request: Option<serde_json::Value>,
}

fn labels(raw: Vec<RawLabel>) -> Vec<String> {
    raw.iter().map(|label| named(&label.name)).collect()
}

fn is_me(login: &str, me: Option<&str>) -> bool {
    me.is_some_and(|me| me.eq_ignore_ascii_case(login))
}

impl Listed {
    fn issue(self, repo: &Repo, me: Option<&str>) -> Issue {
        let author = self.author.unwrap_or(ListedAuthor {
            login: NOBODY.to_owned(),
            is_bot: false,
        });
        let standing = match author.is_bot {
            true => Standing::Bot,
            false if is_me(&author.login, me) => Standing::Me,
            false => Standing::Outsider,
        };
        Issue {
            number: self.number,
            title: named(&self.title),
            url: Some(self.url).filter(|url| repo.is_home_of(url)),
            labels: labels(self.labels),
            author: Author {
                login: named(&author.login),
                standing,
            },
            is_open: self.state.eq_ignore_ascii_case("open"),
            changed_at: self.updated_at,
        }
    }
}

impl Whole {
    fn parts(self, repo: &Repo, me: Option<&str>) -> (Issue, Body) {
        let user = self.user.unwrap_or(RawUser {
            login: NOBODY.to_owned(),
            kind: String::new(),
        });
        let standing = match self.author_association.as_str() {
            _ if user.kind == BOT => Standing::Bot,
            _ if is_me(&user.login, me) => Standing::Me,
            "OWNER" | "MEMBER" | "COLLABORATOR" => Standing::Insider,
            _ => Standing::Outsider,
        };
        let shown = uncovered(&self.body.unwrap_or_default());
        let mut text = shown.text;
        let is_cut = text.len() > LONGEST;
        if is_cut {
            text.truncate(text.floor_char_boundary(LONGEST));
        }
        let issue = Issue {
            number: self.number,
            title: named(&self.title),
            url: Some(self.html_url).filter(|url| repo.is_home_of(url)),
            labels: labels(self.labels),
            author: Author {
                login: named(&user.login),
                standing,
            },
            is_open: self.state == "open",
            changed_at: self.updated_at,
        };
        let body = Body {
            text,
            is_cut,
            hid_something: shown.hid_something,
        };
        (issue, body)
    }
}

impl Hub {
    pub(super) fn lists_issues(&self, repo: &Repo, sought: &Sought) -> Result<Vec<Issue>, Lack> {
        let place = repo.to_string();
        let which = match sought {
            Sought::Mine => "--assignee=@me".to_owned(),
            Sought::Words(words) => format!("--search={words}"),
        };
        let asks = [
            "issue",
            "list",
            "-R",
            &place,
            "--state=open",
            MOST,
            &which,
            "--json",
            FIELDS,
        ];
        let said = self.told(&asks)?;
        let listed: Vec<Listed> =
            serde_json::from_slice(&said).map_err(|error| not_understood(&error))?;
        let me = self.me(repo);
        Ok(listed.into_iter().map(|raw| raw.issue(repo, me)).collect())
    }

    pub(super) fn reads_an_issue(&self, repo: &Repo, number: u64) -> Result<(Issue, Body), Lack> {
        let place = format!("repos/{}/issues/{number}", repo.path);
        let said = self.told(&["api", "--hostname", &repo.domain, &place])?;
        let whole: Whole = serde_json::from_slice(&said).map_err(|error| not_understood(&error))?;
        if whole.pull_request.is_some() {
            return Err(Lack::NotSeen { account: None });
        }
        Ok(whole.parts(repo, self.me(repo)))
    }

    pub(super) fn closes_an_issue(&self, repo: &Repo, number: u64) -> Result<(), Lack> {
        let (place, number) = (repo.to_string(), number.to_string());
        self.told(&["issue", "close", &number, "-R", &place])
            .map(drop)
    }
}
