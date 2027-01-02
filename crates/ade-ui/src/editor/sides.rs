use ade_words as say;
use gpui_kit::SharedString;

use super::document::Kind;

const OF_THE_SERVER: &str = "origin/";

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Names {
    pub(super) mine: SharedString,
    pub(super) theirs: SharedString,
    pub(super) all: [SharedString; 2],
}

impl Names {
    pub(super) fn of(other: &str, server: Option<&str>) -> Self {
        if !other.starts_with(OF_THE_SERVER) {
            return Self {
                mine: say::code::mine().into(),
                theirs: say::code::theirs().into(),
                all: [say::code::all_mine().into(), say::code::all_theirs().into()],
            };
        }
        let all_theirs = match server {
            Some(server) => say::code::all_from_a_server(server).into(),
            None => say::code::all_from_the_server().into(),
        };
        Self {
            mine: say::code::on_this_mac().into(),
            theirs: match server {
                Some(server) => say::code::on_a_server(server).into(),
                None => say::code::on_the_server().into(),
            },
            all: [say::code::all_from_this_mac().into(), all_theirs],
        }
    }
}

pub(super) struct Told {
    pub(super) kind: Kind,
    pub(super) who: Option<String>,
    pub(super) age: Option<String>,
    pub(super) names: Option<Names>,
}

impl Told {
    pub(super) fn caption(&self) -> SharedString {
        if let Some(names) = &self.names {
            return names.theirs.clone();
        }
        match (self.kind, self.who.as_deref()) {
            (Kind::WrittenOver, _) => say::code::your_save().into(),
            (Kind::Clash, Some(who)) => say::code::version_of(who).into(),
            (Kind::Clash, None) => say::code::version_on_disk().into(),
        }
    }

    pub(super) fn beside(&self) -> Option<SharedString> {
        let who = self.who.clone().filter(|_| self.kind == Kind::Clash);
        let said: Vec<String> = [who, self.age.clone()].into_iter().flatten().collect();
        (!said.is_empty()).then(|| said.join(" · ").into())
    }

    pub(super) fn sides(&self, is_touched: bool) -> [SharedString; 2] {
        let mine = match &self.names {
            _ if is_touched => say::code::keep_this().into(),
            Some(names) => names.mine.clone(),
            None => say::code::mine().into(),
        };
        let theirs = match (&self.names, self.who.as_deref()) {
            (Some(names), _) => names.theirs.clone(),
            (None, Some(who)) => say::code::from(who).into(),
            (None, None) => say::code::from_disk().into(),
        };
        [mine, theirs]
    }

    pub(super) fn nothing(&self) -> SharedString {
        match (self.kind, self.who.as_deref()) {
            (Kind::WrittenOver, _) => say::code::nothing_was_here().into(),
            (Kind::Clash, Some(branch)) if self.names.is_some() => {
                say::code::removed_in(branch).into()
            }
            (Kind::Clash, Some(who)) => say::code::he_removed(who).into(),
            (Kind::Clash, None) => say::code::removed_on_disk().into(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_side_that_is_the_server_is_called_by_its_place() {
        let told = |other: &str, server: Option<&str>| {
            let names = Names::of(other, server);
            [names.mine.to_string(), names.theirs.to_string()]
        };
        let at_github = told("origin/main", Some("GitHub"));
        assert_eq!(at_github, ["On this Mac", "On GitHub"]);
        let at_a_server = told("origin/main", None);
        assert_eq!(at_a_server, ["On this Mac", "On the server"]);
        assert_eq!(told("task/latte", Some("GitHub")), ["Mine", "Theirs"]);
        let all = |other: &str| Names::of(other, Some("GitHub")).all.map(String::from);
        let of_places = ["All from this Mac", "All from GitHub"];
        assert_eq!(all("origin/main"), of_places);
        assert_eq!(all("task/latte"), ["All mine", "All theirs"]);
    }
}
