use std::collections::BTreeSet;
use std::fs;
use std::io::Write as _;

use ade_files::{Basis, Choice, Meeting, Met, Span, Spans};

use crate::meet::{edited, new_lines};
use crate::support::{Dice, Room, opened, put};

fn mine_back(met: &Met, now: &str) -> Option<String> {
    let places = met.overwritten.as_ref()?.places.iter();
    let spans = places.map(|place| Span {
        old: place.now.clone(),
        new: place.mine.clone(),
    });
    let back = Spans::new(spans.collect(), now).unwrap();
    back.apply(now)
}

fn is_as_before(met: &Met) -> Option<Vec<bool>> {
    let places = met.overwritten.as_ref()?.places.iter();
    Some(places.map(|place| place.is_as_before).collect())
}

#[test]
fn a_saved_text_that_was_written_over_is_told_and_can_be_put_back() {
    let first = "one\ntwo\nthree\nfour\nfive\n";
    let mine = "one\nmy hour\nthree\nfour\nfive\nmy end\n";
    let with_his = mine.replace("four", "FOUR");
    for (theirs, wanted) in [
        (
            "one\ntwo\nthree\nFOUR\nfive\n",
            Some((&*with_his, vec![true, true])),
        ),
        (
            "one\nhis\nthree\nfour\nfive\n",
            Some((mine, vec![false, true])),
        ),
        (
            "one\nmy hour\nthree\nfour\nfive\n",
            Some((mine, vec![true])),
        ),
        (
            "one\nmy hour, longer\nthree\nfour\nfive\nmy end\n",
            Some((mine, vec![false])),
        ),
        ("zero\none\nmy hour\nthree\nFOUR\nfive\nmy end\n", None),
        ("one\nmy hour\nthree\nfour\nfive\nmy end\nhis end\n", None),
        (mine, None),
    ] {
        for name in ["total.txt", ".env"] {
            let met = met_after_a_save(name, first, mine, theirs);
            let (back, places) = (mine_back(&met, theirs), is_as_before(&met));
            let told = back.as_deref().zip(places);
            assert_eq!(told, wanted, "{name}: {theirs:?}");
            let is_kept = met.overwritten.is_none_or(|over| over.is_kept);
            assert_eq!(is_kept, wanted.is_none() || name != ".env", "{name}");
        }
    }
    let room = Room::new();
    let path = room.file("total.txt", first);
    let found = Basis::found(&opened(&path));
    let met = found.meets(&path, "x", &opened(&path), &room.kept());
    assert!(met.overwritten.is_none(), "it was not saved here");
}

#[test]
fn after_two_saves_in_a_row_a_text_from_before_either_is_told() {
    let texts = ["a\nb\nc\n", "a\nfirst\nc\n", "a\nsecond\nc\n"];
    for (stale, wanted) in [(texts[0], true), (texts[1], true), (texts[2], false)] {
        let room = Room::new();
        let kept = room.kept();
        let path = room.file("total.txt", texts[0]);
        let mut basis = Basis::found(&opened(&path));
        for text in &texts[1..] {
            let saved = put(&path, &opened(&path), text, &kept).unwrap();
            basis = basis.saved((*text).into(), saved.stamp);
        }
        fs::write(&path, format!("{stale}his\n")).unwrap();
        let met = basis.meets(&path, texts[2], &opened(&path), &kept);
        assert_eq!(met.overwritten.is_some(), wanted, "{stale:?}");
    }
}

#[test]
fn a_large_file_that_became_what_it_was_is_told_whole() {
    let first = "the same line of a large file\n".repeat(80_000);
    let mine = format!("my hour\n{first}");
    let room = Room::new();
    let kept = room.kept();
    let path = room.file("total.txt", &first);
    let before = Basis::found(&opened(&path));
    let saved = put(&path, &opened(&path), &mine, &kept).unwrap();
    let basis = before.saved(mine.as_str().into(), saved.stamp);
    fs::write(&path, &first).unwrap();
    let met = basis.meets(&path, &mine, &opened(&path), &kept);
    assert_eq!(is_as_before(&met), Some(vec![true]));
    assert_eq!(mine_back(&met, &first), Some(mine));
}

