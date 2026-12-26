use std::path::{Path, PathBuf};
use std::rc::Rc;

use ade_git::FolderCommand;
use ade_words as say;
use gpui_kit::assets::IconName;
use gpui_kit::component::{ActiveTheme, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{App, Entity, SharedString, TestSupportExt, Window, div};

use super::{Fault, Mend};
use crate::cockpit::Cockpit;
use crate::dialogs::{Doubt, told_text, weigh};
use crate::ids;
use crate::tokens::{Type, size, space};

pub(crate) type Goes = Rc<dyn Fn(&mut Window, &mut App)>;

pub(super) fn about_commands(name: &'static str, root: &Path, brings: &[FolderCommand]) -> Fault {
    Fault::new(
        name,
        IconName::ShieldQuestionMark,
        say::fault::folder_brings_settings,
        say::fault::git_is_off_until,
    )
    .mended_by(Mend::Trust(root.to_path_buf(), brings.to_vec()))
}

pub(crate) struct Stranger {
    pub(crate) root: PathBuf,
    pub(crate) brings: Vec<FolderCommand>,
    pub(crate) without_git: Option<Goes>,
}

pub(crate) fn ask(
    cockpit: &Entity<Cockpit>,
    stranger: Stranger,
    window: &mut Window,
    cx: &mut App,
    then: Goes,
) {
    let cockpit = cockpit.clone();
    window.defer(cx, move |window, cx| {
        put(cockpit, stranger, window, cx, then);
    });
}

fn put(owner: Entity<Cockpit>, stranger: Stranger, window: &mut Window, cx: &mut App, then: Goes) {
    let Stranger {
        root,
        brings,
        without_git,
    } = stranger;
    let lines: Vec<String> = brings.iter().map(FolderCommand::to_string).collect();
    let told = SharedString::from(lines.join("\n\n"));
    let doubt = Doubt {
        title: say::fault::trust_this_folder_question().into(),
        answer: say::fault::trust_the_folder(),
        safe: without_git.is_some().then(say::fault::open_without_git),
    };
    weigh(
        doubt,
        move |cx| body(told.clone(), cx),
        window,
        cx,
        move |window, cx| {
            let (root, brings, then) = (root.clone(), brings.clone(), Rc::clone(&then));
            let trusted = owner.update(cx, |cockpit, cx| cockpit.trust_folder(root, brings, cx));
            window
                .spawn(cx, async move |cx| {
                    trusted.await;
                    cx.update(|window, cx| then(window, cx)).ok();
                })
                .detach();
        },
        move |window, cx| {
            if let Some(goes) = without_git.clone() {
                window.defer(cx, move |window, cx| goes(window, cx));
            }
        },
    );
}

fn body(told: SharedString, cx: &App) -> impl IntoElement + use<> {
    v_flex()
        .w_full()
        .gap(space::S3)
        .child(say::fault::it_brings_git_settings())
        .child(
            div()
                .id(ids::TRUST_COMMANDS)
                .w_full()
                .max_h(size::ASKED)
                .overflow_y_scroll()
                .child(told_text(told, cx))
                .test_support(),
        )
        .child(
            div()
                .type_meta()
                .text_color(cx.theme().muted_foreground)
                .child(say::fault::a_clone_brings_none()),
        )
}
