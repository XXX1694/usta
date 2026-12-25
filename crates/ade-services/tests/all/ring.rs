use std::time::{Duration, Instant};

use ade_services::{Page, Part, Ring};

fn texts(page: &Page) -> Vec<&str> {
    page.lines.iter().map(|line| &*line.text).collect()
}

#[test]
fn lines_come_whole_however_they_are_torn() {
    let (mut ring, now) = (Ring::default(), Instant::now());
    let told = "one\r\nдва\n\n\u{1b}[31mred\u{1b}[0m \u{7}bell\ta\n10%\r100%\nlast";
    for byte in told.as_bytes() {
        ring.push(std::slice::from_ref(byte), now);
    }
    let page = ring.page();
    assert_eq!(texts(&page), ["one", "два", "", "red bell\ta", "100%"]);
    assert!(!page.is_over);
    ring.ends(now);
    let page = ring.page();
    assert_eq!(texts(&page).last(), Some(&"last"));
    assert!(page.is_over);
    let numbers: Vec<u64> = page.lines.iter().map(|line| line.number).collect();
    assert_eq!(numbers, [0, 1, 2, 3, 4, 5]);
}

#[test]
fn a_flood_keeps_the_newest_lines_and_counts_what_nobody_saw() {
    let (mut ring, now) = (Ring::default(), Instant::now());
    let lines = |from: usize, to: usize| -> String {
        (from..to)
            .map(|number| format!("line {number}\n"))
            .collect()
    };
    ring.push(lines(0, 3_000).as_bytes(), now);
    assert_eq!(ring.page().skipped, 0);
    ring.push(lines(3_000, 8_000).as_bytes(), now);
    let page = ring.page();
    assert_eq!(
        (page.lines.len(), page.skipped),
        (5_000, 0),
        "all were shown"
    );
    ring.push(lines(8_000, 20_400).as_bytes(), now);
    let page = ring.page();
    assert_eq!(page.skipped, 7_400);
    assert_eq!(&*page.lines[0].text, "line 15400");
}

#[test]
fn long_lines_are_cut_and_the_ring_stays_under_its_weight() {
    let (mut ring, now) = (Ring::default(), Instant::now());
    let endless = "щ".repeat(3_000_000);
    ring.push(endless.as_bytes(), now);
    ring.push(b"\nshort\n", now);
    let page = ring.page();
    assert!(page.lines[0].text.len() <= 4 * 1024 + 3);
    assert!(page.lines[0].text.ends_with('…'));
    assert_eq!(&*page.lines[1].text, "short");
    let wide = format!("{}\n", "x".repeat(4_000)).repeat(4_900);
    ring.push(wide.as_bytes(), now);
    let weight: usize = ring.page().lines.iter().map(|line| line.text.len()).sum();
    assert!(weight <= 4 * 1024 * 1024 && weight > 4 * 1024 * 1024 - 8_000);
}

#[test]
fn a_trace_belongs_to_the_fault_above_it() {
    let (mut ring, now) = (Ring::default(), Instant::now());
    let told = "ready\nTraceback (most recent call last):\n  File \"app.py\", line 3\n\
                ValueError: 41\nready\nERROR payment refused\n    at pay (a.js:3)\n\
                Caused by: no route\nready\n";
    ring.push(told.as_bytes(), now);
    let page = ring.page();
    let parts: Vec<Part> = page.lines.iter().map(|line| line.part).collect();
    use Part::{Fault, Plain, Trace};
    assert_eq!(
        parts,
        [
            Plain, Fault, Trace, Trace, Plain, Fault, Trace, Trace, Plain
        ]
    );
    assert_eq!(page.faults(), 2);
    ring.push(b"ERROR again\n", now);
    ring.push(b"  not of it\n", now + Duration::from_millis(250));
    let parts = ring.page().lines;
    assert_eq!(parts.last().unwrap().part, Plain, "silence ends a trace");
}

#[test]
fn a_mark_that_nobody_sees_does_not_come_to_the_screen() {
    let mut ring = Ring::default();
    ring.push("pay\u{202e}load\u{200b} ok\n".as_bytes(), Instant::now());
    assert_eq!(texts(&ring.page()), ["payload ok"]);
}
