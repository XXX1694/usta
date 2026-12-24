use std::collections::BTreeSet;
use std::fs::{self, File};
use std::io::Write as _;
use std::path::Path;
use std::thread;
use std::time::Duration;

use ade_files::{Basis, Choice, Found, Kept, Meeting, Opened, Refused, create, open_after, plain};

use crate::support::{Dice, Room, opened, put};

const LANES: usize = 8;
const ROUNDS: usize = 250;
const MOST_TRIES: usize = 60;
const WAYS: [&str; 4] = ["in place", "in place, slowly", "by a rename", "at the end"];

#[derive(Default, Debug)]
struct Tally {
    saved: usize,
    refused: usize,
    brought: usize,
    joined: usize,
    clashes: usize,
    only_kept: usize,
}

struct Person<'a> {
    path: &'a Path,
    kept: &'a Kept,
    basis: Basis,
    text: String,
    told: Vec<String>,
    tally: Tally,
}

impl Person<'_> {
    fn writes(&mut self, line: &str, dice: &mut Dice) {
        self.text = with_a_line(&self.text, line, dice);
    }

    fn meets(&mut self, now: &Opened) {
        let meeting = self.basis.meets(self.path, &self.text, now, self.kept);
        self.text = match meeting {
            Meeting::Same => self.text.clone(),
            Meeting::Theirs(spans) => {
                self.tally.brought += 1;
                spans.apply(&self.text).unwrap()
            }
            Meeting::Both(spans) => {
                self.tally.joined += 1;
                spans.apply(&self.text).unwrap()
            }
            Meeting::Clash(clash) => {
                self.tally.clashes += 1;
                let every = vec![Choice::Both; clash.places().count()];
                clash.resolved(&every).unwrap()
            }
        };
        self.basis = Basis::found(now);
    }

    fn saves(&mut self) {
        for _ in 0..MOST_TRIES {
            let over = Opened {
                text: self.basis.text.clone(),
                form: self.basis.form,
                stamp: self.basis.stamp.clone(),
                access: ade_files::Access::Free,
                leads_to: None,
            };
            let saved = match put(self.path, &over, &self.text, self.kept) {
                Err(Refused::Gone) => create(self.path, &self.text, &self.basis.form, None),
                saved => saved,
            };
            match saved {
                Ok(stamp) => {
                    self.tally.saved += 1;
                    self.basis = Basis::saved(self.text.as_str().into(), self.basis.form, stamp);
                    return;
                }
                Err(Refused::Changed(now)) => {
                    self.tally.refused += 1;
                    let Found::Text(now) = *now else {
                        panic!("{now:?}");
                    };
                    self.told.push(now.text.to_string());
                    self.meets(&now);
                }
                Err(other) => panic!("{other:?}"),
            }
        }
        panic!("it was refused {MOST_TRIES} times");
    }

    fn looks(&mut self) {
        if let Some(Found::Text(now)) = open_after(self.path, &self.basis.stamp).unwrap() {
            self.meets(&now);
        }
    }
}

fn with_a_line(text: &str, line: &str, dice: &mut Dice) -> String {
    let mut lines: Vec<&str> = text.lines().collect();
    lines.insert(dice.below(lines.len() + 1), line);
    lines.join("\n") + "\n"
}

fn agent_writes(path: &Path, spare: &Path, line: &str, dice: &mut Dice) {
    let pause = |dice: &mut Dice, most: usize| {
        thread::sleep(Duration::from_micros(dice.below(most) as u64));
    };
    pause(dice, 12_000);
    let way = WAYS[dice.below(WAYS.len())];
    if way == "at the end" {
        let mut file = File::options().append(true).open(path).unwrap();
        pause(dice, 300);
        writeln!(file, "{line}").unwrap();
        return;
    }
    let text = with_a_line(&fs::read_to_string(path).unwrap(), line, dice);
    pause(dice, 1_000);
    match way {
        "in place" => fs::write(path, text).unwrap(),
        "by a rename" => {
            fs::write(spare, text).unwrap();
            fs::rename(spare, path).unwrap();
        }
        _ => {
            let mut file = File::create(path).unwrap();
            pause(dice, 3_000);
            file.write_all(text.as_bytes()).unwrap();
        }
    }
}

fn lines_of(texts: impl IntoIterator<Item = String>) -> BTreeSet<String> {
    let lines = |text: String| text.lines().map(str::to_owned).collect::<Vec<_>>();
    texts.into_iter().flat_map(lines).collect()
}

fn kept_texts(kept: &Kept, path: &Path) -> Vec<String> {
    let versions = kept.versions(path);
    let text = |version: &ade_files::Version| match version.open().unwrap() {
        Found::Text(opened) => plain(&opened.text).into_owned(),
        other => panic!("{other:?}"),
    };
    versions.iter().map(text).collect()
}

fn race(lane: usize, seed: usize) -> Tally {
    let mut dice = Dice::of(seed as u64);
    let room = Room::new();
    let path = room.file("total.txt", "one\ntwo\nthree\n");
    let spare = room.elsewhere().join("spare");
    let kept = room.kept();
    let mut person = Person {
        path: &path,
        kept: &kept,
        basis: Basis::found(&opened(&path)),
        text: opened(&path).text.to_string(),
        told: Vec::new(),
        tally: Tally::default(),
    };
    let mut written = BTreeSet::new();
    for round in 0..ROUNDS {
        let (mine, theirs) = (format!("mine {round}"), format!("theirs {round}"));
        let mut its_dice = Dice::of(dice.below(1 << 30) as u64);
        thread::scope(|scope| {
            scope.spawn(|| agent_writes(&path, &spare, &theirs, &mut its_dice));
            person.writes(&mine, &mut dice);
            thread::sleep(Duration::from_micros(dice.below(8_000) as u64));
            person.saves();
        });
        person.looks();
        written.extend([mine, theirs]);
        let there = lines_of([fs::read_to_string(&path).unwrap(), person.text.clone()]);
        let missing: Vec<_> = written.difference(&there).cloned().collect();
        if !missing.is_empty() {
            let mut elsewhere = person.told.clone();
            elsewhere.extend(kept_texts(&kept, &path));
            let elsewhere = lines_of(elsewhere);
            for line in &missing {
                assert!(
                    elsewhere.contains(line),
                    "lane {lane}, round {round}: {line} is lost"
                );
            }
        }
        person.tally.only_kept = missing.len();
    }
    assert_eq!(room.names(), ["total.txt"]);
    person.tally
}

#[test]
fn in_two_thousand_rounds_against_an_agent_no_line_is_lost() {
    let mut dice = Dice::thrown("race");
    let seeds: Vec<usize> = (0..LANES).map(|_| dice.below(1 << 30)).collect();
    let lanes = seeds.into_iter().enumerate();
    let running: Vec<_> = lanes
        .map(|(lane, seed)| thread::spawn(move || race(lane, seed)))
        .collect();
    let mut refused = 0;
    for lane in running {
        let tally = lane.join().unwrap();
        println!("{tally:?}");
        refused += tally.refused;
    }
    assert!(refused > 0, "the two never met");
}
