use std::fs;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

use ade_core::{AgentStatus, BusEvent, Project, TaskSession, TraceKind, TracePayload};
use ade_ui::cockpit::{CenterView, Does, PanelTab};
use ade_ui::editor::page::CodePage;
use ade_ui::files::Files;
use ade_ui::files::model::Kind;
use ade_ui::{Shell, ids, shortcuts};
use gpui_kit::component::WindowExt as _;
use gpui_kit::test::TestWindowExt as _;
use gpui_kit::{Entity, TestAppContext, VisualTestContext};
use tempfile::TempDir;

use crate::support::{feed, frame, open, open_session, session, trace, wait_until};

pub struct Yard<'a> {
    pub room: TempDir,
    pub shell: Entity<Shell>,
    pub files: Entity<Files>,
    pub page: Entity<CodePage>,
    pub session: TaskSession,
    pub cx: &'a mut VisualTestContext,
}

pub fn yard<'a>(cx: &'a mut TestAppContext, paths: &[&str]) -> Yard<'a> {
    let room = tempfile::tempdir().unwrap();
    let root = room.path().canonicalize().unwrap().join("shop");
    for path in paths {
        let path = root.join(path);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, "text\n").unwrap();
    }
    let (shell, cx) = open(cx, None);
    cx.executor().allow_parking();
    let project = Project::new("shop", root);
    let session = session(&project, "Basket", AgentStatus::Working);
    let events = vec![
        BusEvent::Project(Arc::new(project)),
        BusEvent::Session(Arc::new(session.clone())),
    ];
    feed(&shell, cx, events);
    open_session(&shell, cx, session.id);
    cx.update(|window, cx| {
        shortcuts::bind_keys(cx);
        shortcuts::bind(&shell, window, cx);
    });
    let (cockpit, trees) = shell.read_with(cx, |shell, _| {
        (shell.cockpit().clone(), shell.trees().clone())
    });
    let page = shell.read_with(cx, |shell, _| shell.code().clone());
    let home = room.path().join("data");
    cx.update(|window, cx| {
        page.update(cx, |page, cx| page.keeps_at(&home, window, cx));
        trees.show(PanelTab::Files, &cockpit, window, cx);
    });
    frame(cx);
    frame(cx);
    let files = trees.files().clone();
    let mut yard = Yard {
        room,
        shell,
        files,
        page,
        session,
        cx,
    };
    yard.takes_the_keyboard();
    yard
}

impl Yard<'_> {
    pub fn path(&self, name: &str) -> PathBuf {
        let root = self.room.path().canonicalize().unwrap();
        root.join("shop").join(name)
    }

    pub fn takes_the_keyboard(&mut self) {
        self.cx.update(|window, cx| {
            self.files
                .update(cx, |files, cx| files.take_keyboard(window, cx));
        });
        frame(self.cx);
    }

    pub fn rows(&self) -> Vec<String> {
        self.files.read_with(self.cx, |files, _| {
            let rows = files.rows().iter().map(|row| {
                let name = match row.kind {
                    Kind::Folder { is_open: true } => format!("v {}", row.name),
                    Kind::Folder { is_open: false } => format!("> {}", row.name),
                    Kind::File => row.name.to_string(),
                    other => format!("{other:?}"),
                };
                format!("{}{name}", " ".repeat(row.depth))
            });
            rows.collect()
        })
    }

    pub fn presses(&mut self, keys: &str) {
        for key in keys.split(' ') {
            self.cx.update(|window, cx| window.press(key, cx));
            frame(self.cx);
        }
        frame(self.cx);
    }

    pub fn types(&mut self, letters: &str) {
        self.cx.simulate_input(letters);
        frame(self.cx);
        frame(self.cx);
    }

    pub fn here(&self) -> Option<String> {
        self.files.read_with(self.cx, |files, _| {
            let name = files.here()?.file_name()?;
            Some(name.to_string_lossy().into_owned())
        })
    }

    pub fn tabs(&self) -> Vec<(String, bool)> {
        self.page.read_with(self.cx, |page, _| {
            let tabs = page.desk().tabs().iter().map(|tab| {
                let name = tab.path.file_name().unwrap().to_string_lossy();
                (name.into_owned(), tab.is_preview)
            });
            tabs.collect()
        })
    }

    pub fn named(&self) -> Option<(String, Option<String>)> {
        self.files.read_with(self.cx, |files, cx| {
            let (name, problem) = files.name_in_question(cx)?;
            Some((name, problem.map(|problem| problem.to_string())))
        })
    }

    pub fn told(&self) -> Option<String> {
        self.files
            .read_with(self.cx, |files, _| files.told().map(ToString::to_string))
    }
}

