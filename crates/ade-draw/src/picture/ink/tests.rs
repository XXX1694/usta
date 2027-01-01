use crate::model::Picture;
use crate::picture::{Change, clean};

fn rooted(root: &str) -> Picture {
    let asked = format!(
        "<svg viewBox='0 0 600 360' {root}><rect x='20' y='20' width='560' height='320'/><circle \
         cx='200' cy='180' r='70' fill='#2ddcc8'/></svg>"
    );
    clean(&asked).unwrap().picture
}

fn head(picture: &Picture) -> &str {
    &picture.svg[..picture.svg.find('>').unwrap()]
}

#[test]
fn an_ink_seen_through_wholly_is_no_ink_whatever_its_spelling() {
    for root in [
        "fill='rgba(0,0,0,0)'",
        "fill='#0000'",
        "fill='#00000000'",
        "fill='hsla(0, 0%, 0%, 0)'",
        "fill='RGBA(0, 0, 0, 0.0)'",
        "fill='rgb(0 0 0 / 0)'",
        "fill='#FFF0'",
        "fill='transparent'",
        "fill='context-fill'",
        "fill='context-stroke' color='#0000'",
        "fill='currentColor' color='#0000'",
        "fill='currentcolor' color='rgba(0,0,0,0)'",
        "fill='rgba(0,0,0,0)' color='hsla(0, 0%, 0%, 0)'",
    ] {
        assert_eq!(rooted(root).in_the_ink_of_the_page(), None, "{root}");
    }
}

#[test]
fn an_ink_seen_through_in_part_keeps_how_much_one_sees_through_it() {
    for (root, lit) in [
        ("fill='rgba(0,0,0,0.5)'", " fill=\"#ededed80\""),
        ("fill='#0008'", " fill=\"#ededed88\""),
        ("fill='#00000003'", " fill=\"#ededed03\""),
        (
            "fill='currentColor' color='rgba(0,0,0,0.2)'",
            " fill=\"#ededed33\" color=\"#ededed33\"",
        ),
        ("fill='#000f'", " fill=\"#ededed\""),
        ("fill='rgb(0,0,0)'", " fill=\"#ededed\""),
        ("fill='hsl(0, 0%, 4%)'", " fill=\"#ededed\""),
        ("fill='Black'", " fill=\"#ededed\""),
    ] {
        let changed = rooted(root).in_the_ink_of_the_page();
        let changed = changed.unwrap_or_else(|| panic!("{root} was not changed"));
        assert!(head(&changed).contains(lit), "{root}: {}", head(&changed));
    }
}

#[test]
fn a_light_ink_is_left_however_it_is_spelled() {
    for root in [
        "fill='white'",
        "fill='rgb(237, 237, 237)'",
        "fill='hsl(170, 70%, 50%)'",
        "fill='rgba(255,255,255,0.4)'",
        "fill='currentColor' color='gainsboro'",
        "fill='currentColor'",
    ] {
        assert_eq!(rooted(root).in_the_ink_of_the_page(), None, "{root}");
    }
}

#[test]
fn black_parts_are_left_when_the_ink_of_the_page_would_show_what_the_black_ink_hides() {
    let all = 1_000_000;
    let a_legend = Change {
        taken: 29_000,
        unseen: 25_000,
        edges: 12_000,
        lost: 8_000,
        gained: 29_000,
    };
    assert!(a_legend.leaves_black_parts(all));
    let on_a_white_sheet = Change {
        gained: 0,
        ..a_legend
    };
    assert!(!on_a_white_sheet.leaves_black_parts(all));
    let a_tone_of_the_palette = Change {
        unseen: 600,
        ..a_legend
    };
    assert!(!a_tone_of_the_palette.leaves_black_parts(all));
    let a_speck = Change {
        taken: 400,
        unseen: 400,
        gained: 29_000,
        ..a_legend
    };
    assert!(!a_speck.leaves_black_parts(all));
    assert!(!Change::default().leaves_black_parts(all));
}
