use std::env;
use std::fs;
use std::sync::Arc;

use ade_core::Program;
use ade_lsp::Standing;
use ade_ui::editor::desk::How;
use ade_ui::editor::reasons::Reason;
use ade_ui::ids;
use gpui_kit::TestAppContext;
use gpui_kit::test::TestWindowExt as _;

use crate::files_tree::{Yard, yard};
use crate::pretend::{LOG, MODE, OTHER};
use crate::support::{frame, wait_until};

const CRATE: [&str; 2] = ["Cargo.toml", "src/total.rs"];
const TEXT: &str =
    "fn total() {}\nlet \u{446}\u{435}\u{43d}\u{430} = \"\u{1f389}\"; total();\nbad\n";

impl Yard<'_> {
    fn has_a_server(&mut self, mode: &'static str) {
        let log = self.room.path().join("log");
        let other = fs::read_to_string(self.room.path().join("other"));
        let other = other.unwrap_or_default();
        let finds = move |_: &'static str| {
            let me = env::current_exe().unwrap();
            let program = Program::at("/usr/bin/env").with(&[
                &format!("{MODE}={mode}"),
                &format!("{LOG}={}", log.display()),
                &format!("{OTHER}={other}"),
                &me.to_string_lossy(),
                "--exact",
                "pretend::serves",
                "--nocapture",
                "--test-threads=1",
            ]);
            (mode != "missing").then_some(program)
        };
        self.page
            .update(self.cx, |page, _| page.finds_servers_by(Arc::new(finds)));
    }

    fn opens_the_crate(&mut self, text: &str) {
        let path = self.path("src/total.rs");
        fs::write(&path, text).unwrap();
        self.cx.update(|window, cx| {
            self.page
                .update(cx, |page, cx| page.open(&path, How::ToStay, window, cx));
        });
        frame(self.cx);
        frame(self.cx);
    }

    fn reason(&mut self) -> Option<Reason> {
        let path = self.path("src/total.rs");
        self.page
            .update(self.cx, |page, cx| page.reason_of_the_server(&path, cx))
    }

    fn answers(&mut self, button: usize) {
        self.cx
            .update(|window, cx| window.click(ids::code_act(button), cx));
        frame(self.cx);
    }

    fn waits_until_it_stands(&mut self, wanted: impl Fn(&Standing) -> bool) {
        let (path, page) = (self.path("src/total.rs"), self.page.clone());
        wait_until(self.cx, "the server to stand so", |cx| {
            page.read_with(cx, |page, _| {
                page.tongues().standing(&path).is_some_and(&wanted)
            })
        });
    }

    fn mistakes(&self) -> Vec<String> {
        self.page.read_with(self.cx, |page, cx| {
            let front = page.front().unwrap().read(cx);
            let text = front.field().unwrap().read(cx).text().to_string();
            let mistakes = front.mistakes().iter();
            mistakes
                .map(|mistake| text[mistake.place.clone()].to_owned())
                .collect()
        })
    }

    fn waits_for_mistakes(&mut self, wanted: &[&str]) {
        let page = self.page.clone();
        wait_until(self.cx, "the mistakes", |cx| {
            page.read_with(cx, |page, cx| {
                page.front().unwrap().read(cx).mistakes().len() == wanted.len()
            })
        });
        assert_eq!(self.mistakes(), wanted);
    }

    fn cursor(&self) -> (usize, usize) {
        self.page.read_with(self.cx, |page, cx| {
            let field = page.front().unwrap().read(cx).field().unwrap();
            let chosen = field.read(cx).selected_range();
            (chosen.start, chosen.end)
        })
    }
}

