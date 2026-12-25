use std::collections::BTreeSet;
use std::fs;

use ade_files::{Basis, Choice, Clash, Meeting, Met, Piece, Span, Spans, meet};

use crate::support::{Dice, Room, opened, put};

const EVERY: [Choice; 3] = [Choice::Ours, Choice::Theirs, Choice::Both];

#[derive(Debug, PartialEq)]
enum Came {
    Nothing,
    Theirs(String),
    Both(String, usize),
    Clash(usize),
}

fn came(base: &str, ours: &str, theirs: &str) -> Came {
    match meet(base, ours, theirs) {
        Meeting::Same => Came::Nothing,
        Meeting::Theirs(spans) => Came::Theirs(spans.apply(ours).unwrap()),
        Meeting::Both(spans) => Came::Both(spans.apply(ours).unwrap(), spans.iter().len()),
        Meeting::Clash(clash) => Came::Clash(clash.places().count()),
    }
}

fn clash(base: &str, ours: &str, theirs: &str) -> Clash {
    match meet(base, ours, theirs) {
        Meeting::Clash(clash) => clash,
        other => panic!("{other:?}"),
    }
}

fn both(text: &str, places: usize) -> Came {
    Came::Both(text.to_owned(), places)
}

#[test]
fn nothing_comes_when_the_other_side_has_nothing_new() {
    for (base, ours, theirs) in [
        ("a\n", "a\n", "a\n"),
        ("a\n", "mine\n", "a\n"),
        ("a\n", "both\n", "both\n"),
        ("", "mine\n", ""),
        ("", "", ""),
        ("a\nb\nc\nd\n", "A\nb\nc\nD\n", "A\nb\nc\nd\n"),
        ("a", "a\n", "a\n"),
        ("a\rb\n", "a\rB\n", "a\rb\n"),
    ] {
        assert_eq!(came(base, ours, theirs), Came::Nothing, "{ours:?}");
    }
}

#[test]
fn an_untouched_text_becomes_theirs() {
    for (base, theirs) in [
        ("a\n", "b\n"),
        ("a\n", ""),
        ("", "a\n"),
        ("a\nb\n", "b\n"),
        ("a\nb\n", "a\nnew\nb\n"),
        ("a", "a\n"),
        ("a\n", "a"),
        ("ё\n", "е\n"),
    ] {
        assert_eq!(came(base, base, theirs), Came::Theirs(theirs.to_owned()));
    }
}

#[test]
fn edits_in_different_places_both_stay() {
    for (base, ours, theirs, wanted) in [
        ("a\nb\nc\n", "A\nb\nc\n", "a\nb\nC\n", both("A\nb\nC\n", 1)),
        ("a\nb\nc\n", "a\nb\nC\n", "A\nb\nc\n", both("A\nb\nC\n", 1)),
        ("a\nb\nc\n", "b\nc\n", "a\nb\n", both("b\n", 1)),
        (
            "a\nb\nc\n",
            "new\na\nb\nc\n",
            "a\nb\nc\nend\n",
            both("new\na\nb\nc\nend\n", 1),
        ),
        (
            "a\nb\nc\nd\ne\n",
            "a\nb\nC\nd\ne\n",
            "A\nb\nc\nd\nE\n",
            both("A\nb\nC\nd\nE\n", 2),
        ),
        (
            "a\nb\nc\nd\ne\n",
            "A\nb\nc\nd\nE\n",
            "a\nb\nC\nd\nE\n",
            both("A\nb\nC\nd\nE\n", 1),
        ),
        ("a\nb\nc", "A\nb\nc", "a\nb\nc\n", both("A\nb\nc\n", 1)),
        (
            "ё\nb\nж\n",
            "ё!\nb\nж\n",
            "ё\nb\nж👦\n",
            both("ё!\nb\nж👦\n", 1),
        ),
        (
            "a\n\n\nb\n",
            "A\n\n\nb\n",
            "a\n\n\nB\n",
            both("A\n\n\nB\n", 1),
        ),
    ] {
        assert_eq!(came(base, ours, theirs), wanted, "{ours:?} {theirs:?}");
    }
}