pub const SHOP: [&str; 6] = [
    "lib/basket/basket.dart",
    "lib/basket/total.dart",
    "lib/main.dart",
    "test/basket_test.dart",
    "README.md",
    "pubspec.yaml",
];

#[gpui_kit::test]
fn folders_open_by_the_arrows_and_a_file_by_a_click(cx: &mut TestAppContext) {
    let mut yard = yard(cx, &SHOP);
    assert_eq!(
        yard.rows(),
        ["> lib", "> test", "pubspec.yaml", "README.md"]
    );
    yard.presses("right");
    let open = [
        "v lib",
        " > basket",
        " main.dart",
        "> test",
        "pubspec.yaml",
        "README.md",
    ];
    assert_eq!(yard.rows(), open);
    yard.presses("down down");
    assert_eq!(yard.here().as_deref(), Some("main.dart"));
    yard.presses("left left");
    assert_eq!(yard.rows()[0], "> lib", "first to the folder, then shut");

    let readme = yard.path("README.md");
    yard.cx
        .update(|window, cx| window.click(ids::file_row(&readme), cx));
    frame(yard.cx);
    assert_eq!(yard.tabs(), [("README.md".to_owned(), true)], "only a look");
    let view = yard
        .shell
        .read_with(yard.cx, |shell, cx| shell.cockpit().read(cx).view());
    assert_eq!(view, CenterView::Code);
    yard.takes_the_keyboard();
    yard.presses("alt-enter");
    assert_eq!(yard.tabs(), [("README.md".to_owned(), false)]);
}

#[gpui_kit::test]
fn letters_filter_the_tree_and_escape_brings_it_back(cx: &mut TestAppContext) {
    let mut yard = yard(cx, &SHOP);
    yard.presses("right");
    let before = yard.rows();
    yard.types("tot");
    assert_eq!(yard.rows(), ["v lib/basket", " total.dart"]);
    assert_eq!(yard.here().as_deref(), Some("total.dart"));
    yard.types("x");
    assert!(yard.rows().is_empty());
    yard.presses("backspace backspace backspace");
    assert_eq!(yard.rows().len(), 7, "four files, three folders");
    yard.presses("escape");
    assert_eq!(yard.rows(), before);
}

#[gpui_kit::test]
fn a_new_file_is_named_in_its_place_and_opened(cx: &mut TestAppContext) {
    let mut yard = yard(cx, &SHOP);
    yard.cx.dispatch_action(shortcuts::NewCodeFile);
    frame(yard.cx);
    frame(yard.cx);
    assert_eq!(yard.rows()[..2], ["v lib", " Naming"]);
    yard.cx.simulate_input("main.dart");
    frame(yard.cx);
    let problem = "There is one here already".to_owned();
    assert_eq!(yard.named(), Some(("main.dart".to_owned(), Some(problem))));
    assert_eq!(yard.rows()[2], " Problem");
    yard.presses("enter");
    assert!(yard.named().is_some(), "nothing was made");
    yard.presses("cmd-a");
    yard.cx.simulate_input("tax/rate.dart");
    frame(yard.cx);
    yard.presses("enter");
    assert_eq!(yard.named(), None);
    assert!(yard.path("lib/tax/rate.dart").is_file());
    assert_eq!(yard.tabs(), [("rate.dart".to_owned(), false)]);
}

#[gpui_kit::test]
fn a_new_name_takes_the_open_tab_along_and_can_be_undone(cx: &mut TestAppContext) {
    let mut yard = yard(cx, &SHOP);
    yard.presses("end alt-enter");
    yard.cx.simulate_input("mine ");
    frame(yard.cx);
    yard.takes_the_keyboard();
    yard.presses("f2");
    assert_eq!(yard.named(), Some(("README.md".to_owned(), None)));
    yard.cx.simulate_input("NOTES");
    yard.presses("enter");
    assert!(yard.path("NOTES.md").is_file() && !yard.path("README.md").exists());
    assert_eq!(yard.tabs(), [("NOTES.md".to_owned(), false)]);
    let text = |yard: &Yard<'_>| {
        yard.page.read_with(yard.cx, |page, cx| {
            let field = page.front().unwrap().read(cx).field().unwrap();
            field.read(cx).text().to_string()
        })
    };
    assert_eq!(text(&yard), "mine text\n", "what was typed is there");
    yard.takes_the_keyboard();
    yard.presses("cmd-z");
    assert!(yard.path("README.md").is_file());
    assert_eq!(yard.tabs(), [("README.md".to_owned(), false)]);
    assert_eq!(text(&yard), "mine text\n");
}

