use std::path::Path;

use ade_board::Kept;
use ade_core::ProjectId;
use gpui_kit::component::button::Button;
use gpui_kit::component::{ActiveTheme, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App, Div, Entity, SharedString, Stateful, TestSupportExt, div};

use super::form::Home;
use super::form_view::{about, no_scenarios};
use super::past::{self, EARLIER};
use crate::cockpit::Cockpit;
use crate::ids;
use crate::page::{self, Leaf};
use crate::tokens::{Type, board, leaf as paper, press, size};
use crate::words::Words as _;

const RUN: &str = "Run";
const INTRO: &str =
    "Steps that an agent walked through once. Usta repeats them on several devices without it.";

fn row(cockpit: &Entity<Cockpit>, project: ProjectId, kept: &Kept, cx: &App) -> Stateful<Div> {
    let theme = cx.theme();
    let words = |name: &str, note: AnyElement| {
        v_flex()
            .flex_1()
            .min_w_0()
            .child(div().type_body().child(SharedString::from(name.to_owned())))
            .child(note)
    };
    let line = page::entry(ids::scenario(&kept.file));
    match &kept.scenario {
        Err(why) => line.child(words(
            &kept.file,
            div()
                .type_meta()
                .text_color(theme.danger)
                .child(SharedString::from(why.clone()))
                .into_any_element(),
        )),
        Ok(scenario) => {
            let (cockpit, file) = (cockpit.clone(), kept.file.clone());
            let run = Button::new(ids::scenario_run(&kept.file))
                .label(RUN)
                .accessibility_label(format!("{RUN} {}", scenario.name))
                .word(theme.foreground, cx)
                .mr(-press::PAD)
                .on_click(move |_, _, cx| {
                    cockpit.update(cx, |cockpit, cx| {
                        cockpit.open_start(Some(project), Some(file.clone()), cx);
                    });
                });
            line.child(words(
                &scenario.name,
                page::hint(about(scenario), cx).into_any_element(),
            ))
            .child(div().flex_none().child(run))
        }
    }
}

pub(crate) fn saved(
    cockpit: &Entity<Cockpit>,
    (project, name, root): (ProjectId, &str, &Path),
    leaf: Leaf,
    cx: &App,
) -> AnyElement {
    let view = cockpit.read(cx);
    let desk = view.desk().read(cx);
    let frame = v_flex().id(ids::SCENARIOS).w_full();
    let kept = match desk.saved(root) {
        None => return frame.into_any_element(),
        Some(Err(why)) => {
            let danger = cx.theme().danger;
            return frame
                .child(page::remark(
                    leaf,
                    ids::SCENARIOS_PROBLEM,
                    why.clone(),
                    danger,
                ))
                .into_any_element();
        }
        Some(Ok(kept)) => kept,
    };
    if kept.is_empty() {
        let of_the_project = |session: &&std::sync::Arc<ade_core::TaskSession>| {
            session.project_id == Some(project) && session.is_active()
        };
        let session = view
            .selected_session()
            .filter(of_the_project)
            .or_else(|| view.state().sessions().iter().find(of_the_project))
            .map(|session| session.id);
        let home = Home {
            session,
            project,
            name: name.to_owned(),
            root: root.to_path_buf(),
        };
        return frame
            .child(
                div()
                    .w_full()
                    .h(paper::HEIGHT * 4.)
                    .child(no_scenarios(cockpit, &home, cx)),
            )
            .test_support()
            .into_any_element();
    }
    let rows: Vec<Stateful<Div>> = kept
        .iter()
        .map(|kept| row(cockpit, project, kept, cx))
        .collect();
    let today = past::today();
    let earlier: Vec<Stateful<Div>> = desk
        .earlier()
        .iter()
        .take(board::EARLIER)
        .map(|past| past::row(cockpit, past, today, cx).min_h(size::ROW_TWO))
        .collect();
    frame
        .child(
            leaf.row(None, page::hint(INTRO, cx).type_body())
                .pt(paper::SECTION),
        )
        .child(page::section(leaf, "Scenarios", rows, cx))
        .when(!earlier.is_empty(), |frame| {
            frame.child(page::section(leaf, EARLIER, earlier, cx))
        })
        .test_support()
        .into_any_element()
}