#[test]
fn edits_of_the_same_lines_are_left_to_the_person() {
    for (base, ours, theirs, places) in [
        ("a\n", "mine\n", "theirs\n", 1),
        ("a\nb\n", "a\nmine\n", "a\ntheirs\n", 1),
        ("a\nb\n", "a\n", "a\nB\n", 1),
        ("a\nb\n", "a\nB\n", "a\n", 1),
        ("", "mine\n", "theirs\n", 1),
        ("a\n", "a\nmine\n", "a\ntheirs\n", 1),
        ("a\nb\n", "A\nb\n", "a\nB\n", 1),
        ("a\nb\nc\n", "x\nb\ny\n", "z\nb\nw\n", 2),
        ("a\nb\nc\nd\ne\n", "1\nb\nC\nd\ne\n", "2\nb\nc\nd\nE\n", 1),
        ("a", "a mine", "a theirs", 1),
        ("a\nb\n", "", "a\nb\nc\n", 1),
        ("a\nb\n", "a\nb\nc\n", "", 1),
        ("a\nb\nc\nd\n", "a\nb\nc\nD\n", "d\n", 1),
    ] {
        assert_eq!(
            came(base, ours, theirs),
            Came::Clash(places),
            "{ours:?} {theirs:?}"
        );
    }
}

#[test]
fn a_clash_shows_both_texts_and_what_was_before() {
    let clash = clash("a\nb\nc\nd\ne\n", "1\nb\nC\nd\ne\n", "2\nb\nc\nd\nE\n");
    let pieces = [
        Piece::Parted {
            base: "a\n".to_owned(),
            ours: "1\n".to_owned(),
            theirs: "2\n".to_owned(),
        },
        Piece::Agreed("b\nC\nd\nE\n".to_owned()),
    ];
    assert_eq!(clash.pieces(), pieces);
    let place = clash.places().next().unwrap();
    assert_eq!(&clash.ours()[place.ours.clone()], "1\n");
    assert_eq!(&clash.theirs()[place.theirs.clone()], "2\n");
}

#[test]
fn every_choice_gives_the_text_it_names() {
    let clash = clash("a\nb\nc\n", "x\nb\ny\n", "z\nb\nw\n");
    let resolved = |choices: &[Choice]| clash.resolved(choices);
    use Choice::{Both, Ours, Theirs};
    assert_eq!(resolved(&[Ours, Ours]).unwrap(), "x\nb\ny\n");
    assert_eq!(resolved(&[Theirs, Theirs]).unwrap(), "z\nb\nw\n");
    assert_eq!(resolved(&[Both, Theirs]).unwrap(), "x\nz\nb\nw\n");
    assert_eq!(resolved(&[Ours]), None);
    assert_eq!(resolved(&[Ours, Ours, Ours]), None);
    assert!(clash.settle(2, Ours).is_none());
}

#[test]
fn both_texts_without_a_line_end_stand_on_lines_of_their_own() {
    let clash = clash("a", "mine", "theirs");
    assert_eq!(clash.resolved(&[Choice::Both]).unwrap(), "mine\ntheirs");
    let settled = clash.settle(0, Choice::Both).unwrap();
    assert_eq!(settled.edits.apply("mine").unwrap(), "mine\ntheirs");
}

#[test]
fn a_large_file_is_not_merged_but_shown_whole() {
    let line = "the same line of a large file\n";
    let base = line.repeat(80_000);
    let (ours, theirs) = (format!("mine\n{base}"), format!("{base}theirs\n"));
    let clash = clash(&base, &ours, &theirs);
    assert_eq!(clash.pieces().len(), 1);
    assert_eq!(clash.resolved(&[Choice::Ours]).unwrap(), ours);
    assert_eq!(clash.resolved(&[Choice::Theirs]).unwrap(), theirs);
}

struct Three {
    base: Vec<String>,
    ours: Vec<String>,
    theirs: Vec<String>,
}

fn edited(base: &[String], who: &str, dice: &mut Dice) -> Vec<String> {
    let mut lines = base.to_vec();
    for number in 0..dice.below(5) {
        let at = dice.below(lines.len() + 1);
        match dice.below(3) {
            0 if at < lines.len() => drop(lines.remove(at)),
            1 if at < lines.len() => lines[at] = format!("{who}{number}"),
            _ => lines.insert(at, format!("{who}{number}")),
        }
    }
    lines
}