#[gpui_kit::test]
fn a_server_starts_only_when_the_person_allows_it_and_shows_mistakes(cx: &mut TestAppContext) {
    let mut yard = yard(cx, &CRATE);
    yard.has_a_server("");
    yard.opens_the_crate(TEXT);
    assert_eq!(yard.reason(), Some(Reason::MayServe("rust-analyzer")));
    assert!(!yard.room.path().join("log").exists(), "nothing was run");
    yard.answers(0);
    yard.waits_until_it_stands(|it| *it == Standing::Ready);
    assert_eq!(yard.reason(), None);
    yard.waits_for_mistakes(&["bad"]);
    let has = |yard: &mut Yard<'_>, id: &'static str| {
        frame(yard.cx);
        yard.cx.update(|window, _| window.try_find(id).is_some())
    };
    assert!(has(&mut yard, ids::CODE_MISTAKES), "how many of them");
    assert!(!has(&mut yard, ids::CODE_SAYING), "the cursor is elsewhere");
    yard.presses("f8");
    let place = TEXT.find("bad").unwrap();
    assert_eq!(yard.cursor(), (place, place));
    assert!(has(&mut yard, ids::CODE_SAYING), "the words of this one");
    yard.presses("cmd-up");
    yard.cx.simulate_input("// bad\n");
    assert_eq!(yard.mistakes(), ["bad"], "it goes with its line");
    yard.waits_for_mistakes(&["bad", "bad"]);
}

#[gpui_kit::test]
fn a_key_leads_to_the_definition(cx: &mut TestAppContext) {
    let mut yard = yard(cx, &CRATE);
    yard.has_a_server("");
    yard.opens_the_crate(TEXT);
    yard.answers(0);
    yard.waits_until_it_stands(|it| *it == Standing::Ready);
    yard.presses("down end left left left left");
    yard.presses("f12");
    let page = yard.page.clone();
    wait_until(yard.cx, "the definition", |cx| {
        page.read_with(cx, |page, cx| {
            let field = page.front().unwrap().read(cx).field().unwrap();
            field.read(cx).selected_range() == (3..8)
        })
    });
}

#[gpui_kit::test]
fn a_missing_server_and_one_that_fell_say_what_to_do(cx: &mut TestAppContext) {
    let mut yard = yard(cx, &CRATE);
    yard.has_a_server("missing");
    yard.opens_the_crate(TEXT);
    yard.answers(0);
    yard.waits_until_it_stands(|it| matches!(it, Standing::Missing { .. }));
    let missing = Reason::NoServer {
        program: "rust-analyzer",
        install: "rustup component add rust-analyzer",
    };
    assert_eq!(yard.reason(), Some(missing));
    frame(yard.cx);
    yard.answers(0);
    let copied = yard.cx.read_from_clipboard().and_then(|it| it.text());
    assert_eq!(
        copied.as_deref(),
        Some("rustup component add rust-analyzer")
    );
    yard.answers(1);
    assert_eq!(yard.reason(), None, "it is not shown again");
}

#[gpui_kit::test]
fn a_refusal_is_remembered_for_the_project(cx: &mut TestAppContext) {
    let mut yard = yard(cx, &CRATE);
    yard.has_a_server("");
    yard.opens_the_crate(TEXT);
    yard.answers(1);
    assert_eq!(yard.reason(), None);
    assert!(!yard.room.path().join("log").exists());
}

#[gpui_kit::test]
fn symbols_and_references_are_found_in_the_palette(cx: &mut TestAppContext) {
    const TWO: &str = "fn total() {}\nfn rate() { total() }\ntotal();\n";
    let mut yard = yard(cx, &CRATE);
    yard.has_a_server("knows-all");
    yard.opens_the_crate(TWO);
    yard.presses("cmd-shift-o");
    frame(yard.cx);
    yard.presses("escape escape");
    yard.answers(0);
    yard.waits_until_it_stands(|it| *it == Standing::Ready);
    let is_shut = |yard: &mut Yard<'_>| {
        wait_until(yard.cx, "the palette to go", |cx| {
            cx.update(|window, _| window.try_find(ids::PALETTE).is_none())
        });
        frame(yard.cx);
    };
    for (key, typed) in [("cmd-shift-o", "rat"), ("cmd-t", "rate")] {
        yard.presses("cmd-up");
        yard.presses(key);
        yard.types(typed);
        yard.cx
            .executor()
            .advance_clock(std::time::Duration::from_millis(200));
        yard.presses("enter");
        is_shut(&mut yard);
        let at = TWO.find("rate").unwrap();
        assert_eq!(yard.cursor(), (at, at), "{key}");
    }
    yard.presses("cmd-up right right right");
    yard.presses("shift-f12");
    wait_until(yard.cx, "the places", |cx| {
        cx.update(|window, _| window.try_find(ids::PALETTE).is_some())
    });
    yard.presses("down enter");
    is_shut(&mut yard);
    let second = TWO.match_indices("total").nth(1).unwrap().0;
    assert_eq!(yard.cursor(), (second, second + 5));
}

