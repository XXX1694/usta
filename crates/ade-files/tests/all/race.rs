use std::collections::BTreeSet;
use std::ffi::CString;
use std::fs::{self, File};
use std::io::Write as _;
use std::os::unix::ffi::OsStrExt as _;
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread;
use std::time::Duration;

use ade_files::{
    Basis, Choice, Found, Kept, Meeting, Opened, Refused, Saved, Taken, open_after, plain,
};

use crate::support::{Dice, Room, make, opened, put};

const LANES: usize = 8;
const ROUNDS: usize = 250;
const MOST_TRIES: usize = 60;
const WAYS: [&str; 4] = ["in place", "in place, slowly", "by a rename", "at the end"];

#[derive(Default, Debug)]
struct Tally {
    saved: usize,
    refused: usize,
    late: usize,
    brought: usize,
    joined: usize,
    clashes: usize,
    only_kept: usize,
}

struct Person<'a> {
    path: &'a Path,
    kept: &'a Kept,
    basis: Basis,
    closes_the_tab: bool,
    taken: Option<Taken>,
    text: String,
    told: Vec<String>,
    written_over: BTreeSet<String>,
    tally: Tally,
}

impl Person<'_> {
    fn writes(&mut self, line: &str, dice: &mut Dice) {
        self.text = with_a_line(&self.text, line, dice);
    }

    fn meets(&mut self, now: &Opened) {
        let met = self.basis.meets(self.path, &self.text, now, self.kept);
        for over in met.overwritten.iter().flat_map(|over| &over.places) {
            let lines = over.mine.lines().map(str::to_owned);
            self.written_over.extend(lines);
        }
        self.follows(met.meeting);
        self.basis = Basis::found(now);
    }

    fn follows(&mut self, meeting: Meeting) {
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
    }

    fn looks_at_what_came_out(&mut self) {
        let Some(taken) = self.taken.take() else {
            return;
        };
        if let Some(late) = taken.late().unwrap() {
            self.tally.late += 1;
            let meeting = self.basis.meets_late(&self.text, &late).unwrap();
            self.follows(meeting);
        }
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
                Err(Refused::Gone) => make(self.path, &self.text, Some(&over), self.kept)
                    .map(|stamp| Saved { stamp, taken: None }),
                saved => saved,
            };
            match saved {
                Ok(Saved { stamp, taken }) => {
                    self.tally.saved += 1;
                    self.taken = taken;
                    self.basis = self.basis.saved(self.text.as_str().into(), stamp);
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
        closes_the_tab: lane % 2 == 1,
        taken: None,
        text: opened(&path).text.to_string(),
        told: Vec::new(),
        written_over: BTreeSet::new(),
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
        person.looks_at_what_came_out();
        if person.closes_the_tab {
            person.text = opened(&path).text.to_string();
            person.basis = Basis::found(&opened(&path));
        }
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
                assert!(
                    person.closes_the_tab || person.written_over.contains(line),
                    "lane {lane}, round {round}: nobody told of {line}"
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

fn swapped(one: &Path, other: &Path) -> bool {
    let spelled = |path: &Path| CString::new(path.as_os_str().as_bytes()).unwrap();
    let (one, other) = (spelled(one), spelled(other));
    unsafe { libc::renamex_np(one.as_ptr(), other.as_ptr(), libc::RENAME_SWAP) == 0 }
}

fn agent_exchanges(path: &Path, spare: &Path, is_over: &AtomicBool) -> (usize, Vec<String>) {
    let (mut written, mut came_out) = (0, Vec::new());
    while !is_over.load(Ordering::Relaxed) {
        written += 1;
        fs::write(spare, format!("theirs {written}\n")).unwrap();
        assert!(swapped(spare, path), "the file was away for a moment");
        came_out.push(fs::read_to_string(spare).unwrap());
    }
    (written, came_out)
}

struct EndsTheAgent<'a>(&'a AtomicBool);

impl Drop for EndsTheAgent<'_> {
    fn drop(&mut self) {
        self.0.store(true, Ordering::Relaxed);
    }
}

#[test]
fn nothing_an_agent_wrote_in_the_middle_of_an_exchange_is_lost() {
    let room = Room::new();
    let path = room.file("total.txt", "one\n");
    let spare = room.elsewhere().join("spare");
    let (kept, is_over) = (room.kept(), AtomicBool::new(false));
    let (mut refused, mut told, mut saved) = (0, Vec::new(), Vec::new());
    let (written, came_out) = thread::scope(|scope| {
        let agent = scope.spawn(|| agent_exchanges(&path, &spare, &is_over));
        let ends = EndsTheAgent(&is_over);
        for turn in 0..150 {
            let before = opened(&path);
            told.push(before.text.to_string());
            let mine = format!("mine {turn}\n");
            match put(&path, &before, &mine, &kept) {
                Ok(_) => saved.push(mine),
                Err(Refused::Changed(now)) => {
                    refused += 1;
                    if let Found::Text(now) = *now {
                        told.push(now.text.to_string());
                    }
                }
                Err(other) => panic!("{other:?}"),
            }
        }
        drop(ends);
        agent.join().unwrap()
    });
    let there = fs::read_to_string(&path).unwrap();
    let elsewhere = [came_out, told, kept_texts(&kept, &path), vec![there]].concat();
    let elsewhere: BTreeSet<String> = elsewhere.into_iter().collect();
    let theirs = (1..=written).map(|number| format!("theirs {number}\n"));
    let lost: Vec<String> = theirs
        .chain(saved)
        .filter(|text| !elsewhere.contains(text))
        .collect();
    println!("{written} texts of the agent, {refused} saves of 150 refused, lost {lost:?}");
    assert!(lost.is_empty());
    assert!(refused > 0, "the two never met");
}
