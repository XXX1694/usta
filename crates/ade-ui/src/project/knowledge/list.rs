use ade_core::ProjectId;
use ade_project::KitKind;
use ade_words as say;
use gpui_kit::assets::IconName;
use gpui_kit::component::button::{Button, ButtonVariants};
use gpui_kit::component::tooltip::Tooltip;
use gpui_kit::component::{ActiveTheme, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{
    AnyElement, Context, Div, FontWeight, Role, SharedString, Stateful, TestSupportExt, div,
};

use super::ProjectView;
use super::line::{Act, Fold, Line, Removal, Section};
use super::strip::strip;
use crate::cockpit::ProjectSetup;
use crate::fill;
use crate::focus::Keyboard as _;
use crate::ids;
use crate::page::{self, Leaf};
use crate::project::kit;
use crate::project::model::model_word;
use crate::tokens::{Type, press, radius, size, space, width};
use crate::widgets::{inline_icon, mono};

pub(super) fn list(
    view: &ProjectView,
    project: ProjectId,
    setup: &ProjectSetup,
    leaf: Leaf,
    cx: &Context<ProjectView>,
) -> AnyElement {
    let fields = &view.forms.knowledge;
    let danger = cx.theme().danger;
    let quiet = cx.theme().muted_foreground;
    let looked = fields.looked.as_deref();
    let unread = looked.into_iter().flat_map(|looked| {
        let plugins = looked
            .known
            .are_plugins_unread
            .then(|| say::knowledge::plugins_are_not_seen().to_owned());
        let settings = looked.known.unreadable.iter();
        let settings =
            settings.map(|file| say::knowledge::a_setting_is_not_read(looked.places.name_of(file)));
        plugins.into_iter().chain(settings)
    });
    let remarks = unread.map(|said| page::remark(leaf, ids::KNOWLEDGE_REMARK, said, quiet));
    let problem = fields.problem.clone();
    let problem = problem.map(|said| page::remark(leaf, ids::KNOWLEDGE_NOTE, said, danger));
    let opened: Vec<(&str, KitKind)> = fields.lines.iter().filter_map(opened_kit).collect();
    let noted = [KitKind::Skill, KitKind::Agent]
        .into_iter()
        .find(|kind| opened.iter().any(|(_, opened)| opened == kind));
    let sections = Section::ALL.into_iter().filter_map(|section| {
        let mut rows: Vec<Stateful<Div>> = Vec::new();
        let lines = fields.lines.iter().filter(|line| line.section == section);
        let mut lines = lines.peekable();
        while let Some(line) = lines.next() {
            let parts: Vec<&Line> =
                std::iter::from_fn(|| lines.next_if(|line| line.is_a_part())).collect();
            let head = row(line, model_of(line, setup), cx);
            let entry = v_flex()
                .id(ids::knowledge_entry(&line.id))
                .child(walked(view, line, head))
                .when(!parts.is_empty(), |entry| {
                    entry.child(within(view, &parts, cx))
                });
            rows.push(entry);
            if let Some((_, kind)) = opened.iter().find(|(id, _)| *id == line.id) {
                rows.push(kit_tools(project, *kind, setup, cx));
                if noted == Some(*kind) {
                    rows.extend(kit_note(view, cx));
                }
                if *kind == KitKind::Agent {
                    rows.extend(kit::suggested(project, setup, cx));
                }
            }
        }
        (!rows.is_empty()).then(|| page::section(leaf, section.title(), rows, cx))
    });
    v_flex()
        .id(ids::KNOWLEDGE_LIST)
        .w_full()
        .role(Role::List)
        .on_key_down(cx.listener(|this, event, window, cx| this.knowledge_key(event, window, cx)))
        .children(problem)
        .children(looked.map(|looked| strip(looked, leaf, cx)))
        .children(remarks)
        .children(sections)
        .test_support()
        .into_any_element()
}

fn opened_kit(line: &Line) -> Option<(&str, KitKind)> {
    let kind = match line.act {
        Act::Fold(Fold::Agents) => KitKind::Agent,
        Act::Fold(Fold::Skills) => KitKind::Skill,
        _ => return None,
    };
    (line.is_open == Some(true)).then_some((line.id.as_str(), kind))
}

fn kit_tools(
    project: ProjectId,
    kind: KitKind,
    setup: &ProjectSetup,
    cx: &Context<ProjectView>,
) -> Stateful<Div> {
    page::entry(ids::knowledge_tools(kind))
        .py(space::S1)
        .pl(space::S5)
        .child(kit::tools(project, kind, setup, cx))
}

fn kit_note(view: &ProjectView, cx: &Context<ProjectView>) -> Option<Stateful<Div>> {
    let said = SharedString::from(view.forms.kit.note.clone()?);
    let said = div().type_body().text_color(cx.theme().danger).child(said);
    Some(page::entry(ids::KIT_NOTE).pl(space::S5).child(said))
}

fn model_of(line: &Line, setup: &ProjectSetup) -> Option<String> {
    let Act::Kit(kind, name) = &line.act else {
        return None;
    };
    let mut known = setup.kit.iter();
    let item = known.find(|item| item.kind == *kind && item.name == *name)?;
    item.model
        .as_deref()
        .map(|model| model_word(model).to_owned())
}

fn walked(view: &ProjectView, line: &Line, row: Stateful<Div>) -> impl IntoElement + use<> {
    let (walk, key) = (&view.forms.knowledge.walk, line.key());
    let row = row.when(walk.is_here(key), |row| {
        row.relative().child(walk.sight_in(&view.scroll))
    });
    walk.stop(key, row.test_support())
}

fn within(view: &ProjectView, parts: &[&Line], cx: &Context<ProjectView>) -> Div {
    let theme = cx.theme();
    let said = parts.iter().filter(|line| line.is_long).map(|line| {
        let ink = match line.is_said {
            true => theme.foreground,
            false => theme.muted_foreground,
        };
        div()
            .id(ids::knowledge_row(&line.id))
            .type_body()
            .text_color(ink)
            .role(Role::ListItem)
            .aria_label(SharedString::from(line.name.clone()))
            .child(SharedString::from(line.name.clone()))
            .test_support()
    });
    let words = parts.iter().filter(|line| line.is_a_word);
    let words: Vec<_> = words
        .map(|line| walked(view, line, word(line, cx)))
        .collect();
    let acts = (!words.is_empty()).then(|| h_flex().flex_wrap().ml(-press::PAD).children(words));
    h_flex()
        .items_start()
        .pb(space::S3)
        .pl(space::S5)
        .gap(space::S3)
        .child(div().flex_none().w(size::ICON))
        .child(
            v_flex()
                .flex_1()
                .min_w_0()
                .gap(space::S2)
                .children(said)
                .children(acts),
        )
}

fn word(line: &Line, cx: &Context<ProjectView>) -> Stateful<Div> {
    let key = line.key();
    h_flex()
        .id(ids::knowledge_row(&line.id))
        .flex_none()
        .h(size::ROW_SM)
        .px(press::PAD)
        .rounded(radius::MD)
        .type_body()
        .font_weight(FontWeight::MEDIUM)
        .cursor_pointer()
        .role(Role::Button)
        .aria_label(SharedString::from(line.name.clone()))
        .hover(|style| style.bg(fill::hover(cx)))
        .keyboard_ring(cx)
        .on_click(cx.listener(move |this, _, window, cx| this.act_on(key, window, cx)))
        .child(SharedString::from(line.name.clone()))
}

fn row(line: &Line, model: Option<String>, cx: &Context<ProjectView>) -> Stateful<Div> {
    let key = line.key();
    let theme = cx.theme();
    let quiet = theme.muted_foreground;
    let is_live = line.act != Act::Nothing;
    let is_aside = matches!(line.act, Act::Quiet(_) | Act::Nothing | Act::AskClaude);
    let ink = match line.is_missing || is_aside {
        true => quiet,
        false => theme.foreground,
    };
    let sign = line.is_open.map(|is_open| match is_open {
        true => IconName::ChevronDown,
        false => IconName::ChevronRight,
    });
    let name = div()
        .min_w_0()
        .truncate()
        .type_body()
        .text_color(ink)
        .child(coded(&line.name, cx));
    let is_a_fold = matches!(line.act, Act::Fold(_));
    let count = line.label.clone().filter(|_| is_a_fold);
    let count = count.map(|count| page::hint(count, cx).tabular().flex_none());
    let label = line.label.clone().filter(|_| !is_a_fold).map(|label| {
        page::hint(label, cx)
            .flex_none()
            .max_w(width::KNOWN)
            .truncate()
    });
    let is_a_fault = line.is_missing && !matches!(line.act, Act::Decision(_));
    let cross = is_a_fault.then(|| {
        inline_icon(IconName::Close)
            .flex_none()
            .text_color(fill::idle(cx))
    });
    let small = |said: &Option<String>| {
        let said = said.clone().filter(|said| !said.is_empty());
        said.map(|said| page::hint(said, cx).truncate())
    };
    let is_beside = line.act == Act::AskClaude;
    let beside = line.right.clone().filter(|_| is_beside);
    let beside = beside.map(|said| page::hint(said, cx).flex_none());
    let right = line.right.clone().filter(|_| !is_beside).map(|right| {
        page::hint(right, cx)
            .tabular()
            .flex_none()
            .min_w(width::FIGURE)
            .max_w(width::KNOWN)
            .text_right()
            .truncate()
    });
    let hint = line.hint.clone().map(SharedString::from);
    let words = v_flex()
        .flex_1()
        .min_w_0()
        .children(
            line.over
                .clone()
                .map(|over| mono(over, cx).text_color(quiet).truncate()),
        )
        .child(
            h_flex()
                .min_w_0()
                .gap(space::S2)
                .children(cross)
                .child(name)
                .children(count)
                .children(beside)
                .children(model.map(|model| page::hint(model, cx).flex_none())),
        )
        .children(small(&line.beneath))
        .children(small(&line.note));
    let spoken = [
        Some(&line.name),
        line.over.as_ref(),
        line.label.as_ref(),
        line.beneath.as_ref(),
        line.note.as_ref(),
        line.right.as_ref(),
    ]
    .into_iter()
    .flatten()
    .cloned()
    .collect::<Vec<_>>()
    .join(", ");
    h_flex()
        .id(match &line.act {
            Act::Kit(kind, name) => ids::kit_row(kind.label(), name),
            _ => ids::knowledge_row(&line.id),
        })
        .min_h(size::ROW_XL)
        .mx(-space::S3)
        .px(space::S3)
        .py(space::S2)
        .gap(space::S3)
        .rounded(radius::MD)
        .role(Role::ListItem)
        .aria_label(SharedString::from(spoken))
        .when(line.is_inside, |row| row.pl(space::S3 + space::S5))
        .child(
            div()
                .flex_none()
                .w(size::ICON)
                .children(sign.map(|sign| inline_icon(sign).text_color(fill::idle(cx)))),
        )
        .child(words)
        .children(label)
        .children(right)
        .children(pencil(line, key, cx))
        .children(line.removal.is_some().then(|| bin(line, key, cx)))
        .when_some(hint, |row, hint| {
            row.tooltip(move |window, cx| Tooltip::new(hint.clone()).build(window, cx))
        })
        .when(is_live, |row| {
            row.cursor_pointer()
                .hover(|style| style.bg(fill::hover(cx)))
                .on_click(cx.listener(move |this, _, window, cx| this.act_on(key, window, cx)))
        })
        .keyboard_ring(cx)
}

fn coded(said: &str, cx: &Context<ProjectView>) -> Div {
    let pieces = said.split('`').enumerate();
    h_flex().min_w_0().children(
        pieces
            .filter(|(_, piece)| !piece.is_empty())
            .map(|(at, piece)| {
                let piece = SharedString::from(piece.replace(' ', "\u{a0}"));
                match at % 2 {
                    0 => div().min_w_0().truncate().child(piece),
                    _ => mono(piece, cx).min_w_0().truncate(),
                }
            }),
    )
}

fn pencil(line: &Line, key: u64, cx: &Context<ProjectView>) -> Option<Button> {
    let Act::Kit(kind, name) = &line.act else {
        return None;
    };
    let pencil = Button::new(ids::kit_edit(kind.label(), name))
        .ghost()
        .icon(IconName::Pencil)
        .text_color(cx.theme().muted_foreground)
        .tooltip(say::project::edit())
        .on_click(cx.listener(move |this, _, window, cx| {
            cx.stop_propagation();
            this.act_on(key, window, cx);
        }));
    Some(pencil)
}

fn bin(line: &Line, key: u64, cx: &Context<ProjectView>) -> Button {
    let id = match &line.removal {
        Some(Removal::Kit(kind, name)) => ids::kit_remove(kind.label(), name),
        _ => ids::knowledge_remove(&line.id),
    };
    Button::new(id)
        .ghost()
        .icon(IconName::Trash)
        .text_color(cx.theme().muted_foreground)
        .tooltip(say::knowledge::delete())
        .on_click(cx.listener(move |this, _, window, cx| {
            cx.stop_propagation();
            this.remove_at(key, window, cx);
        }))
}