impl Yard<'_> {
    fn labels(&self) -> Vec<String> {
        self.page.read_with(self.cx, |page, _| {
            let offering = page.offering();
            let labels = offering.map(|offering| offering.labels());
            let labels = labels.unwrap_or_default().into_iter();
            labels.map(str::to_owned).collect()
        })
    }

    fn types_and_waits_for(&mut self, typed: &str, wanted: &[&str]) {
        self.cx.simulate_input(typed);
        self.cx
            .executor()
            .advance_clock(std::time::Duration::from_millis(150));
        let page = self.page.clone();
        wait_until(self.cx, "the offers", |cx| {
            page.read_with(cx, |page, _| {
                page.offering()
                    .is_some_and(|offering| offering.labels() == wanted)
            })
        });
        frame(self.cx);
    }

    fn sweep(&self) -> Option<Reason> {
        let path = self.path("src/total.rs");
        self.page
            .read_with(self.cx, |page, _| page.reason_of_the_sweep(&path))
    }

    fn waits_for_the_sweep(&mut self) {
        let (page, path) = (self.page.clone(), self.path("src/total.rs"));
        wait_until(self.cx, "the count of what changed", |cx| {
            page.read_with(cx, |page, _| page.reason_of_the_sweep(&path).is_some())
        });
    }

    fn knows_of_another(&self, other: &std::path::Path) {
        let address = ade_lsp::uri::of(other);
        fs::write(self.room.path().join("other"), address).unwrap();
    }

    fn has_a_ready_server(&mut self, text: &str) {
        self.has_a_server("knows-all");
        self.opens_the_crate(text);
        self.answers(0);
        self.waits_until_it_stands(|it| *it == Standing::Ready);
    }
}

#[gpui_kit::test]
fn a_word_is_offered_while_it_is_typed_and_brings_its_import(cx: &mut TestAppContext) {
    let mut yard = yard(cx, &CRATE);
    yard.has_a_ready_server("fn a() {}\n\n");
    yard.presses("cmd-down");
    yard.types_and_waits_for("ha", &["has_all", "HashMap", "HashSet"]);
    assert!(
        yard.cx
            .update(|window, _| window.try_find(ids::CODE_OFFERS).is_some())
    );
    yard.presses("down enter");
    assert!(yard.labels().is_empty());
    let page = yard.page.clone();
    wait_until(yard.cx, "the import", |cx| {
        page.read_with(cx, |page, cx| {
            let field = page.front().unwrap().read(cx).field().unwrap();
            field.read(cx).text().to_string().starts_with("use map;")
        })
    });
    assert_eq!(yard.text(), "use map;\nfn a() {}\n\nHashMap");
    assert_eq!(yard.cursor(), (27, 27), "it stays behind the word");
}

#[gpui_kit::test]
fn the_places_of_a_snippet_are_walked_by_tab(cx: &mut TestAppContext) {
    let mut yard = yard(cx, &CRATE);
    yard.has_a_ready_server("fn a() {}\n\n");
    yard.presses("cmd-down");
    yard.types_and_waits_for("has_", &["has_all"]);
    yard.presses("tab");
    assert_eq!(yard.text(), "fn a() {}\n\nhas_all(list, of)");
    assert_eq!(yard.cursor(), (19, 23));
    yard.cx.simulate_input("them");
    yard.presses("tab");
    assert_eq!(yard.cursor(), (25, 27));
    yard.presses("shift-tab");
    assert_eq!(yard.cursor(), (19, 23), "and back");
    yard.presses("tab tab");
    assert_eq!(yard.text(), "fn a() {}\n\nhas_all(them, of)");
    assert_eq!(yard.cursor(), (28, 28));
}

