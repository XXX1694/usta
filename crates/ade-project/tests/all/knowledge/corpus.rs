use std::collections::{BTreeMap, HashSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use ade_project::knowledge::{About, Clash, Ground, Places, SaidByUsta, clashes, knowledge};

const FILES: &str = include_str!("../../corpus/files.txt");
const JUDGED: &str = include_str!("../../corpus/judged.txt");
const TRUE: &str = "true";

fn is_a_guess(clash: &Clash) -> Option<&'static str> {
    match clash.about {
        About::NoFile { .. } => Some("no file"),
        About::NoCommand { .. } => Some("no command"),
        About::OtherManager { .. } => Some("other manager"),
        About::Numbers { .. } => Some("numbers"),
        About::Opposed { .. } => Some("opposed"),
        About::Dead { .. } => Some("dead"),
        _ => None,
    }
}

fn ignored_in(root: &Path, asked: &[String]) -> HashSet<String> {
    use std::io::Write;

    let mut git = Command::new("git")
        .args(["check-ignore", "--no-index", "--stdin", "-z"])
        .current_dir(root)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    let mut asks = git.stdin.take().unwrap();
    asks.write_all(asked.join("\0").as_bytes()).unwrap();
    drop(asks);
    let told = git.wait_with_output().unwrap();
    let told = String::from_utf8_lossy(&told.stdout).into_owned();
    told.split('\0').map(str::to_owned).collect()
}

fn found_in(root: &Path) -> (Vec<Clash>, Duration) {
    let home = tempfile::tempdir().unwrap();
    let places = Places {
        organization: home.path().join("organization"),
        ..Places::around(root, home.path(), None)
    };
    let files = fs::read_to_string(root.join(".git/files")).unwrap();
    let tree: Vec<String> = files.lines().map(str::to_owned).collect();
    let begun = Instant::now();
    let usta = SaidByUsta {
        texts: &[],
        hook_mark: "",
        servers: &[],
    };
    let known = knowledge(&places, &tree, &usta);
    let ignored = |asked: &[String]| ignored_in(root, asked);
    let ground = Ground {
        places: &places,
        tree: &tree,
        ignored: &ignored,
    };
    (clashes(&known, &ground), begun.elapsed())
}

#[test]
#[ignore = "reads twenty public repositories, see scripts/corpus.sh"]
fn corpus_less_than_one_finding_of_five_is_wrong() {
    let corpus = PathBuf::from(std::env::var_os("USTA_CORPUS").unwrap());
    let judged: BTreeMap<&str, &str> = JUDGED
        .lines()
        .filter_map(|line| line.split_once(' '))
        .map(|(mark, rest)| (mark, rest.split(' ').next().unwrap_or_default()))
        .collect();
    let mut counted: BTreeMap<&str, (usize, usize)> = BTreeMap::new();
    let mut unknown = 0;
    for name in FILES.lines().filter_map(|line| line.split(' ').next()) {
        let (found, took) = found_in(&corpus.join(name.replace('/', "--")));
        println!("== {name}: {} in {took:?}", found.len());
        for clash in &found {
            let Some(kind) = is_a_guess(clash) else {
                println!("   {:?}", clash.about);
                continue;
            };
            let mark = clash.mark();
            let word = judged.get(mark.as_str()).copied();
            unknown += usize::from(word.is_none());
            let (all, wrong) = counted.entry(kind).or_default();
            *all += 1;
            *wrong += usize::from(word.is_some_and(|word| word != TRUE));
            println!("{mark} {} {:?}", word.unwrap_or("?"), clash.about);
            for spot in &clash.spots {
                let text: String = spot.text.chars().take(200).collect();
                println!("   {}:{} {text}", spot.name, spot.line);
            }
        }
    }
    println!("{counted:?}");
    assert_eq!(unknown, 0, "findings that nobody has judged");
    for (kind, (all, wrong)) in counted {
        assert!(wrong * 5 < all.max(1), "{kind}: {wrong} of {all} are wrong");
    }
}
