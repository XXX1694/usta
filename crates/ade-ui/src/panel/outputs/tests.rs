use ade_core::{Stage, TraceKind};

use super::*;
use crate::detail::diff_lines;

#[test]
fn file_inside_project_is_shown_relative_to_it() {
    let root = Path::new("/Users/dev/app");
    assert_eq!(
        display_path("/Users/dev/app/src/main.rs", root),
        "src/main.rs"
    );
}

#[test]
fn file_outside_project_keeps_its_path() {
    let root = Path::new("/Users/dev/app");
    assert_eq!(
        display_path("/Users/dev/other/main.rs", root),
        "/Users/dev/other/main.rs"
    );
}

#[test]
fn sibling_with_shared_name_prefix_keeps_its_path() {
    let root = Path::new("/Users/dev/app");
    assert_eq!(
        display_path("/Users/dev/app2/main.rs", root),
        "/Users/dev/app2/main.rs"
    );
}

#[test]
fn relative_path_is_kept_as_it_is() {
    let root = Path::new("/Users/dev/app");
    assert_eq!(display_path("src/lib.rs", root), "src/lib.rs");
}

#[test]
fn project_root_itself_keeps_its_path() {
    let root = Path::new("/Users/dev/app");
    assert_eq!(display_path("/Users/dev/app", root), "/Users/dev/app");
}

fn session() -> TaskSession {
    TaskSession::new("Shop", "", "/work/shop")
}

fn edit(of: &TaskSession, file: &str, lines: usize) -> Arc<TraceEvent> {
    let payload = TracePayload::FileEdit {
        path: format!("/work/shop/{file}"),
        added: u32::try_from(lines).unwrap(),
        removed: 0,
        diff: format!("@@ -1,0 +1,{lines} @@\n{}", "+one\n".repeat(lines)),
    };
    let event = TraceEvent::new(of.id, Stage::Direct, "claude", TraceKind::FileEdit, file);
    Arc::new(event.with_payload(payload).finished())
}

fn told(events: &[Arc<TraceEvent>]) -> Timeline {
    Timeline::from_events(events.iter().cloned())
}

#[test]
fn a_file_becomes_lines_when_it_is_looked_at_and_only_once() {
    let of = session();
    let mut timeline = told(&[
        edit(&of, "cart.rs", 30),
        edit(&of, "total.rs", 5),
        edit(&of, "cart.rs", 50),
    ]);
    let mut outputs = Outputs::default();
    assert_eq!(outputs.count(&of, Some(&timeline)), 2);
    assert!(outputs.files.is_none(), "a count reads no diff");
    let before = outputs.files(&of, Some(&timeline));
    assert!(before.iter().all(|file| file.lines.get().is_none()));

    let lines = before[0].lines();
    assert_eq!(lines.len(), layout::DIFF_LINES);
    assert_eq!(lines[59].text, "\u{2026} 23 more lines");
    let whole: Vec<_> = before[0].diffs().flat_map(diff_lines).collect();
    assert_eq!(whole.len(), 82);
    assert_eq!(lines[..59], whole[..59]);

    timeline.apply(edit(&of, "total.rs", 1));
    let after = outputs.files(&of, Some(&timeline));
    assert!(Rc::ptr_eq(&before[0], &after[0]), "it was not read again");
    assert!(!Rc::ptr_eq(&before[1], &after[1]));
    assert_eq!((after[1].added, after[1].lines().len()), (6, 8));
    assert_ne!(after[1].weight(), before[1].weight());
    assert!(Rc::ptr_eq(&after, &outputs.files(&of, Some(&timeline))));
}

#[test]
fn the_files_of_one_session_are_not_shown_in_another() {
    let (one, other) = (session(), session());
    let mut outputs = Outputs::default();
    let mine = outputs.files(&one, Some(&told(&[edit(&one, "cart.rs", 1)])));
    let theirs = outputs.files(&other, Some(&told(&[edit(&other, "cart.rs", 1)])));
    assert_eq!((mine.len(), theirs.len()), (1, 1));
    assert!(!Rc::ptr_eq(&mine[0], &theirs[0]));
    assert_eq!(outputs.count(&other, None), 0);
    assert!(outputs.files(&other, None).is_empty());
}
