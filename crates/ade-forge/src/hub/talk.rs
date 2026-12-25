use ade_core::forge::{Author, Note, Standing, Thread, named, uncovered};
use ade_core::lack::Lack;
use chrono::{DateTime, Utc};
use serde::Deserialize;

use super::told::not_understood;

const LONGEST_NOTE: usize = 16 * 1024;
const NOBODY: &str = "ghost";
pub(super) const WHOLE: &str = "query=query($o:String!,$r:String!,$n:Int!){\
repository(owner:$o,name:$r){pullRequest(number:$n){isInMergeQueue \
reviewThreads(first:50){nodes{id isResolved isOutdated path line originalLine \
comments(first:20){nodes{author{login __typename} authorAssociation body url createdAt}}}}}}}";
pub(super) const IN_SHORT: &str = "query=query($o:String!,$r:String!,$n:Int!){\
repository(owner:$o,name:$r){pullRequest(number:$n){isInMergeQueue \
reviewThreads(first:100){nodes{isResolved}}}}}";

#[derive(Debug, Deserialize)]
struct Said {
    data: Data,
}

#[derive(Debug, Deserialize)]
struct Data {
    repository: Option<Repository>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct Repository {
    pull_request: Option<RawTalk>,
}

#[derive(Debug, Deserialize)]
struct Nodes<T> {
    nodes: Vec<T>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct RawTalk {
    #[serde(default)]
    is_in_merge_queue: bool,
    review_threads: Nodes<RawThread>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct RawThread {
    #[serde(default)]
    id: String,
    is_resolved: bool,
    #[serde(default)]
    is_outdated: bool,
    path: Option<String>,
    line: Option<u32>,
    original_line: Option<u32>,
    comments: Option<Nodes<RawNote>>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct RawNote {
    author: Option<RawAuthor>,
    #[serde(default)]
    author_association: String,
    body: String,
    url: String,
    created_at: DateTime<Utc>,
}

#[derive(Debug, Deserialize)]
struct RawAuthor {
    login: String,
    #[serde(rename = "__typename", default)]
    kind: String,
}

pub(super) struct Talk {
    pub(super) is_in_a_queue: bool,
    pub(super) open: u32,
    threads: Vec<RawThread>,
}

fn standing(author: Option<&RawAuthor>, association: &str, me: Option<&str>) -> Standing {
    let Some(author) = author else {
        return Standing::Outsider;
    };
    if author.kind == "Bot" {
        return Standing::Bot;
    }
    if me.is_some_and(|me| me.eq_ignore_ascii_case(&author.login)) {
        return Standing::Me;
    }
    match association {
        "OWNER" | "MEMBER" | "COLLABORATOR" => Standing::Insider,
        _ => Standing::Outsider,
    }
}

fn note(raw: RawNote, me: Option<&str>, is_ours: impl Fn(&str) -> bool) -> Note {
    let author = raw.author.as_ref();
    let standing = standing(author, &raw.author_association, me);
    let login = author.map_or(NOBODY, |author| author.login.as_str());
    let mut shown = uncovered(&raw.body);
    if shown.text.len() > LONGEST_NOTE {
        let end = shown.text.floor_char_boundary(LONGEST_NOTE);
        shown.text.truncate(end);
        shown.text.push('…');
    }
    Note {
        author: Author {
            login: named(login),
            standing,
        },
        text: shown.text,
        hid_something: shown.hid_something,
        url: Some(raw.url).filter(|url| is_ours(url)),
        at: raw.created_at,
    }
}

impl Talk {
    pub(super) fn of(said: &[u8]) -> Result<Option<Self>, Lack> {
        let said: Said = serde_json::from_slice(said).map_err(|error| not_understood(&error))?;
        let talk = said.data.repository.and_then(|repo| repo.pull_request);
        Ok(talk.map(|talk| {
            let threads = talk.review_threads.nodes;
            let open = threads.iter().filter(|thread| !thread.is_resolved);
            Self {
                is_in_a_queue: talk.is_in_merge_queue,
                open: u32::try_from(open.count()).unwrap_or(u32::MAX),
                threads,
            }
        }))
    }

    pub(super) fn threads(self, me: Option<&str>, is_ours: impl Fn(&str) -> bool) -> Vec<Thread> {
        let thread = |raw: RawThread| Thread {
            id: named(&raw.id),
            path: raw.path.as_deref().map(named),
            line: raw.line.or(raw.original_line),
            is_outdated: raw.is_outdated,
            is_resolved: raw.is_resolved,
            notes: raw
                .comments
                .map(|comments| comments.nodes)
                .unwrap_or_default()
                .into_iter()
                .map(|raw| note(raw, me, &is_ours))
                .collect(),
        };
        self.threads.into_iter().map(thread).collect()
    }
}