fn three(dice: &mut Dice) -> Three {
    let kinds = 3 + dice.below(30);
    let base: Vec<String> = (0..dice.below(14))
        .map(|_| {
            let odd = ["", "\r", "\u{2028}", "ё"][dice.below(6).min(3)];
            format!("li{odd}ne {}", dice.below(kinds))
        })
        .collect();
    Three {
        ours: edited(&base, "mine", dice),
        theirs: edited(&base, "theirs", dice),
        base,
    }
}

fn text(lines: &[String], dice: &mut Dice) -> String {
    let end = if dice.below(4) == 0 { "" } else { "\n" };
    match lines {
        [] => String::new(),
        lines => format!("{}{end}", lines.join("\n")),
    }
}

fn new_lines(text: &str, who: &str) -> BTreeSet<String> {
    let lines = text.lines().filter(|line| line.starts_with(who));
    lines.map(str::to_owned).collect()
}

#[test]
fn no_line_that_a_side_wrote_is_lost_whatever_they_wrote() {
    let mut dice = Dice::thrown("no_line_that_a_side_wrote_is_lost");
    let mut seen = [0; 4];
    for round in 0..20_000 {
        let lines = three(&mut dice);
        let base = text(&lines.base, &mut dice);
        let ours = text(&lines.ours, &mut dice);
        let theirs = text(&lines.theirs, &mut dice);
        let told = format!("{round}: {base:?} {ours:?} {theirs:?}");
        let (kind, result) = match meet(&base, &ours, &theirs) {
            Meeting::Same => (
                0,
                if theirs == base {
                    None
                } else {
                    Some(ours.clone())
                },
            ),
            Meeting::Theirs(spans) => {
                assert_eq!(spans.apply(&ours).unwrap(), theirs, "{told}");
                (1, None)
            }
            Meeting::Both(spans) => (2, spans.apply(&ours)),
            Meeting::Clash(clash) => {
                let every = vec![Choice::Both; clash.places().count()];
                (3, clash.resolved(&every))
            }
        };
        seen[kind] += 1;
        let Some(result) = result else { continue };
        for who in ["mine", "theirs"] {
            let wrote = new_lines(if who == "mine" { &ours } else { &theirs }, who);
            let stayed = new_lines(&result, who);
            assert!(wrote.is_subset(&stayed), "{told} gave {result:?}");
        }
    }
    println!("nothing, theirs, both, clash: {seen:?}");
    assert!(seen.iter().all(|times| *times > 100), "{seen:?}");
}

#[test]
fn settled_place_by_place_it_ends_and_keeps_what_was_chosen() {
    let mut dice = Dice::thrown("settled_place_by_place");
    let (mut clashes, mut as_told_at_once) = (0, 0);
    for round in 0..20_000 {
        let lines = three(&mut dice);
        let mut base = text(&lines.base, &mut dice);
        let mut ours = text(&lines.ours, &mut dice);
        let theirs = text(&lines.theirs, &mut dice);
        let choice = EVERY[dice.below(3)];
        let Meeting::Clash(first) = meet(&base, &ours, &theirs) else {
            continue;
        };
        clashes += 1;
        let at_once = first
            .resolved(&vec![choice; first.places().count()])
            .unwrap();
        let mut steps = 0;
        let end = loop {
            match meet(&base, &ours, &theirs) {
                Meeting::Clash(clash) => {
                    steps += 1;
                    assert!(steps < 40, "{round}: it never ends");
                    let at = dice.below(clash.places().count());
                    let settled = clash.settle(at, choice).unwrap();
                    ours = settled.edits.apply(&ours).unwrap();
                    base = settled.base;
                }
                Meeting::Same => break ours,
                Meeting::Theirs(spans) | Meeting::Both(spans) => {
                    break spans.apply(&ours).unwrap();
                }
            }
        };
        as_told_at_once += usize::from(end == at_once);
        let chosen = match choice {
            Choice::Ours => vec!["mine"],
            Choice::Theirs => vec!["theirs"],
            Choice::Both => vec!["mine", "theirs"],
        };
        for who in chosen {
            let wanted = new_lines(&at_once, who);
            let stayed = new_lines(&end, who);
            assert!(
                wanted.is_subset(&stayed),
                "{round}: {at_once:?} but {end:?}"
            );
        }
    }
    println!("{clashes} clashes, {as_told_at_once} gave the same text in steps and at once");
}

