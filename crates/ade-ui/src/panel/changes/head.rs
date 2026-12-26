use ade_core::SessionId;
use ade_words as say;
use gpui_kit::base::TestTextExt as _;
use gpui_kit::component::checkbox::Checkbox;
use gpui_kit::component::tooltip::Tooltip;
use gpui_kit::component::{ActiveTheme, Sizable, StyledExt, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{
    AnyElement, App, Context, Div, ElementId, Pixels, SharedString, Stateful, TestSupportExt, div,
    relative,
};

use super::also::also;
use super::footer::quiet;
use super::walk::Stop;
use crate::code::text_color;
use crate::figures::stat;
use crate::fill;
use crate::format::split_path;
use crate::ids;
use crate::panel::Panel;
use crate::tokens::{Type, inner_ring, size, space, width};
use crate::widgets::ROW_GROUP;

pub(super) struct Listed<'a> {
    pub(super) session: SessionId,
    pub(super) path: &'a str,
    pub(super) place: usize,
    pub(super) first: bool,
    pub(super) pinned: bool,
    pub(super) staged: bool,
    pub(super) added: u32,
    pub(super) removed: u32,
    pub(super) content: u64,
}

impl Listed<'_> {
    pub(super) fn viewed(&self, panel: &Panel) -> bool {
        panel.is_viewed(self.session, self.path, self.content)
    }

    pub(super) fn id(&self, id: ElementId) -> ElementId {
        if self.pinned { ids::pinned(id) } else { id }
    }
}

pub(super) fn section(
    file: &Listed<'_>,
    menu: Option<AnyElement>,
    body: Option<Div>,
    panel: &Panel,
    cx: &Context<Panel>,
) -> AnyElement {
    let line = cx.theme().border;
    v_flex()
        .id(ids::changed_file(file.path))
        .group(ROW_GROUP)
        .w_full()
        .when(!file.first, |section| {
            section.border_t_1().border_color(line)
        })
        .child(head(file, menu, panel, cx))
        .children(body)
        .test_support()
        .into_any_element()
}

pub(super) fn pinned_head(
    file: &Listed<'_>,
    menu: Option<AnyElement>,
    shift: Pixels,
    panel: &Panel,
    cx: &Context<Panel>,
) -> AnyElement {
    let theme = cx.theme();
    div()
        .id(ids::CHANGES_PINNED)
        .group(ROW_GROUP)
        .absolute()
        .top(shift)
        .left_0()
        .w_full()
        .block_mouse_except_scroll()
        .bg(theme.background)
        .border_b_1()
        .border_color(theme.border)
        .child(head(file, menu, panel, cx))
        .test_support()
        .into_any_element()
}

pub(crate) fn sunk(cx: &App) -> Div {
    let theme = cx.theme();
    v_flex()
        .w_full()
        .py(space::S1)
        .border_t_1()
        .border_color(theme.border)
        .bg(fill::inset(cx))
        .font_family(theme.mono_font_family.clone())
        .type_code()
        .text_color(text_color(cx))
}

fn head(
    file: &Listed<'_>,
    menu: Option<AnyElement>,
    panel: &Panel,
    cx: &Context<Panel>,
) -> impl IntoElement {
    let edge = match menu.is_some() {
        true => space::S5 - space::GLYPH,
        false => space::S5,
    };
    let viewed = file.viewed(panel);
    let (session, content, path) = (file.session, file.content, file.path.to_owned());
    let stop = Stop::Head(file.place);
    let figures = file.id(ids::changed_file_figures(file.session, file.path));
    let ring = inner_ring(cx.theme().ring);
    let tick = Checkbox::new(file.id(ids::viewed(file.path)))
        .small()
        .flex_none()
        .accessibility_label(say::panel::viewed())
        .checked(viewed)
        .tab_stop(panel.walks_in(file.place))
        .on_click(cx.listener(move |this, checked: &bool, _, cx| {
            if *checked {
                this.review.shelf.fold_at_the_top(&path);
            }
            this.set_viewed(session, path.clone(), checked.then_some(content), cx);
        }));
    h_flex()
        .relative()
        .when(!file.pinned, |head| head.children(panel.sighted(stop)))
        .when(panel.is_lit(stop), |head| head.shadow(ring))
        .when_some(panel.light_of(session, file.path, cx), |head, light| {
            head.bg(light)
        })
        .h(size::ROW_XL)
        .pl(space::S5)
        .pr(edge)
        .gap(space::S3)
        .child(place(file, viewed, panel, cx))
        .children(also(
            panel.cockpit.read(cx),
            file.session,
            (file.id(ids::also_changes(file.path)), file.path),
            cx,
        ))
        .child(stat(&figures, file.added, file.removed, cx))
        .child(
            div()
                .id(ElementId::from((ids::viewed(file.path), "hint")))
                .flex_none()
                .tooltip(|window, cx| Tooltip::new(say::panel::viewed()).build(window, cx))
                .child(tick),
        )
        .children(menu)
}

fn place(file: &Listed<'_>, viewed: bool, panel: &Panel, cx: &App) -> impl IntoElement {
    let id = file.id(ids::changed_file_name(file.path));
    let cockpit = panel.cockpit.read(cx);
    let is_ours = cockpit.was_written_by_usta(file.session, file.path);
    let told = is_ours.then(say::panel::written_by_usta);
    let told = told.into_iter().chain(file.staged.then_some("staged"));
    file_place(id, file.path, viewed, cx)
        .children(told.map(|told| quiet(told, cx).flex_none()))
        .test_support()
}

pub(crate) fn file_place(id: ElementId, path: &str, quiet: bool, cx: &App) -> Stateful<Div> {
    let theme = cx.theme();
    let (folder, name) = split_path(path);
    let folder = folder.trim_end_matches('/');
    let path = SharedString::from(path.to_owned());
    let whole = width::LETTER * folder.chars().count() as f32;
    let least = whole.px().min(width::FOLDER.px());
    let told = h_flex()
        .h(size::META_LINE.px().max(size::TITLE_LINE.px()))
        .min_w_0()
        .flex_wrap()
        .content_start()
        .gap_x(space::S2)
        .overflow_hidden()
        .child(
            div()
                .flex_none()
                .max_w(relative(1.))
                .truncate()
                .text_ellipsis_middle()
                .type_body()
                .font_medium()
                .when(quiet, |name| name.text_color(theme.muted_foreground))
                .child(SharedString::from(name.to_owned()))
                .test_text(name.to_owned()),
        )
        .when(!folder.is_empty(), |row| {
            row.child(
                div()
                    .flex_1()
                    .min_w(least)
                    .truncate()
                    .text_ellipsis_start()
                    .type_meta()
                    .text_color(theme.muted_foreground)
                    .child(SharedString::from(folder.to_owned())),
            )
        });
    h_flex()
        .id(id)
        .tooltip(move |window, cx| Tooltip::new(path.clone()).build(window, cx))
        .flex_1()
        .min_w_0()
        .gap(space::S2)
        .overflow_hidden()
        .child(told)
}
