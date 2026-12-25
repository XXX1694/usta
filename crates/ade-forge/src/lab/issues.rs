use ade_core::forge::{Issue, Repo, named, uncovered};
use ade_core::lack::Lack;
use chrono::{DateTime, Utc};
use serde::Deserialize;

use super::talk::{RawAuthor, author};
use super::{Lab, escaped, read};
use crate::door::{Body, Sought};

const LONGEST: usize = 16 * 1024;
const OPENED: &str = "opened";

#[derive(Deserialize)]
struct RawIssue {
    iid: u64,
    title: String,
    web_url: String,
    state: String,
    description: Option<String>,
    #[serde(default)]
    labels: Vec<String>,
    author: RawAuthor,
    updated_at: DateTime<Utc>,
}

impl RawIssue {
    fn parts(self, repo: &Repo, me: Option<&str>) -> (Issue, Body) {
        let shown = uncovered(&self.description.unwrap_or_default());
        let mut text = shown.text;
        let is_cut = text.len() > LONGEST;
        if is_cut {
            text.truncate(text.floor_char_boundary(LONGEST));
        }
        let issue = Issue {
            number: self.iid,
            title: named(&self.title),
            url: Some(self.web_url).filter(|url| repo.is_home_of(url)),
            labels: self.labels.iter().map(|label| named(label)).collect(),
            author: author(&self.author, me),
            is_open: self.state == OPENED,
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

impl Lab {
    pub(super) fn lists_issues(&self, repo: &Repo, sought: &Sought) -> Result<Vec<Issue>, Lack> {
        let which = match sought {
            Sought::Mine => "scope=assigned_to_me".to_owned(),
            Sought::Words(words) => format!("search={}", escaped(words)),
        };
        let place = format!("issues?state=opened&{which}&per_page=50");
        let listed: Vec<RawIssue> = read(&self.told(repo, &place)?)?;
        let me = self.me(repo);
        let issue = |raw: RawIssue| raw.parts(repo, me.as_deref()).0;
        Ok(listed.into_iter().map(issue).collect())
    }

    pub(super) fn reads_an_issue(&self, repo: &Repo, number: u64) -> Result<(Issue, Body), Lack> {
        let raw: RawIssue = read(&self.told(repo, &format!("issues/{number}"))?)?;
        Ok(raw.parts(repo, self.me(repo).as_deref()))
    }

    pub(super) fn closes_an_issue(&self, repo: &Repo, number: u64) -> Result<(), Lack> {
        let place = format!("issues/{number}");
        let how = ["-X", "PUT", "-f", "state_event=close"];
        self.does(repo, &place, &how).map(drop)
    }
}
