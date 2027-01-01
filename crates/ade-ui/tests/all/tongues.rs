use std::env;
use std::fs;
use std::sync::Arc;

use ade_core::Program;
use ade_lsp::Standing;
use ade_ui::bar::cell::What;
use ade_ui::editor::desk::How;
use ade_ui::editor::facts::{self, Facts, Place, Speaker, Speaks};
use ade_ui::editor::reasons::Reason;
use ade_ui::{ids, prefs};
use gpui_kit::component::WindowExt as _;
use gpui_kit::test::TestWindowExt as _;
use gpui_kit::{TestAppContext, px, size};

use crate::files_tree::{Yard, yard};
use crate::pretend_server::{LOG, MODE, OTHER};
use crate::support::wakeups::live_for;
use crate::support::{frame, wait_until};

pub const CRATE: [&str; 2] = ["Cargo.toml", "src/total.rs"];
const TEXT: &str =
    "fn total() {}\nlet \u{446}\u{435}\u{43d}\u{430} = \"\u{1f389}\"; total();\nbad\n";

impl Yard<'_> {
    pub fn has_a_server(&mut self, mode: &'static str) {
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
                "pretend_server::serves",
                "--nocapture",
                "--test-threads=1",
            ]);
            (mode != "missing").then_some(program)
        };
        self.page
            .update(self.cx, |page, _| page.finds_servers_by(Arc::new(finds)));
    }

    pub fn opens_the_crate(&mut self, text: &str) {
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

    pub fn answers(&mut self, button: usize) {
        self.cx
            .update(|window, cx| window.click(ids::code_act(button), cx));
        frame(self.cx);
    }

    pub fn waits_until_it_stands(&mut self, wanted: impl Fn(&Standing) -> bool) {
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

    pub fn told_below(&mut self) -> Vec<(What, String)> {
        frame(self.cx);
        self.shell.read_with(self.cx, |shell, cx| {
            let bar = shell.bar().read(cx);
            let cells = bar.row().cells().map(|cell| {
                let words = cell.runs.iter().map(|run| run.text.as_str());
                (cell.what, words.collect::<String>())
            });
            cells.collect()
        })
    }

    pub fn waits_for_one_mistake(&mut self) {
        self.waits_for_mistakes(&["bad"]);
    }

    pub fn cursor(&self) -> (usize, usize) {
        self.page.read_with(self.cx, |page, cx| {
            let field = page.front().unwrap().read(cx).field().unwrap();
            let chosen = field.read(cx).selected_range();
            (chosen.start, chosen.end)
        })
    }

    pub fn has_a_ready_server(&mut self, text: &str) {
        self.has_a_server("knows-all");
        self.opens_the_crate(text);
        self.answers(0);
        self.waits_until_it_stands(|it| *it == Standing::Ready);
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
    let below = (What::Server, "rust-analyzer, 1 error".to_owned());
    for is_shown in [false, true] {
        yard.cx.update(|_, cx| {
            prefs::change(cx, |prefs| prefs.status_bar = is_shown);
        });
        assert_eq!(has(&mut yard, ids::CODE_MISTAKES), !is_shown, "told once");
    }
    assert!(yard.told_below().contains(&below), "how many of them");
    assert!(!has(&mut yard, ids::CODE_SAYING), "the cursor is elsewhere");
    yard.presses("f8");
    let place = TEXT.find("bad").unwrap();
    assert_eq!(yard.cursor(), (place, place));
    assert!(has(&mut yard, ids::CODE_SAYING), "the words of this one");
    let spoken = yard.cx.update(|window, _| {
        let said = window.try_find(ids::CODE_SAYING)?;
        said.label().map(str::to_owned)
    });
    assert_eq!(spoken.as_deref(), Some("bad!"), "said aloud too");
    yard.presses("cmd-up");
    yard.cx.simulate_input("// bad\n");
    let told = yard.mistakes();
    assert!(!told.is_empty(), "it goes with its line");
    assert!(told.iter().all(|word| word == "bad"), "{told:?}");
    yard.waits_for_mistakes(&["bad", "bad"]);
}

#[gpui_kit::test]
fn an_answer_for_the_text_before_the_last_key_lies_on_its_words(cx: &mut TestAppContext) {
    let mut yard = yard(cx, &CRATE);
    yard.has_a_server("lags");
    yard.opens_the_crate(TEXT);
    yard.answers(0);
    yard.waits_until_it_stands(|it| *it == Standing::Ready);
    yard.waits_for_one_mistake();
    yard.presses("cmd-up");
    yard.cx.simulate_input("// bad\n");
    yard.waits_for_mistakes(&["bad", "bad"]);
}

#[gpui_kit::test]
fn what_would_run_is_read_whole_in_a_narrow_window_too(cx: &mut TestAppContext) {
    let mut yard = yard(cx, &CRATE);
    yard.has_a_server("");
    yard.opens_the_crate(TEXT);
    let mut height = |width: f32| {
        yard.cx.simulate_resize(size(px(width), px(640.)));
        frame(yard.cx);
        yard.cx
            .update(|window, _| window.find(ids::CODE_REASON).bounds().size.height)
    };
    assert!(height(880.) > height(2_400.), "it goes on in the next line");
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
            live_for(std::time::Duration::from_millis(50), cx);
            !cx.update(|window, cx| window.has_active_dialog(cx))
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
        live_for(std::time::Duration::from_millis(50), cx);
        cx.update(|window, cx| window.has_active_dialog(cx))
    });
    yard.presses("down enter");
    is_shut(&mut yard);
    let second = TWO.match_indices("total").nth(1).unwrap().0;
    assert_eq!(yard.cursor(), (second, second + 5));
}

#[gpui_kit::test]
fn the_bar_below_hears_where_the_cursor_is_and_what_the_server_found(cx: &mut TestAppContext) {
    let mut yard = yard(cx, &CRATE);
    let nothing = yard.cx.update(|_, cx| facts::facts(cx));
    assert_eq!(nothing, Facts::default());
    yard.has_a_ready_server(TEXT);
    yard.waits_for_one_mistake();
    yard.presses("cmd-up down cmd-right");
    let told = yard.cx.update(|_, cx| facts::facts(cx));
    let letters = TEXT.lines().nth(1).unwrap().chars().count();
    let place = Place {
        line: 2,
        letter: letters + 1,
    };
    let speaker = Speaker {
        name: "rust-analyzer",
        speaks: Speaks::Ready,
        errors: 1,
        first: Some("bad!".to_owned()),
    };
    assert_eq!((told.place, told.speaker), (Some(place), Some(speaker)));
    let wanted = [
        (What::Server, "rust-analyzer, 1 error".to_owned()),
        (What::Place, format!("2:{}", letters + 1)),
    ];
    let below = yard.told_below();
    assert!(wanted.iter().all(|cell| below.contains(cell)), "{below:?}");
    yard.presses("cmd-up");
    assert!(yard.told_below().contains(&(What::Place, "1:1".to_owned())));
    yard.presses("cmd-e");
    let nothing = yard.cx.update(|_, cx| facts::facts(cx));
    assert_eq!(nothing, Facts::default(), "the chat stands in the middle");
    let of_the_code = |(what, _): &(What, String)| [What::Server, What::Place].contains(what);
    assert!(!yard.told_below().iter().any(of_the_code));
}
