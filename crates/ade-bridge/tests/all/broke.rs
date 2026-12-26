#![cfg(unix)]

use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{Duration, Instant};

use ade_bridge::broke::{BrokeNews, Culprit, Finding, NotChecked, Quest};
use ade_core::broke::Hand;
use ade_core::{Checkpoint, Moment, SessionId};
use ade_git::Checkpoints;
use ade_project::Check;
use tokio::sync::{mpsc, watch};

use crate::checkpoints::repository;

const LONG: Duration = Duration::from_secs(60);

pub struct Talk {
    pub folder: tempfile::TempDir,
    pub home: tempfile::TempDir,
    session: SessionId,
    points: Vec<Checkpoint>,
}

pub struct Heard {
    pub finding: Finding,
    places: BTreeSet<usize>,
    most: usize,
    runs: usize,
}

impl Talk {
    pub fn new() -> Self {
        Self {
            folder: repository(),
            home: tempfile::tempdir().unwrap(),
            session: SessionId::new(),
            points: Vec::new(),
        }
    }

    pub fn kept(&self) -> Checkpoints {
        Checkpoints::of(self.folder.path(), &self.session.to_string()).unwrap()
    }

    pub fn write(&self, name: &str, text: &str) {
        fs::write(self.folder.path().join(name), text).unwrap();
    }

    fn turn(&mut self, message: &str, work: impl FnOnce(&Self)) {
        let point = self.kept().take(message).unwrap();
        self.points.push(point);
        work(self);
        self.kept().mark(Moment::After).unwrap();
    }

    pub fn turns(&mut self, culprit: usize) {
        for turn in 1..=16 {
            self.turn(&format!("Message {turn}"), |talk| {
                talk.write("cart.rs", &format!("turn {turn}\n"));
                if turn == culprit {
                    talk.write("total.txt", "wrong\n");
                    talk.write("notes.md", "the total\n");
                }
            });
        }
    }

    pub fn apart(&self) -> PathBuf {
        self.home.path().join("apart")
    }

    pub fn quest(&self, run: &str) -> Quest {
        Quest {
            session: self.session,
            folder: self.folder.path().to_path_buf(),
            home: self.apart(),
            shell: "/bin/sh".to_owned(),
            check: Check::new("tests", run),
            seconds: 60,
            output: String::new(),
            ended: None,
            records: Vec::new(),
            is_shared: false,
            docker: None,
        }
    }

    fn seen_by_the_person(&self) -> String {
        let mut seen = String::new();
        for arguments in [
            vec!["status", "--porcelain=v2", "--branch", "--ignored"],
            vec!["for-each-ref"],
            vec!["worktree", "list"],
        ] {
            let told = Command::new("git")
                .args(arguments)
                .current_dir(self.folder.path())
                .output()
                .unwrap();
            seen += &String::from_utf8(told.stdout).unwrap();
        }
        let mut names: Vec<PathBuf> = fs::read_dir(self.folder.path())
            .unwrap()
            .map(|entry| entry.unwrap().path())
            .filter(|path| path.is_file())
            .collect();
        names.sort();
        for name in names {
            let text = fs::read_to_string(&name).unwrap();
            seen += &format!("{}: {text}", name.display());
        }
        seen
    }

    pub fn is_clear(&self) -> bool {
        fs::read_dir(self.apart()).is_ok_and(|mut left| left.next().is_none())
    }
}

pub async fn seek(quest: Quest) -> Heard {
    let (tell, mut told) = mpsc::unbounded_channel();
    let (_go_on, stop) = watch::channel(false);
    let seeking = tokio::spawn(quest.seek(stop, tell));
    let mut heard = Heard {
        finding: Finding::Stopped,
        places: BTreeSet::new(),
        most: 0,
        runs: 0,
    };
    while let Some(news) = told.recv().await {
        match news {
            BrokeNews::Stands(survey) => heard.most = survey.about_runs,
            BrokeNews::Heard { at, .. } => {
                heard.places.insert(at);
                heard.runs += 1;
            }
            BrokeNews::Over(finding) => heard.finding = finding,
            BrokeNews::Prepares | BrokeNews::Runs { .. } => {}
        }
    }
    seeking.await.unwrap();
    heard
}

