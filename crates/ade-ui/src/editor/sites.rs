use std::path::Path;
use std::rc::Rc;

use ade_files::Choice;
use ade_words::{self as say, figures};
use gpui_kit::component::button::Button;
use gpui_kit::component::input::{EditorState, RopeExt as _, Spacer};
use gpui_kit::component::{ActiveTheme, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{
    AnyElement, App, Div, Entity, Pixels, SharedString, TestSupportExt, WeakEntity, Window, div,
    font, px,
};

use super::beside::{Block, Face};
use super::document::{Document, Kind};
use super::glow::rows_of;
use super::settle::{Pick, Site};
use crate::code::source_text;
use crate::motion::now;
use crate::shortcuts::{TakeBoth, TakeMine, TakeOther};
use crate::syntax::Lang;
use crate::tokens::{Type, size, space};
use crate::words::Words as _;
use crate::{fill, ids};

const MOST_LINES: usize = 24;
const FOLDED: usize = 12;
const CAPTION: usize = 1;
const BUTTONS: usize = 2;
const LEAST_COLUMNS: usize = 20;
const USUAL_COLUMNS: usize = 80;
const TAB: &str = "    ";
pub(super) const BAR_FROM_TEXT: Pixels = space::S4;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(super) struct Shape {
    pub(super) lines: Vec<String>,
    more: usize,
}

fn broken(line: &str, columns: usize) -> Vec<String> {
    let line = line.replace('\t', TAB);
    let letters: Vec<char> = line.chars().collect();
    match letters.is_empty() {
        true => vec![String::new()],
        false => letters
            .chunks(columns)
            .map(|row| row.iter().collect())
            .collect(),
    }
}

impl Shape {
    pub(super) fn of(text: &str, columns: usize, is_unfolded: bool) -> Self {
        let mut lines: Vec<String> = text
            .lines()
            .flat_map(|line| broken(line, columns))
            .collect();
        let most = match is_unfolded || lines.len() <= MOST_LINES {
            true => lines.len(),
            false => FOLDED,
        };
        let more = lines.len() - most;
        lines.truncate(most);
        Self { lines, more }
    }

    fn rows_of_text(&self) -> usize {
        self.lines.len().max(1) + usize::from(self.more > 0)
    }

    fn rows(&self) -> usize {
        CAPTION + self.rows_of_text() + BUTTONS
    }
}

pub(super) fn columns(field: &EditorState, window: &Window, cx: &App) -> usize {
    let theme = cx.theme();
    let (text, size) = (window.text_system(), theme.mono_font_size);
    let face = text.resolve_font(&font(theme.mono_font_family.clone()));
    let letter = text.advance(face, size, 'm').map_or(px(0.), |it| it.width);
    let origin = field.text_origin_offset().unwrap_or_default();
    let room = field.input_bounds().size.width - origin - space::S4;
    match letter > px(0.) && room > px(0.) {
        true => ((room / letter) as usize).max(LEAST_COLUMNS),
        false => USUAL_COLUMNS,
    }
}

struct Told {
    kind: Kind,
    who: Option<String>,
    age: Option<String>,
}

impl Told {
    fn caption(&self) -> SharedString {
        match (self.kind, self.who.as_deref()) {
            (Kind::WrittenOver, _) => say::code::your_save().into(),
            (Kind::Clash, Some(who)) => say::code::version_of(who).into(),
            (Kind::Clash, None) => say::code::version_on_disk().into(),
        }
    }

    fn beside(&self) -> Option<SharedString> {
        let who = self.who.clone().filter(|_| self.kind == Kind::Clash);
        let said: Vec<String> = [who, self.age.clone()].into_iter().flatten().collect();
        (!said.is_empty()).then(|| said.join(" · ").into())
    }

    fn nothing(&self) -> SharedString {
        match (self.kind, self.who.as_deref()) {
            (Kind::WrittenOver, _) => say::code::nothing_was_here().into(),
            (Kind::Clash, Some(who)) => say::code::he_removed(who).into(),
            (Kind::Clash, None) => say::code::removed_on_disk().into(),
        }
    }
}

struct Place {
    at: usize,
    key: String,
    document: WeakEntity<Document>,
    is_touched: bool,
}

type Answer = fn(&mut Document, usize, &mut Window, &mut gpui_kit::Context<Document>);

fn takes(
    choice: Choice,
) -> impl Fn(&mut Document, usize, &mut Window, &mut gpui_kit::Context<Document>) {
    move |document, at, window, cx| {
        if let Some(place) = document.site_place(at) {
            document.picks(Pick::One(place, choice), window, cx);
        }
    }
}

impl Place {
    fn button(
        &self,
        name: &'static str,
        label: impl Into<SharedString>,
        cx: &App,
        answers: impl Fn(&mut Document, usize, &mut Window, &mut gpui_kit::Context<Document>) + 'static,
    ) -> Button {
        let (document, at) = (self.document.clone(), self.at);
        Button::new(ids::code_site(&self.key, name))
            .label(label)
            .offered(cx.theme().foreground, cx)
            .on_click(move |_, window, cx| {
                document
                    .update(cx, |document, cx| answers(document, at, window, cx))
                    .ok();
            })
    }

    fn buttons(&self, told: &Told, cx: &App) -> Vec<AnyElement> {
        let puts_back: Answer = |document, at, window, cx| {
            document.puts_back(Some(at), window, cx);
        };
        let leaves: Answer = |document, at, _, cx| document.leaves(Some(at), cx);
        if told.kind == Kind::WrittenOver {
            let back = self.button("back", say::code::put_back(), cx, puts_back);
            let leave = self.button("leave", say::code::leave_it(), cx, leaves);
            return vec![back.into_any_element(), leave.into_any_element()];
        }
        let mine = match self.is_touched {
            true => say::code::keep_this(),
            false => say::code::mine(),
        };
        let other: SharedString = match told.who.as_deref() {
            Some(who) => say::code::from(who).into(),
            None => say::code::from_disk().into(),
        };
        let hint = div()
            .type_note()
            .text_color(fill::idle(cx))
            .truncate()
            .child(say::code::or_edit_yours());
        vec![
            self.button("mine", mine, cx, takes(Choice::Ours))
                .tooltip_with_action(mine, &TakeMine, None)
                .into_any_element(),
            self.button("other", other.clone(), cx, takes(Choice::Theirs))
                .tooltip_with_action(other, &TakeOther, None)
                .into_any_element(),
            self.button("both", say::code::both(), cx, takes(Choice::Both))
                .tooltip_with_action(say::code::both(), &TakeBoth, None)
                .into_any_element(),
            hint.into_any_element(),
        ]
    }

    fn unfolds(&self, more: usize, cx: &App) -> impl IntoElement + use<> {
        let (document, at) = (self.document.clone(), self.at);
        Button::new(ids::code_site(&self.key, "more"))
            .label(say::code::more_lines(more))
            .control(cx)
            .on_click(move |_, _, cx| {
                document
                    .update(cx, |document, cx| document.unfolds(at, cx))
                    .ok();
            })
    }
}

pub(super) fn row(origin: Pixels, height: Pixels) -> Div {
    h_flex()
        .flex_none()
        .w_full()
        .h(height)
        .pl(origin)
        .pr(space::S4)
        .overflow_hidden()
}

fn face(place: Place, told: Told, shape: Shape, lang: Option<Lang>) -> Face {
    Rc::new(
        move |origin: Pixels, height: Pixels, _: &mut Window, cx: &mut App| {
            let quiet = fill::idle(cx);
            let bar = match told.kind {
                Kind::Clash => cx.theme().primary,
                Kind::WrittenOver => quiet,
            };
            let caption = row(origin, height)
                .gap(space::S2)
                .type_note()
                .text_color(quiet)
                .child(div().flex_1().min_w_0().truncate().child(told.caption()))
                .children(told.beside());
            let nothing = shape.lines.is_empty().then(|| {
                row(origin, height)
                    .type_note()
                    .text_color(quiet)
                    .child(told.nothing())
            });
            let lines = shape
                .lines
                .iter()
                .map(|line| row(origin, height).child(source_text(line, lang, cx)));
            let more =
                (shape.more > 0).then(|| row(origin, height).child(place.unfolds(shape.more, cx)));
            let buttons = row(origin, height * BUTTONS as f32)
                .gap(space::S2)
                .children(place.buttons(&told, cx));
            let shown = height * (CAPTION + shape.rows_of_text()) as f32;
            v_flex()
                .id(ids::code_site(&place.key, "place"))
                .relative()
                .size_full()
                .block_mouse_except_scroll()
                .bg(fill::card(cx))
                .aria_label(told.caption())
                .child(caption)
                .children(nothing)
                .child(
                    v_flex()
                        .font_family(cx.theme().mono_font_family.clone())
                        .type_code()
                        .text_color(cx.theme().foreground)
                        .children(lines),
                )
                .children(more)
                .child(buttons)
                .child(
                    div()
                        .absolute()
                        .top_0()
                        .left(origin - BAR_FROM_TEXT)
                        .w(size::STRIPE)
                        .h(shown)
                        .bg(bar),
                )
                .test_support()
                .into_any_element()
        },
    )
}

fn stands_at(field: &EditorState, site: &Site) -> (usize, bool) {
    let rows = rows_of(field, &site.place);
    match site.place.is_empty() {
        true => match field.text().offset_to_point(site.place.start).row {
            0 => (0, true),
            row => (row - 1, false),
        },
        false => (rows.end.saturating_sub(1), false),
    }
}

pub(super) fn blocks(
    document: &Entity<Document>,
    who: Option<&str>,
    window: &Window,
    cx: &App,
) -> Vec<Block> {
    let read = document.read(cx);
    let (Some((kind, sites)), Some(field)) = (read.sites(), read.field()) else {
        return Vec::new();
    };
    if !read.is_quiet() {
        return Vec::new();
    }
    let field = field.read(cx);
    let columns = columns(field, window, cx);
    let path: &Path = read.path();
    let lang = Lang::of_path(&path.to_string_lossy());
    let age = read.changed_there_at().map(|at| {
        let stood = now(cx).saturating_duration_since(at);
        figures::age(stood.as_secs())
    });
    let block = |(at, site): (usize, &Site)| {
        let shape = Shape::of(&site.other, columns, site.is_unfolded);
        let (line, is_above) = stands_at(field, site);
        let told = Told {
            kind,
            who: who.map(str::to_owned),
            age: age.clone(),
        };
        let place = Place {
            at,
            key: format!("{}#{at}", path.display()),
            document: document.downgrade(),
            is_touched: site.is_touched,
        };
        Block {
            line,
            is_above,
            rows: shape.rows(),
            face: face(place, told, shape, lang),
        }
    };
    sites.iter().enumerate().map(block).collect()
}

pub(super) fn rooms(blocks: &[Block], cx: &App) -> Vec<Spacer> {
    let room = |block: &Block| {
        let room = match block.is_above {
            true => Spacer::above(block.line, block.rows),
            false => Spacer::below(block.line, block.rows),
        };
        room.with_background(fill::card(cx))
    };
    blocks.iter().map(room).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_long_version_is_folded_until_it_is_asked_for() {
        let text = "line\n".repeat(60);
        let folded = Shape::of(&text, 80, false);
        assert_eq!((folded.lines.len(), folded.more), (12, 48));
        assert_eq!(folded.rows(), 1 + 12 + 1 + 2);
        let whole = Shape::of(&text, 80, true);
        assert_eq!((whole.lines.len(), whole.more), (60, 0));
        assert_eq!(Shape::of("", 80, false).rows(), 1 + 1 + 2);
    }

    #[test]
    fn a_line_that_does_not_fit_goes_on_below() {
        let shape = Shape::of("\tпривет\n\nab", 6, false);
        assert_eq!(shape.lines, ["    пр", "ивет", "", "ab"]);
    }
}