fn met_after_a_save(name: &str, first: &str, mine: &str, theirs: &str) -> Met {
    let room = Room::new();
    let kept = room.kept();
    let path = room.file(name, first);
    let before = Basis::found(&opened(&path));
    let saved = put(&path, &opened(&path), mine, &kept).unwrap();
    let basis = before.saved(mine.into(), saved.stamp);
    fs::write(&path, theirs).unwrap();
    basis.meets(&path, mine, &opened(&path), &kept)
}

#[test]
fn every_saved_line_that_is_gone_is_told() {
    let first = "A=1\nB=2\nC=3\n";
    let (is_back, is_his) = (Some(vec![true]), Some(vec![false]));
    for (what, mine, theirs, wanted) in [
        (
            "both added at the end",
            "A=1\nB=2\nC=3\nMY=4\n",
            "A=1\nB=2\nC=3\nHIS=5\n",
            &is_his,
        ),
        (
            "both changed a line",
            "A=1\nMY=2\nC=3\n",
            "A=1\nHIS=2\nC=3\n",
            &is_his,
        ),
        (
            "he changed the next line",
            "A=1\nMY=2\nC=3\n",
            "A=1\nB=2\nHIS=3\n",
            &is_back,
        ),
        (
            "he changed the line above",
            "A=1\nB=2\nMY=4\nC=3\n",
            "A=1\nHIS=2\nC=3\n",
            &is_his,
        ),
        (
            "a line I took out is back",
            "A=1\nC=3\n",
            "A=1\nB=2\nHIS=3\n",
            &is_back,
        ),
        (
            "he went on from mine",
            "A=1\nB=2\nC=3\nMY=4\n",
            "A=1\nB=2\nC=3\nMY=4\nHIS=5\n",
            &None,
        ),
        (
            "he changed beside mine",
            "A=1\nMY=2\nC=3\n",
            "A=1\nMY=2\nHIS=3\n",
            &None,
        ),
    ] {
        for name in [".env", "total.txt"] {
            let met = met_after_a_save(name, first, mine, theirs);
            assert_eq!(is_as_before(&met), *wanted, "{name}: {what}");
            if let Some(back) = mine_back(&met, theirs) {
                let lines = new_lines(mine, "MY");
                assert!(lines.is_subset(&new_lines(&back, "MY")), "{what}: {back:?}");
            }
        }
    }
}

fn named(met: &Met) -> BTreeSet<String> {
    let places = met.overwritten.iter().flat_map(|over| &over.places);
    let lines = places.flat_map(|place| place.mine.lines());
    lines.map(str::to_owned).collect()
}

#[test]
fn a_line_that_came_late_is_told_when_the_agent_writes_over_it() {
    let first = "one\ntwo\nthree\n";
    let saved_first = "one\ntwo\nthree\nmine 0\n";
    let with_the_late_one = "one\ntwo\nthree\nmine 0\ntheirs 0\n";
    for mine in [
        "one\ntwo\nmine 1\nthree\nmine 0\ntheirs 0\n",
        "one\ntwo\nthree\nmine 0\ntheirs 0\nmine 1\n",
    ] {
        for stale in [
            "theirs 1\none\ntwo\nthree\nmine 0\n",
            "one\ntwo\nthree\nmine 0\ntheirs 1\n",
        ] {
            let room = Room::new();
            let kept = room.kept();
            let path = room.file("total.txt", first);
            let mut agent = fs::File::options().append(true).open(&path).unwrap();
            let basis = Basis::found(&opened(&path));
            let saved = put(&path, &opened(&path), saved_first, &kept).unwrap();
            let basis = basis.saved(saved_first.into(), saved.stamp);
            agent.write_all(b"theirs 0\n").unwrap();
            let late = saved.taken.unwrap().late().unwrap().unwrap();
            let Some(Meeting::Clash(clash)) = basis.meets_late(saved_first, &late) else {
                panic!("both wrote at the end");
            };
            assert_eq!(clash.resolved(&[Choice::Both]).unwrap(), with_the_late_one);
            let saved = put(&path, &opened(&path), mine, &kept).unwrap();
            let basis = basis.saved(mine.into(), saved.stamp);
            fs::write(&path, stale).unwrap();
            let met = basis.meets(&path, mine, &opened(&path), &kept);
            let wanted = ["mine 1", "theirs 0"].map(str::to_owned);
            assert!(
                named(&met).is_superset(&wanted.into()),
                "{mine:?} {stale:?}"
            );
        }
    }
}

