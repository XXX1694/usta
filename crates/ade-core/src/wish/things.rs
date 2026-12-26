use std::collections::BTreeSet;

use serde::{Deserialize, Serialize};

use super::act::Act;
use super::call::Call;

const GLOBS: [char; 4] = ['*', '?', '[', '{'];
const FOLDERS_WITH_A_DOT: [&str; 10] = [
    "app",
    "bundle",
    "d",
    "egg-info",
    "framework",
    "lproj",
    "xcassets",
    "xcodeproj",
    "xcresult",
    "xcworkspace",
];
const LONGEST_ENDING: usize = 5;
pub(super) const PLAIN: [&str; 44] = [
    "-D",
    "--save-dev",
    "-S",
    "--save",
    "-E",
    "--save-exact",
    "--exact",
    "-g",
    "--global",
    "-O",
    "--save-optional",
    "--optional",
    "-P",
    "--save-prod",
    "--save-peer",
    "--peer",
    "--dev",
    "-d",
    "--build",
    "-u",
    "-U",
    "--upgrade",
    "-f",
    "--force",
    "--legacy-peer-deps",
    "--no-save",
    "--no-audit",
    "--no-fund",
    "--no-cache-dir",
    "--user",
    "--pre",
    "-y",
    "--yes",
    "-q",
    "--quiet",
    "-v",
    "--verbose",
    "--offline",
    "--locked",
    "--cask",
    "--formula",
    "--no-default-features",
    "-W",
    "-l",
];
pub(super) const VALUED: [&str; 39] = [
    "-F",
    "-C",
    "-c",
    "-i",
    "-m",
    "-p",
    "-t",
    "-w",
    "--branch",
    "--constraint",
    "--directory",
    "--extra-index-url",
    "--features",
    "--filter",
    "--git",
    "--git-path",
    "--git-ref",
    "--git-url",
    "--hosted-url",
    "--index-url",
    "--manifest-path",
    "--mode",
    "--package",
    "--path",
    "--prefix",
    "--profile",
    "--python",
    "--registry",
    "--rename",
    "--rev",
    "--root",
    "--sdk",
    "--tag",
    "--target",
    "--version",
    "--workspace",
    "--loglevel",
    "--cwd",
    "--dir",
];

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Count {
    #[default]
    Unsaid,
    Many,
    Known(usize),
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(super) struct Things {
    names: BTreeSet<String>,
    are_many: bool,
    is_one_unsaid: bool,
    is_unsure: bool,
}

pub(super) fn looks_like_a_file(path: &str) -> bool {
    let name = path.trim_end_matches('/').rsplit('/').next();
    let ending = name.and_then(|name| name.rsplit_once('.'));
    ending.is_some_and(|(stem, ending)| {
        let is_short = (1..=LONGEST_ENDING).contains(&ending.len());
        let is_plain = ending.chars().all(|it| it.is_ascii_alphanumeric());
        let is_a_folder = path.ends_with('/') || FOLDERS_WITH_A_DOT.contains(&ending);
        !stem.is_empty() && is_short && is_plain && !is_a_folder
    })
}

fn starts_after(act: &Act, call: Call<'_>) -> Option<usize> {
    let after = |name: &str| call.words().position(|word| word == name).map(|at| at + 1);
    match (act, call.program) {
        (Act::DeleteFiles | Act::DeleteFolder | Act::DeleteFilesAndFolders, "git") => after("rm"),
        (Act::DeleteFiles | Act::DeleteFolder | Act::DeleteFilesAndFolders, program) => {
            matches!(program, "rm" | "unlink" | "rmdir" | "rimraf").then_some(0)
        }
        (Act::CreateFolder, "mkdir") => Some(0),
        (Act::DeleteBranch, "git") => after("branch"),
        (Act::DeleteTag, "git") => after("tag"),
        (Act::DeleteContainers, "docker" | "podman") => {
            let sub = call.rest();
            let is_about_them = matches!(sub.as_slice(), ["rm", ..] | ["container", "rm", ..]);
            let with_data = call.has_letter('v') || call.has(&["--volumes"]);
            after("rm").filter(|_| is_about_them && !with_data)
        }
        (
            Act::AddPackage | Act::RemovePackage | Act::InstallProgram | Act::RemoveProgram,
            program,
        ) => {
            let verbs: &[&str] = &[
                "install",
                "i",
                "add",
                "get",
                "uninstall",
                "remove",
                "rm",
                "un",
                "upgrade",
            ];
            let verb = call.words().position(|word| verbs.contains(&word));
            verb.map(|at| at + 1).filter(|_| program != "npx")
        }
        _ => None,
    }
}

impl Things {
    pub(super) fn of(act: &Act, call: Call<'_>) -> Self {
        let mut things = Self::default();
        let Some(from) = starts_after(act, call) else {
            return things;
        };
        let takes_no_values = |flag: &str| match call.program {
            "rm" | "unlink" | "rmdir" | "rimraf" | "git" => true,
            "mkdir" => !matches!(flag, "-m" | "--mode"),
            _ => PLAIN.contains(&flag),
        };
        let mut words = call.words().skip(from).peekable();
        while let Some(word) = words.next() {
            if !word.starts_with('-') {
                things.names_one(word);
                continue;
            }
            if word.contains('=') || takes_no_values(word) {
                continue;
            }
            let value = words.next_if(|next| !next.starts_with('-'));
            things.is_unsure |= value.is_some() && !VALUED.contains(&word);
        }
        things
    }

    fn names_one(&mut self, word: &str) {
        if word.contains('$') || word.contains('`') {
            self.is_one_unsaid = true;
        } else if word.contains(GLOBS) {
            self.are_many = true;
        } else {
            let name = word.trim_start_matches("./").trim_end_matches('/');
            self.names.insert(name.to_owned());
        }
    }

    pub(super) fn stand_in(mut self, folder: usize) -> Self {
        let names = self.names.into_iter();
        self.names = names.map(|name| format!("{folder}/{name}")).collect();
        self
    }

    pub(super) fn repeats(mut self) -> Self {
        self.are_many |= self.is_one_unsaid;
        self
    }

    pub(super) fn joins(&mut self, others: Self) {
        self.are_many |= others.are_many || self.is_one_unsaid && others.is_one_unsaid;
        self.is_one_unsaid |= others.is_one_unsaid;
        self.is_unsure |= others.is_unsure;
        self.names.extend(others.names);
    }

    pub(super) fn count(&self) -> Count {
        let known = self.names.len();
        match known {
            _ if self.are_many || self.is_one_unsaid && known > 0 => Count::Many,
            0 => Count::Unsaid,
            1 if self.is_unsure => Count::Unsaid,
            _ if self.is_unsure => Count::Many,
            known => Count::Known(known),
        }
    }
}