#[gpui_kit::test]
fn nothing_is_offered_in_a_comment_or_after_escape(cx: &mut TestAppContext) {
    let mut yard = yard(cx, &CRATE);
    yard.has_a_ready_server("fn a() {}\n\n");
    yard.presses("cmd-down");
    yard.types_and_waits_for("ha", &["has_all", "HashMap", "HashSet"]);
    yard.presses("escape");
    assert!(yard.labels().is_empty());
    yard.presses("enter");
    assert_eq!(yard.text(), "fn a() {}\n\nha\n", "a key does its own work");
    yard.cx.simulate_input("// ha");
    yard.cx
        .executor()
        .advance_clock(std::time::Duration::from_millis(500));
    frame(yard.cx);
    assert!(yard.labels().is_empty());
}

#[gpui_kit::test]
fn a_symbol_is_renamed_where_it_stands(cx: &mut TestAppContext) {
    const TWO: &str = "fn total() {}\nfn rate() { total() }\n";
    let mut yard = yard(cx, &CRATE);
    yard.has_a_ready_server(TWO);
    yard.presses("cmd-up right right right");
    yard.presses("f2");
    frame(yard.cx);
    yard.cx.simulate_input("sum");
    yard.presses("enter");
    let page = yard.page.clone();
    wait_until(yard.cx, "the new name", |cx| {
        page.read_with(cx, |page, _| page.renaming().is_none())
    });
    let renamed = "fn sum() {}\nfn rate() { sum() }\n";
    assert_eq!(yard.text(), renamed);
    let path = yard.path("src/total.rs");
    wait_until(yard.cx, "the file on the disk", |_| {
        fs::read_to_string(&path).unwrap() == renamed
    });
    let swept = Reason::Swept {
        places: 2,
        files: 1,
    };
    assert_eq!(yard.sweep(), Some(swept));
    frame(yard.cx);
    yard.answers(0);
    assert_eq!(yard.text(), TWO, "all of it at once");
    assert_eq!(yard.sweep(), None);
}

#[gpui_kit::test]
fn a_symbol_of_two_files_is_shown_before_it_is_renamed(cx: &mut TestAppContext) {
    let mut yard = yard(cx, &["Cargo.toml", "src/total.rs", "src/other.rs"]);
    let other = yard.path("src/other.rs");
    fs::write(&other, "total();\n").unwrap();
    yard.knows_of_another(&other);
    yard.has_a_ready_server("fn total() {}\n");
    yard.presses("cmd-up right right right");
    yard.presses("f2");
    frame(yard.cx);
    yard.cx.simulate_input("sum");
    yard.presses("enter");
    let page = yard.page.clone();
    wait_until(yard.cx, "the files", |cx| {
        page.read_with(cx, |page, _| {
            page.renaming().is_some_and(|it| it.sweeps().len() == 2)
        })
    });
    assert_eq!(fs::read_to_string(&other).unwrap(), "total();\n", "not yet");
    frame(yard.cx);
    yard.presses("enter");
    wait_until(yard.cx, "the other file", |_| {
        fs::read_to_string(&other).unwrap() == "sum();\n"
    });
    assert_eq!(yard.text(), "fn sum() {}\n");
    yard.waits_for_the_sweep();
    frame(yard.cx);
    yard.answers(0);
    wait_until(yard.cx, "the other file as it was", |_| {
        fs::read_to_string(&other).unwrap() == "total();\n"
    });
    assert_eq!(yard.text(), "fn total() {}\n");
}

#[gpui_kit::test]
fn a_file_is_formatted_by_its_server(cx: &mut TestAppContext) {
    let mut yard = yard(cx, &CRATE);
    yard.has_a_ready_server("fn  a()  {}\n");
    yard.page
        .update_in(yard.cx, |page, window, cx| page.forms(window, cx));
    let page = yard.page.clone();
    wait_until(yard.cx, "the form", |cx| {
        page.read_with(cx, |page, cx| {
            let field = page.front().unwrap().read(cx).field().unwrap();
            *field.read(cx).text() == *"fn a() {}\n"
        })
    });
}
