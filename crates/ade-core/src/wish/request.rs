use super::abroad::Abroad;
use super::act::Act;
use super::doubts::where_it_runs_by_itself;
use super::ground::{Ground, Place};
use super::{Wish, from};
use crate::asked::{ASKED_BYTES, Asked, AskedKind, revealed};
use crate::deeds;

const CUT: char = '…';
const LINE_BREAK: &str = " ↵ ";
const LONGEST_HOST: usize = 48;

#[derive(Clone, Copy, Debug, Default)]
pub struct Request<'a> {
    pub tool: &'a str,
    pub what: &'a str,
    pub replaces: bool,
    pub place: Place<'a>,
}

fn file_of(path: &str) -> Option<String> {
    if let Some(at) = where_it_runs_by_itself(path) {
        return Some(revealed(&path[at..]).into_owned());
    }
    let mut parts = path.rsplit('/');
    let name = parts.find(|part| !part.is_empty())?;
    Some(revealed(name).into_owned())
}

fn host_of(url: &str) -> String {
    let rest = url.split_once("://").map_or(url, |(_, rest)| rest);
    let host = rest.split(['/', '?', '#']).next().unwrap_or(rest);
    let host = host.rsplit('@').next().unwrap_or(host);
    let is_long = host.chars().count() > LONGEST_HOST;
    let kept: String = host.chars().take(LONGEST_HOST).collect();
    let cut = if is_long { "…" } else { "" };
    format!("{}{cut}", revealed(&kept))
}

impl Wish {
    pub fn asked(tool: &str, detail: &str, asked: Option<&Asked>) -> Self {
        let known = asked.and_then(|asked| asked.wish.as_deref().cloned());
        known.unwrap_or_else(|| match asked {
            Some(asked) if asked.hidden > 0 => Self::unread(),
            Some(asked) if asked.kind == AskedKind::Command => Self::of_request(tool, &asked.text),
            _ => Self::of_request(tool, detail),
        })
    }
}

impl Request<'_> {
    fn of_a_command(self) -> Wish {
        if self.what.ends_with(CUT) || self.what.len() > ASKED_BYTES {
            return Wish::unread();
        }
        let command = self.what.replace(LINE_BREAK, "\n");
        from(&command, self.place)
    }

    pub fn wish(self) -> Wish {
        let file = || file_of(self.what);
        let act = match self.tool {
            deeds::SHELL_TOOL => return self.of_a_command(),
            "Edit" | "MultiEdit" | "NotebookEdit" => file().map(Act::EditFile),
            deeds::WRITE_TOOL if self.replaces => file().map(Act::ReplaceFile),
            deeds::WRITE_TOOL => file().map(Act::CreateFile),
            "WebFetch" => Some(Act::OpenPage(host_of(self.what))),
            "WebSearch" => Some(Act::SearchWeb),
            _ => None,
        };
        let is_a_file = matches!(
            act,
            Some(Act::EditFile(_) | Act::CreateFile(_) | Act::ReplaceFile(_))
        );
        let label = || Act::UseTool(revealed(&deeds::label(self.tool)).into_owned());
        let ground = Ground::of(self.place);
        Wish {
            is_outside: is_a_file && self.place.folder.is_some() && ground.is_outside(self.what),
            abroad: Abroad::of(self.tool).map(Box::new),
            runs_by_itself: is_a_file && where_it_runs_by_itself(self.what).is_some(),
            ..act.unwrap_or_else(label).into()
        }
    }
}

impl Wish {
    pub fn of_request(tool: &str, what: &str) -> Self {
        let request = Request {
            tool,
            what,
            ..Request::default()
        };
        request.wish()
    }
}
