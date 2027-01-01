use std::ops::Range;

use ade_files::{Misplaced, Span, Spans};

use crate::support::Dice;

fn span(old: Range<usize>, new: &str) -> Span {
    let new = new.to_owned();
    Span { old, new }
}

fn told(spans: &Spans) -> Vec<(Range<usize>, &str)> {
    let told = |span: &Span| span.old.clone();
    spans.iter().map(|span| (told(span), &*span.new)).collect()
}

#[test]
fn edits_told_in_any_order_are_made_together() {
    let text = "one two three";
    let edits = vec![span(8..13, "3"), span(0..3, "1"), span(4..7, "")];
    let spans = Spans::new(edits, text).unwrap();
    assert_eq!(spans.apply(text).unwrap(), "1  3");
    assert_eq!(spans.whole(text).unwrap(), span(0..13, "1  3"));
    assert_eq!(spans.apply("another"), None);
}

#[test]
fn several_insertions_at_one_place_keep_their_order() {
    let edits = vec![span(1..1, "x"), span(1..1, "y"), span(1..2, "B")];
    let spans = Spans::new(edits, "abc").unwrap();
    assert_eq!(spans.apply("abc").unwrap(), "axyBc");
}

#[test]
fn edits_that_cannot_be_made_are_refused() {
    let new = |edits: Vec<Span>, text| Spans::new(edits, text).unwrap_err();
    let twice = vec![span(0..3, ""), span(2..4, "")];
    assert_eq!(new(twice, "abcdef"), Misplaced::Overlap);
    assert_eq!(new(vec![span(0..9, "")], "abc"), Misplaced::Outside);
    assert_eq!(new(vec![span(0..1, "")], "ё"), Misplaced::Outside);
}

#[test]
fn between_two_texts_only_what_differs_is_told() {
    for (old, new, wanted) in [
        ("one\ntwo\n", "one\ntwo\n", vec![]),
        ("one\ntwo\n", "one\ntoo\n", vec![(5..6, "o")]),
        ("one\n", "one\ntwo\n", vec![(4..4, "two\n")]),
        ("one\ntwo\nthree\n", "one\nthree\n", vec![(4..8, "")]),
        ("счёт\n", "счет\n", vec![(4..6, "е")]),
        ("a👩‍👩‍👧b\n", "a👩‍👩‍👦b\n", vec![(15..19, "👦")]),
        ("", "one", vec![(0..0, "one")]),
        ("one", "", vec![(0..3, "")]),
    ] {
        let spans = Spans::between(old, new);
        assert_eq!(told(&spans), wanted, "{old:?} to {new:?}");
        assert_eq!(spans.apply(old).unwrap(), new);
        assert_eq!(spans.is_empty(), old == new);
    }
}

#[test]
fn a_place_goes_with_the_text_around_it() {
    let old = "one\ntwo\nthree\n";
    let at_two = old.find("two").unwrap();
    for (new, from, wanted) in [
        ("zero\none\ntwo\nthree\n", at_two, 9),
        ("one\nnew\ntwo\nthree\n", at_two, 8),
        ("one\nthree\n", at_two + 1, 4),
        ("one\ntwo\nthree\nfour\n", at_two + 2, at_two + 2),
        ("one!\ntwo\nthree\n", 3, 3),
        ("one!\ntwo\nthree\n", at_two, at_two + 1),
        ("one\ntwo\nthree\nfour\n", old.len(), old.len() + 5),
    ] {
        let spans = Spans::between(old, new);
        assert_eq!(spans.carry(from), wanted, "{from} in {new:?}");
    }
}

#[test]
fn a_stretch_does_not_grow_by_what_is_put_in_at_its_ends() {
    let old = "one two three\n";
    let two = old.find("two").unwrap()..old.find(" three").unwrap();
    for (new, wanted) in [
        ("one two\n three\n", "two"),
        ("one two\n\n three\n", "two"),
        ("one twos three\n", "two"),
        ("one a two three\n", "two"),
        ("one\ntwo three\n", "two"),
        ("zero\none two three\n", "two"),
        ("one t-w-o three\n", "t-w-o"),
        ("one too three\n", "too"),
        ("one  three\n", ""),
    ] {
        let carried = Spans::between(old, new).carry_range(&two);
        assert_eq!(&new[carried], wanted, "in {new:?}");
    }
    let (lines, longer) = ("one\ntwo\n", "one\nnew\ntwo\n");
    let second = lines.find("two").unwrap()..lines.len();
    let edits = Spans::between(lines, longer);
    assert_eq!(&longer[edits.carry_range(&second)], "two\n");
    assert_eq!(edits.carry_range(&(4..4)), 8..8, "one of no length too");
}

#[test]
fn any_two_texts_become_one_another() {
    let mut dice = Dice::thrown("any_two_texts_become_one_another");
    let letters = ["a", "b", "\n", "ё", "👦", " ", "\r"];
    for round in 0..3_000 {
        let mut text = || -> String {
            let length = dice.below(24);
            (0..length)
                .map(|_| letters[dice.below(letters.len())])
                .collect()
        };
        let (old, new) = (text(), text());
        let spans = Spans::between(&old, &new);
        assert_eq!(spans.apply(&old).unwrap(), new, "{round}: {old:?}");
        if let Some(Span {
            old: range,
            new: whole,
        }) = spans.whole(&old)
        {
            let mut one = old.clone();
            one.replace_range(range, &whole);
            assert_eq!(one, new, "{round}: {old:?}");
        }
        for (place, _) in old.char_indices() {
            assert!(
                new.is_char_boundary(spans.carry(place)),
                "{round}: {place} {old:?}"
            );
            let carried = spans.carry_range(&(place..old.len()));
            assert!(
                carried.start <= carried.end && new.get(carried.clone()).is_some(),
                "{round}: {place} {old:?} {carried:?}"
            );
        }
    }
}

#[test]
fn edits_are_taken_back_by_what_was_there() {
    let text = "one two one three";
    let edit = |old, new: &str| Span {
        old,
        new: new.to_owned(),
    };
    let edits = vec![edit(0..3, "first"), edit(7..7, "!"), edit(8..12, "")];
    let edits = Spans::new(edits, text).unwrap();
    let now = edits.apply(text).unwrap();
    assert_eq!(now, "first two! three");
    let back = edits.back(|place| text[place].to_owned());
    assert_eq!(back.apply(&now).unwrap(), text);
}
