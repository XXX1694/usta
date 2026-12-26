use std::fmt;

use serde::{Deserialize, Serialize};

const GITHUB: &str = "github.com";
const GITHUB_OVER_443: &str = "ssh.github.com";
const GITLAB: &str = "gitlab.com";
const OWN_GITLAB: &str = "gitlab.";
const SECURE: &str = "https://";
const PULL: &str = "pull";
const MERGE_REQUEST: &str = "-/merge_requests";
const PAGES: [&str; 2] = ["/pull/", "/-/merge_requests/"];

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Kind {
    GitHub,
    GitLab,
}

impl Kind {
    pub fn name(self) -> &'static str {
        match self {
            Kind::GitHub => "GitHub",
            Kind::GitLab => "GitLab",
        }
    }

    pub fn home(self) -> &'static str {
        match self {
            Kind::GitHub => GITHUB,
            Kind::GitLab => GITLAB,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Repo {
    pub kind: Kind,
    pub domain: String,
    pub path: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct PrId {
    pub repo: Repo,
    pub number: u64,
}

fn is_a_name(part: &str) -> bool {
    let is_known = |mark: char| mark.is_ascii_alphanumeric() || matches!(mark, '-' | '_' | '.');
    !part.is_empty()
        && !part.starts_with('-')
        && part.chars().all(is_known)
        && part.chars().any(|mark| mark != '.')
}

impl Repo {
    pub fn at(address: &str) -> Option<Self> {
        let address = address.trim();
        let (place, path) = match address.split_once("://") {
            Some((_, rest)) => rest.split_once('/')?,
            None => address.split_once(':')?,
        };
        let host = place.rsplit_once('@').map_or(place, |(_, host)| host);
        let host = host.split_once(':').map_or(host, |(host, _)| host);
        let host = host.to_ascii_lowercase();
        let (kind, domain) = match host.as_str() {
            GITHUB | GITHUB_OVER_443 => (Kind::GitHub, GITHUB.to_owned()),
            GITLAB => (Kind::GitLab, host),
            own if own.starts_with(OWN_GITLAB) => (Kind::GitLab, host),
            _ => return None,
        };
        let path = path.trim_matches('/');
        let path = path.strip_suffix(".git").unwrap_or(path);
        let parts: Vec<&str> = path.split('/').collect();
        let is_deep_enough = match kind {
            Kind::GitHub => parts.len() == 2,
            Kind::GitLab => parts.len() >= 2,
        };
        let is_whole = is_deep_enough && is_a_name(&domain);
        (is_whole && parts.iter().all(|part| is_a_name(part))).then(|| Self {
            kind,
            domain,
            path: path.to_owned(),
        })
    }

    pub fn page(&self) -> String {
        format!("{SECURE}{}/{}", self.domain, self.path)
    }

    pub fn is_on_a_server_of_its_own(&self) -> bool {
        self.domain != self.kind.home()
    }

    pub fn is_home_of(&self, link: &str) -> bool {
        let is_plain = link
            .chars()
            .all(|mark| mark.is_ascii_graphic() && !matches!(mark, '"' | '<' | '>' | '\\'));
        let rest = link
            .strip_prefix(SECURE)
            .and_then(|rest| rest.strip_prefix(self.domain.as_str()));
        is_plain && rest.is_some_and(|rest| rest.starts_with('/'))
    }

    pub fn pr(&self, number: u64) -> PrId {
        PrId {
            repo: self.clone(),
            number,
        }
    }
}

impl fmt::Display for Repo {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{}/{}", self.domain, self.path)
    }
}

impl PrId {
    pub fn at(page: &str) -> Option<Self> {
        let (repo, number) = PAGES.iter().find_map(|part| page.split_once(part))?;
        let repo = Repo::at(repo.starts_with(SECURE).then_some(repo)?)?;
        let digits = number.split(['/', '?', '#']).next()?;
        let id = repo.pr(digits.parse().ok()?);
        page.starts_with(&id.page()).then_some(id)
    }

    pub fn page(&self) -> String {
        let part = match self.repo.kind {
            Kind::GitHub => PULL,
            Kind::GitLab => MERGE_REQUEST,
        };
        format!("{}/{part}/{}", self.repo.page(), self.number)
    }
}

impl fmt::Display for PrId {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{}#{}", self.repo, self.number)
    }
}