#[test]
fn whatever_the_two_wrote_what_is_gone_is_told_and_what_stands_is_not() {
    let mut dice = Dice::thrown("whatever_the_two_wrote");
    let room = Room::new();
    let kept = room.kept();
    let path = room.file("total.txt", "x\n");
    let mut there = opened(&path);
    let stamp = put(&path, &there, "y\n", &kept).unwrap().stamp;
    let text =
        |lines: &[String]| -> String { lines.iter().map(|line| format!("{line}\n")).collect() };
    let mut told = 0;
    for round in 0..400 {
        let first: Vec<String> = (0..12).map(|line| format!("line {line}")).collect();
        let mine = edited(&first, "mine", &mut dice);
        let is_stale = dice.below(2) == 0;
        let mut his = if is_stale {
            first.clone()
        } else {
            mine.clone()
        };
        for number in 0..1 + dice.below(3) {
            let at = dice.below(his.len() + 1);
            his.insert(at, format!("theirs {number}"));
        }
        there.text = text(&first).into();
        let basis = Basis::found(&there).saved(text(&mine).into(), stamp.clone());
        there.text = text(&his).into();
        let met = basis.meets(&path, &text(&mine), &there, &kept);
        let is_gone = |line: &&String| line.starts_with("mine") && !his.contains(line);
        let gone: BTreeSet<String> = mine.iter().filter(is_gone).cloned().collect();
        assert!(
            named(&met).is_superset(&gone),
            "{round}: {first:?} {mine:?} {his:?}"
        );
        if !is_stale {
            assert!(met.overwritten.is_none(), "{round}: {mine:?} {his:?}");
        }
        told += usize::from(met.overwritten.is_some());
    }
    assert!(told > 100, "only {told} times was anything written over");
}

#[test]
fn a_difference_of_spaces_is_not_told() {
    let first = "fn a() {\nlet x = 1;\n}\nfn b() {}\n";
    for (what, mine, theirs) in [
        (
            "an empty line",
            first.replace("}\nfn b", "}\n\nfn b"),
            first.to_owned(),
        ),
        (
            "an indent",
            first.replace("let", "    let"),
            first.to_owned(),
        ),
        (
            "a tab for spaces",
            first.replace("let", "    let"),
            first.replace("let", "\tlet"),
        ),
        (
            "a space at the end",
            first.replace("1;", "1;  "),
            first.replace("b()", "bee()"),
        ),
        (
            "one of many braces",
            format!("{first}}}\n"),
            format!("}}\n{first}"),
        ),
    ] {
        for name in ["total.rs", ".env"] {
            let met = met_after_a_save(name, first, &mine, &theirs);
            assert!(
                met.overwritten.is_none(),
                "{what}, {name}: {:?}",
                met.overwritten
            );
        }
    }
    let mine = first
        .replace("let x = 1;", "    let x = 2;")
        .replace("fn b", "\nfn b");
    let met = met_after_a_save("total.rs", first, &mine, first);
    assert_eq!(met.overwritten.unwrap().places.len(), 1);
}
