use gpui_kit::component::input::{Input, InputState, Textarea, TextareaState};
use gpui_kit::component::{ActiveTheme, Sizable as _, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{
    AnyElement, App, Div, ElementId, Entity, Focusable as _, Hsla, IntoElement, Pixels,
    SharedString, TestSupportExt, Window, div,
};

use crate::commits::cut_above;
use crate::fill;
use crate::surface::Card as _;
use crate::tokens::{Type, drop_to_baseline, face, sheet, size, space};
use crate::voice::{self, Page, Spoken as _, Spot, Stays, page_of_a_line};

pub use crate::tokens::folio as measure;

fn aside(text: impl Into<SharedString>, beside: Pixels, line: Pixels, ink: Hsla) -> Div {
    div()
        .w_full()
        .type_note()
        .top((line - size::META_LINE) / 2. + drop_to_baseline(face::NOTE, beside))
        .text_color(ink)
        .child(text.into())
}

pub fn above(text: impl Into<SharedString>, ink: Hsla) -> Div {
    div().type_note().text_color(ink).child(text.into())
}

#[derive(IntoElement)]
pub struct Blank {
    id: ElementId,
    state: Entity<InputState>,
    name: Option<SharedString>,
    code: bool,
    sought: bool,
    secret: bool,
    stays: Option<Stays>,
    page: Option<Page>,
}

pub fn blank(id: impl Into<ElementId>, state: &Entity<InputState>) -> Blank {
    Blank {
        id: id.into(),
        state: state.clone(),
        name: None,
        code: false,
        sought: false,
        secret: false,
        stays: None,
        page: None,
    }
}

impl Blank {
    pub fn named(mut self, name: impl Into<SharedString>) -> Self {
        self.name = Some(name.into());
        self
    }

    pub fn sought(mut self) -> Self {
        self.sought = true;
        self
    }

    pub fn secret(mut self) -> Self {
        self.secret = true;
        self
    }

    pub(crate) fn written_on(mut self, page: Page) -> Self {
        self.page = Some(page);
        self
    }

    pub(crate) fn staying(mut self, stays: Stays) -> Self {
        self.stays = Some(stays);
        self
    }

    pub fn code(mut self) -> Self {
        self.code = true;
        self
    }
}

impl RenderOnce for Blank {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.theme();
        let written = self.state.focus_handle(cx).is_focused(window);
        let line = if written {
            theme.foreground
        } else {
            theme.input
        };
        let state = self.state.read(cx);
        let hears = !self.code && !self.secret && state.is_editable();
        let page = self.page.unwrap_or_else(|| page_of_a_line(&self.state));
        let spot = hears.then(|| Spot::of(self.id.clone(), page));
        let spot = spot.map(|spot| match self.sought {
            true => spot.sought(),
            false => spot,
        });
        let spot = match (spot, self.stays) {
            (Some(spot), Some(stays)) => Some(spot.staying(stays)),
            (spot, _) => spot,
        };
        let input = Input::new(&self.state)
            .appearance(false)
            .px_0()
            .when_some(self.name, Input::aria_label);
        div()
            .id(self.id)
            .w_full()
            .border_b_1()
            .border_color(line)
            .map(|field| {
                if self.code {
                    field
                        .font_family(theme.mono_font_family.clone())
                        .child(input.type_code())
                } else {
                    field.child(input.type_body())
                }
            })
            .map(|field| match spot {
                Some(spot) => field.spoken(spot, cx),
                None => field,
            })
            .test_support()
    }
}

#[derive(IntoElement)]
pub struct Lines {
    id: ElementId,
    state: Entity<TextareaState>,
    name: SharedString,
}

pub fn lines(
    id: impl Into<ElementId>,
    state: &Entity<TextareaState>,
    name: impl Into<SharedString>,
) -> Lines {
    Lines {
        id: id.into(),
        state: state.clone(),
        name: name.into(),
    }
}

impl RenderOnce for Lines {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.theme();
        let written = self.state.focus_handle(cx).is_focused(window);
        let line = if written {
            theme.foreground
        } else {
            theme.input
        };
        let spot = Spot::text(self.id.clone(), &self.state);
        let text = div().flex_1().min_w_0().ml(-size::FIELD_INSET).child(
            Textarea::new(&self.state)
                .aria_label(self.name)
                .appearance(false)
                .xsmall()
                .px(size::FIELD_INSET - space::S1)
                .py(space::S2)
                .type_body(),
        );
        let row = h_flex().w_full().items_end().child(text);
        let is_cut = self.state.read(cx).scroll_y_f64() != 0.;
        div()
            .id(self.id)
            .relative()
            .w_full()
            .mt(-space::S1)
            .border_b_1()
            .border_color(line)
            .child(row.child(voice::mic(&spot, cx)))
            .children(is_cut.then(|| cut_above(cx)))
            .spoken(spot, cx)
            .test_support()
    }
}

pub fn slip(cx: &App) -> Div {
    v_flex()
        .relative()
        .ml(-sheet::SLIP)
        .pl(sheet::SLIP)
        .mr(-sheet::SLIP_END)
        .pr(sheet::SLIP_END)
        .pt(space::S4)
        .pb(space::S5)
        .gap(space::S3)
        .slip(cx)
        .child(
            div()
                .absolute()
                .top(space::S5)
                .bottom(space::S5)
                .left(sheet::SLIP - sheet::RULE_HANG)
                .w(sheet::RULE)
                .rounded_full()
                .bg(fill::waiting(cx)),
        )
}

pub fn parted(yes: impl IntoElement, no: Option<AnyElement>) -> Div {
    h_flex()
        .w_full()
        .flex_wrap()
        .gap_x(space::S1)
        .gap_y(space::S2)
        .child(yes)
        .children(no)
}

pub fn labelled(label: &'static str, control: impl IntoElement, cx: &App) -> Div {
    h_flex()
        .w_full()
        .items_start()
        .gap(measure::LABEL_GAP)
        .child(div().flex_none().w(measure::LABEL).child(aside(
            label,
            face::META.px(),
            size::ROW_SM.px(),
            cx.theme().muted_foreground,
        )))
        .child(div().flex_1().min_w_0().child(control))
}
