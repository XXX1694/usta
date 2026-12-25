use ade_core::ProjectId;
use ade_words as say;
use gpui_kit::assets::IconName;
use gpui_kit::component::button::{Button, ButtonVariants};
use gpui_kit::component::tooltip::Tooltip;
use gpui_kit::component::{ActiveTheme, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, Context, Div, Role, SharedString, Stateful, TestSupportExt, div};

use super::line::{Act, Fold, Line, Removal, Section};
use super::strip::strip;
use super::{Fields, ProjectView};
use crate::cockpit::ProjectSetup;
use crate::fill;
use crate::focus::Keyboard as _;
use crate::ids;
use crate::page::{self, Leaf};
use crate::project::kit;
use crate::project::model::model_word;
use crate::tokens::{Type, radius, sheet, size, space, width};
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
    let with_tools = fields.lines.iter().find(|line| shows_the_kit(line));
    let with_tools = with_tools.map(|line| line.id.as_str());
    let sections = Section::ALL.into_iter().filter_map(|section| {
        let mut rows: Vec<Stateful<Div>> = Vec::new();
        let lines = fields.lines.iter().filter(|line| line.section == section);
        let lines: Vec<&Line> = lines.collect();
        for (at, line) in lines.iter().copied().enumerate() {
            if line.is_a_word {
                if !at
                    .checked_sub(1)
                    .is_some_and(|before| lines[before].is_a_word)
                {
                    let words = lines[at..].iter().copied();
                    rows.push(acts(
                        fields,
                        words.take_while(|line| line.is_a_word),
                        view,
                        cx,
                    ));
                }
                continue;
            }
            let shown = row(fields, line, model_of(line, setup), cx);
            let is_here = fields.walk.is_here(line.key());
            rows.push(shown.when(is_here, |row| {
                row.relative().child(fields.walk.sight_in(&view.scroll))
            }));
            if with_tools == Some(line.id.as_str()) {
                rows.push(kit_tools(project, setup, cx));
                rows.extend(kit::suggested(project, setup, cx));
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

fn acts<'a>(
    fields: &Fields,
    words: impl Iterator<Item = &'a Line>,
    view: &ProjectView,
    cx: &Context<ProjectView>,
) -> Stateful<Div> {
    let words: Vec<_> = words
        .map(|line| {
            let is_here = fields.walk.is_here(line.key());
            let word = word(fields, line, cx).when(is_here, |word| {
                word.relative().child(fields.walk.sight_in(&view.scroll))
            });
            word.test_support()
        })
        .collect();
    page::entry(ids::KNOWLEDGE_ACTS)
        .pl(space::S5 + size::ICON + space::S3 - space::S2)
        .pb(space::S2)
        .gap(space::S1)
        .flex_wrap()
        .children(words)
}

fn word(fields: &Fields, line: &Line, cx: &Context<ProjectView>) -> Stateful<Div> {
    let key = line.key();
    let is_live = line.act != Act::Nothing;
    let ink = match is_live {
        true => cx.theme().foreground,
        false => cx.theme().muted_foreground,
    };
    let word = h_flex()
        .id(ids::knowledge_row(&line.id))
        .h(size::ROW_SM)
        .px(space::S2)
        .rounded(radius::MD)
        .type_body()
        .text_color(ink)
        .role(Role::Button)
        .aria_label(SharedString::from(line.name.clone()))
        .child(coded(&line.name, cx))
        .when(is_live, |word| {
            word.cursor_pointer()
                .hover(|style| style.bg(fill::hover(cx)))
                .on_click(cx.listener(move |this, _, window, cx| this.act_on(key, window, cx)))
        })
        .keyboard_ring(cx);
    fields.walk.stop(key, word)
}

fn shows_the_kit(line: &Line) -> bool {
    matches!(line.act, Act::Fold(Fold::Agents | Fold::Skills)) && line.is_open == Some(true)
}

fn kit_tools(project: ProjectId, setup: &ProjectSetup, cx: &Context<ProjectView>) -> Stateful<Div> {
    page::entry(ids::KNOWLEDGE_TOOLS)
        .py(space::S1)
        .pl(space::S5)
        .child(kit::tools(project, setup, cx))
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

fn row(
    fields: &Fields,
    line: &Line,
    model: Option<String>,
    cx: &Context<ProjectView>,
) -> Stateful<Div> {
    let key = line.key();
    let theme = cx.theme();
    let quiet = theme.muted_foreground;
    let is_live = line.act != Act::Nothing;
    let is_aside = matches!(line.act, Act::Quiet(_) | Act::Nothing | Act::AskClaude);
    let ink = match line.is_missing || (is_aside && !line.is_said) {
        true => quiet,
        false => theme.foreground,
    };
    let sign = line.is_open.map(|is_open| match is_open {
        true => IconName::ChevronDown,
        false => IconName::ChevronRight,
    });
    let name = div()
        .min_w_0()
        .when(line.is_long, |name| name.max_w(sheet::MEASURE))
        .when(!line.is_long, Styled::truncate)
        .type_body()
        .text_color(ink)
        .map(|name| match line.is_long {
            true => name.child(SharedString::from(line.name.clone())),
            false => name.child(coded(&line.name, cx)),
        });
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
    let right = line.right.clone().map(|right| {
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
    let entry = h_flex()
        .id(match &line.act {
            Act::Kit(kind, name) => ids::kit_row(kind.label(), name),
            _ => ids::knowledge_row(&line.id),
        })
        .min_h(size::ROW_XL)
        .py(space::S2)
        .pr(space::S2)
        .gap(space::S3)
        .role(Role::ListItem)
        .aria_label(SharedString::from(spoken))
        .when(line.is_inside, |row| row.pl(space::S5))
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
        .keyboard_ring(cx);
    fields.walk.stop(key, entry)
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