#[gpui_kit::test]
fn a_file_goes_into_the_bin_and_comes_back(cx: &mut TestAppContext) {
    let mut yard = yard(cx, &SHOP);
    yard.presses("end cmd-backspace");
    assert!(!yard.path("README.md").exists());
    assert_eq!(yard.told().as_deref(), Some("In the Trash: README.md"));
    assert_eq!(yard.rows(), ["> lib", "> test", "pubspec.yaml"]);
    yard.presses("cmd-z");
    assert!(yard.path("README.md").is_file());
    assert_eq!(yard.told(), None);
    assert_eq!(yard.rows().len(), 4);
}

#[gpui_kit::test]
fn a_file_that_an_agent_edits_is_not_binned_without_a_word(cx: &mut TestAppContext) {
    let mut yard = yard(cx, &SHOP);
    let path = yard.path("README.md");
    let edit = trace(&yard.session, TraceKind::FileEdit, "Edit README.md").with_payload(
        TracePayload::FileEdit {
            path: path.to_string_lossy().into_owned(),
            added: 1,
            removed: 0,
            diff: String::new(),
        },
    );
    feed(&yard.shell, yard.cx, vec![BusEvent::Trace(Arc::new(edit))]);
    let hands = |yard: &mut Yard<'_>| {
        yard.shell.read_with(yard.cx, |shell, cx| {
            let now = cx.background_executor().now();
            let hands = shell.cockpit().read(cx).hands_now(now);
            let here = hands.into_iter().find(|(at, _)| *at == path);
            here.map(|(_, hands)| (hands[0].name.clone(), hands[0].does))
        })
    };
    assert_eq!(hands(&mut yard), Some(("Claude".to_owned(), Does::Edits)));
    yard.presses("end cmd-backspace");
    let asks = |yard: &mut Yard<'_>| yard.cx.update(|window, cx| window.has_active_dialog(cx));
    assert!(asks(&mut yard) && yard.path("README.md").exists());
    yard.presses("escape");
    yard.cx.executor().advance_clock(Duration::from_secs(4));
    frame(yard.cx);
    assert_eq!(hands(&mut yard), None, "its sign goes after three seconds");
}

#[gpui_kit::test]
fn what_others_make_appears_by_itself(cx: &mut TestAppContext) {
    let yard = yard(cx, &SHOP);
    fs::write(yard.path("CHANGELOG.md"), "").unwrap();
    let files = yard.files.clone();
    wait_until(yard.cx, "the new file to be seen", |cx| {
        files.read_with(cx, |files, _| {
            files.rows().iter().any(|row| *row.name == *"CHANGELOG.md")
        })
    });
}

#[gpui_kit::test]
fn a_file_opened_from_elsewhere_fills_every_folder_over_it(cx: &mut TestAppContext) {
    let yard = yard(cx, &SHOP);
    let total = yard.path("lib/basket/total.dart");
    let cockpit = yard
        .shell
        .read_with(yard.cx, |shell, _| shell.cockpit().clone());
    yard.cx.update(|_, cx| {
        cockpit.update(cx, |cockpit, cx| cockpit.open_in_code(total, true, cx));
    });
    for _ in 0..4 {
        frame(yard.cx);
    }
    let whole = [
        "v lib",
        " v basket",
        "  basket.dart",
        "  total.dart",
        " main.dart",
        "> test",
        "pubspec.yaml",
        "README.md",
    ];
    assert_eq!(
        yard.rows(),
        whole,
        "nobody has to fold it and open it again"
    );
    assert_eq!(yard.here().as_deref(), Some("total.dart"));
}

#[gpui_kit::test]
fn the_commands_bring_the_files_beside_from_any_tab(cx: &mut TestAppContext) {
    let mut yard = yard(cx, &SHOP);
    let cockpit = yard
        .shell
        .read_with(yard.cx, |shell, _| shell.cockpit().clone());
    let beside = |yard: &mut Yard<'_>| {
        cockpit.read_with(yard.cx, |view, _| (view.fit().panel, view.panel_tab()))
    };
    cockpit.update(yard.cx, |cockpit, cx| {
        cockpit.show_panel(PanelTab::Changes, cx);
        cockpit.toggle_panel(cx);
    });
    frame(yard.cx);
    assert!(!beside(&mut yard).0, "the right island is put away");

    yard.cx.dispatch_action(shortcuts::ShowFiles);
    frame(yard.cx);
    frame(yard.cx);
    assert_eq!(beside(&mut yard), (true, PanelTab::Files));
    yard.types("zzz");
    assert!(yard.rows().is_empty(), "and the tree has the keyboard");
    yard.presses("escape");

    cockpit.update(yard.cx, |cockpit, cx| {
        cockpit.show_panel(PanelTab::Commits, cx)
    });
    frame(yard.cx);
    yard.cx.dispatch_action(shortcuts::NewCodeFile);
    frame(yard.cx);
    frame(yard.cx);
    assert_eq!(beside(&mut yard), (true, PanelTab::Files));
    assert!(yard.named().is_some(), "a new file is being named there");
}