fn mine_back(met: &Met, now: &str) -> Option<(String, usize, bool)> {
    let over = met.overwritten.as_ref()?;
    let spans = over.places.iter().map(|place| Span {
        old: place.now.clone(),
        new: place.mine.clone(),
    });
    let back = Spans::new(spans.collect(), now).unwrap();
    Some((back.apply(now).unwrap(), over.places.len(), over.is_kept))
}

#[test]
fn a_saved_text_that_was_written_over_is_told_and_can_be_put_back() {
    let first = "one\ntwo\nthree\nfour\nfive\n";
    let mine = "one\nmy hour\nthree\nfour\nfive\nmy end\n";
    for (name, theirs, wanted) in [
        (
            "total.txt",
            "one\ntwo\nthree\nFOUR\nfive\n",
            Some((mine.replace("four", "FOUR"), 2)),
        ),
        (
            ".env",
            "one\ntwo\nthree\nFOUR\nfive\n",
            Some((mine.replace("four", "FOUR"), 2)),
        ),
        (
            "total.txt",
            "one\nhis\nthree\nfour\nfive\n",
            Some((mine.to_owned(), 2)),
        ),
        (
            "total.txt",
            "one\nmy hour\nthree\nfour\nfive\n",
            Some((mine.to_owned(), 1)),
        ),
        (
            "total.txt",
            "one\nmy hour, longer\nthree\nfour\nfive\nmy end\n",
            None,
        ),
        (
            "total.txt",
            "zero\none\nmy hour\nthree\nFOUR\nfive\nmy end\n",
            None,
        ),
        (
            ".env",
            "one\nmy hour\nthree\nfour\nfive\nmy end\nhis end\n",
            None,
        ),
        ("total.txt", mine, None),
    ] {
        let room = Room::new();
        let kept = room.kept();
        let path = room.file(name, first);
        let before = Basis::found(&opened(&path));
        let saved = put(&path, &opened(&path), mine, &kept).unwrap();
        let basis = before.saved(mine.into(), saved.stamp);
        fs::write(&path, theirs).unwrap();
        let met = basis.meets(&path, mine, &opened(&path), &kept);
        let wanted = wanted.map(|(text, places)| (text, places, name != ".env"));
        assert_eq!(mine_back(&met, theirs), wanted, "{name}: {theirs:?}");
        let found = Basis::found(&opened(&path));
        let met = found.meets(&path, "x", &opened(&path), &kept);
        assert!(met.overwritten.is_none(), "it was not saved here");
    }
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
    assert_eq!(mine_back(&met, &first), Some((mine, 1, true)));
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
fn of_a_private_file_every_saved_line_that_is_gone_is_told() {
    let first = "A=1\nB=2\nC=3\n";
    for (what, mine, theirs, is_told) in [
        (
            "both added at the end",
            "A=1\nB=2\nC=3\nMY=4\n",
            "A=1\nB=2\nC=3\nHIS=5\n",
            true,
        ),
        (
            "both changed a line",
            "A=1\nMY=2\nC=3\n",
            "A=1\nHIS=2\nC=3\n",
            true,
        ),
        (
            "he changed the next line",
            "A=1\nMY=2\nC=3\n",
            "A=1\nB=2\nHIS=3\n",
            true,
        ),
        (
            "he changed the line above",
            "A=1\nB=2\nMY=4\nC=3\n",
            "A=1\nHIS=2\nC=3\n",
            true,
        ),
        (
            "a line I took out is back",
            "A=1\nC=3\n",
            "A=1\nB=2\nHIS=3\n",
            true,
        ),
        (
            "he went on from mine",
            "A=1\nB=2\nC=3\nMY=4\n",
            "A=1\nB=2\nC=3\nMY=4\nHIS=5\n",
            false,
        ),
        (
            "he changed beside mine",
            "A=1\nMY=2\nC=3\n",
            "A=1\nMY=2\nHIS=3\n",
            false,
        ),
    ] {
        let met = met_after_a_save(".env", first, mine, theirs);
        assert_eq!(met.overwritten.is_some(), is_told, "{what}");
        if let Some((back, _, is_kept)) = mine_back(&met, theirs) {
            let lines = new_lines(mine, "MY");
            assert!(lines.is_subset(&new_lines(&back, "MY")), "{what}: {back:?}");
            assert!(!is_kept, "{what}");
        }
        let usual = met_after_a_save("total.txt", first, mine, theirs);
        assert!(
            usual.overwritten.is_none(),
            "{what}: his own way, it is in the versions"
        );
    }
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