pub fn culprit(heard: &Heard) -> &Culprit {
    match &heard.finding {
        Finding::Broke(culprit) => culprit,
        other => panic!("nobody was named: {other:?}"),
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn of_sixteen_turns_the_one_that_broke_the_check_is_named_and_nothing_is_touched() {
    for broken in [1, 7, 16] {
        let mut talk = Talk::new();
        talk.turns(broken);
        let before = talk.seen_by_the_person();
        let quest = talk.quest("test ! -e total.txt");
        assert_eq!(quest.survey().unwrap().states.len(), 17);
        let heard = seek(quest).await;
        let culprit = culprit(&heard);
        assert_eq!(culprit.turns.len(), 1, "{:?}", culprit.turns);
        assert_eq!(culprit.turns[0].message, talk.points[broken - 1]);
        assert_eq!(culprit.turns[0].hand, Hand::Agent);
        assert_eq!(culprit.changes.len(), 3);
        let back_to = culprit.back_to.as_ref().unwrap();
        assert_eq!(back_to.id, talk.points[broken - 1].id);
        assert!(heard.places.len() <= 5, "{:?}", heard.places);
        assert!(heard.runs <= heard.most, "{} of {}", heard.runs, heard.most);
        assert_eq!(talk.seen_by_the_person(), before);
        assert!(talk.is_clear());
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn a_flickering_check_blames_nobody_in_ten_searches() {
    let mut talk = Talk::new();
    talk.turns(9);
    for seed in 1..=10 {
        let count = talk.home.path().join(format!("count-{seed}"));
        fs::write(&count, seed.to_string()).unwrap();
        let count = count.display();
        let flickers = format!(
            "n=$(cat '{count}'); n=$(( (n * 75 + 74) % 65537 )); echo $n > '{count}'; \
             test $(( n / 256 % 2 )) -eq 0"
        );
        let heard = seek(talk.quest(&flickers)).await;
        assert!(
            matches!(heard.finding, Finding::Unsteady { .. }),
            "{seed}: {:?}",
            heard.finding
        );
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn what_the_person_changed_by_hand_is_not_put_down_to_the_agent() {
    let mut talk = Talk::new();
    talk.turn("Add coupons", |talk| talk.write("cart.rs", "coupons\n"));
    talk.write("total.txt", "typed by hand\n");
    talk.turn("Show the total", |talk| talk.write("cart.rs", "total\n"));
    let heard = seek(talk.quest("test ! -e total.txt")).await;
    let culprit = culprit(&heard);
    assert_eq!(culprit.turns.len(), 1);
    assert_eq!(culprit.turns[0].hand, Hand::Person);
    assert_eq!(culprit.turns[0].message.note, "Add coupons");
    assert_eq!(culprit.changes[0].path, "total.txt");

    let mut shared = talk.quest("test ! -e total.txt");
    shared.is_shared = true;
    let heard = seek(shared).await;
    let hand = self::culprit(&heard).turns[0].hand;
    assert_eq!(hand, Hand::NotKnown, "another session works in this folder");
}

#[tokio::test(flavor = "multi_thread")]
async fn states_that_do_not_build_are_not_counted_as_broken() {
    let mut talk = Talk::new();
    talk.turns(12);
    let run = "case $(cat cart.rs) in 'turn 8'|'turn 9') echo 'error: could not compile `shop`'; \
               exit 101;; esac; test ! -e total.txt";
    let heard = seek(talk.quest(run)).await;
    assert_eq!(culprit(&heard).turns[0].message.note, "Message 12");

    let edge = "case $(cat cart.rs) in 'turn 12'|'turn 13') echo 'error: could not compile'; \
                exit 101;; esac; test ! -e total.txt";
    let heard = seek(talk.quest(edge)).await;
    let culprit = culprit(&heard);
    let notes: Vec<&str> = culprit
        .turns
        .iter()
        .map(|turn| turn.message.note.as_str())
        .collect();
    assert_eq!(notes, ["Message 12", "Message 13", "Message 14"]);
    assert_eq!(culprit.not_checked, 2);
}

#[tokio::test(flavor = "multi_thread")]
async fn files_that_git_does_not_keep_come_along_and_a_lost_key_blames_nobody() {
    let mut talk = Talk::new();
    talk.write(".gitignore", ".env*\n");
    talk.write(".env", "KEY=1\n");
    talk.write(".env.test", "KEY=2\n");
    talk.turns(5);
    let needs = "grep -q KEY .env && test ! -e total.txt";
    let heard = seek(talk.quest(needs)).await;
    assert_eq!(culprit(&heard).turns[0].message.note, "Message 5");

    fs::remove_file(talk.folder.path().join(".env.test")).unwrap();
    let heard = seek(talk.quest("grep -q KEY .env.test")).await;
    let Finding::Always { since } = heard.finding else {
        panic!("{:?}", heard.finding);
    };
    assert_eq!(since, 16, "only today's state is not short of a file");
}

#[tokio::test(flavor = "multi_thread")]
async fn a_check_that_cannot_start_or_passes_here_blames_nobody() {
    let mut talk = Talk::new();
    talk.turns(3);
    let heard = seek(talk.quest("no-such-program-here")).await;
    let Finding::NotChecked(why) = heard.finding else {
        panic!("{:?}", heard.finding);
    };
    assert!(why.iter().all(|(_, why)| *why == NotChecked::NotStarted));
    let heard = seek(talk.quest("true")).await;
    assert_eq!(heard.finding, Finding::PassesApart);
    let heard = seek(talk.quest("false")).await;
    assert_eq!(heard.finding, Finding::Always { since: 0 });
}

fn lives(process: &str) -> bool {
    let asked = Command::new("/bin/kill").args(["-0", process]).output();
    asked.unwrap().status.success()
}

async fn written(file: &Path) -> String {
    let began = Instant::now();
    loop {
        let text = fs::read_to_string(file).unwrap_or_default();
        if text.ends_with('\n') {
            return text.trim().to_owned();
        }
        assert!(began.elapsed() < LONG, "{} never came", file.display());
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn a_search_that_is_called_off_stops_its_programs_and_clears_its_copy() {
    let mut talk = Talk::new();
    talk.turns(4);
    let before = talk.seen_by_the_person();
    let (own, away) = (talk.home.path().join("own"), talk.home.path().join("away"));
    let hangs = format!(
        "perl -MPOSIX -e 'exit if fork; POSIX::setsid(); open(F, \">\", \"{}\"); \
         print F \"$$\\n\"; close(F); sleep 300' & echo $$ > '{}'; sleep 300",
        away.display(),
        own.display()
    );
    let (tell, mut told) = mpsc::unbounded_channel();
    let (go_on, stop) = watch::channel(false);
    let seeking = tokio::spawn(talk.quest(&hangs).seek(stop, tell));
    let (own, away) = (written(&own).await, written(&away).await);
    assert!(lives(&own) && lives(&away));
    let began = Instant::now();
    go_on.send(true).unwrap();
    let mut last = None;
    while let Some(news) = told.recv().await {
        last = Some(news);
    }
    seeking.await.unwrap();
    assert!(began.elapsed() < Duration::from_secs(20));
    assert_eq!(last, Some(BrokeNews::Over(Finding::Stopped)));
    while lives(&own) || lives(&away) {
        assert!(began.elapsed() < LONG, "a program outlived the search");
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
    assert!(talk.is_clear());
    assert_eq!(talk.seen_by_the_person(), before);
}

#[tokio::test(flavor = "multi_thread")]
async fn what_the_talk_remembers_of_the_check_makes_the_search_shorter() {
    let mut talk = Talk::new();
    talk.turns(11);
    let marks = talk.kept().holds_the_stands().unwrap();
    let after = |turn: usize| marks[turn].points[0].taken_at;
    let mut quest = talk.quest("test ! -e total.txt");
    let alone = quest.survey().unwrap().about_runs;
    quest.records = vec![(after(10), true), (after(11), false)];
    assert!(quest.survey().unwrap().about_runs < alone);
    let heard = seek(quest).await;
    assert_eq!(culprit(&heard).turns[0].message.note, "Message 11");
    assert_eq!(heard.places.len(), 2);
}
