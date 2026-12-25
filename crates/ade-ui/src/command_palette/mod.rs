mod face;
mod rank;
mod rows;
mod talks;
#[cfg(test)]
mod tests;

use std::rc::Rc;

use ade_words as say;
use gpui_kit::base::IndexPath;
use gpui_kit::component::command::{Command, CommandGroup, CommandItem, CommandState};
use gpui_kit::component::{ActiveTheme, Sizable, WindowExt as _};
use gpui_kit::prelude::*;
use gpui_kit::{App, Context, Entity, SharedString, Task, TestSupportExt, Window, div};

use crate::cockpit::{Cockpit, PanelTab};
use crate::session::back;
use crate::text_size::within;
use crate::theme::layout;
use crate::tokens::{Type, radius, space};
use crate::{ids, shortcuts};

pub use rank::Sought;
pub use rows::{Earlier, Row, Section, Target, found, sections};
use talks::Talks;

struct Palette {
    cockpit: Entity<Cockpit>,
    state: Entity<CommandState>,
    sections: Vec<Section>,
    earlier: Vec<Rc<Row>>,
    earlier_stands: Earlier,
    has_read: bool,
    sought: Sought,
    shown: Vec<Section>,
    talks: Talks,
    words: String,
    _reading: Task<()>,
}

pub fn open(cockpit: &Entity<Cockpit>, window: &mut Window, cx: &mut App) {
    open_with(cockpit, String::new(), window, cx);
}

pub(crate) fn open_with(
    cockpit: &Entity<Cockpit>,
    words: String,
    window: &mut Window,
    cx: &mut App,
) {
    if window.has_active_dialog(cx) {
        return;
    }
    let palette = cx.new(|cx| Palette::new(cockpit.clone(), words, window, cx));
    let state = palette.read(cx).state.clone();
    window.open_dialog(cx, move |dialog, window, _| {
        dialog
            .w(within(layout::PALETTE_WIDTH, window))
            .rounded(radius::LG)
            .close_button(false)
            .p_0()
            .child(div().id(ids::PALETTE).child(palette.clone()).test_support())
    });
    state.update(cx, |state, cx| state.focus(window, cx));
}

impl Palette {
    fn new(
        cockpit: Entity<Cockpit>,
        words: String,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let sections = sections(cockpit.read(cx), cx);
        cockpit.update(cx, |cockpit, cx| cockpit.look_for_servers(cx));
        let read = cockpit.update(cx, |cockpit, cx| {
            cockpit.look_at_decisions(cx);
            cockpit.earlier_titles(cx)
        });
        let reading = cx.spawn(async move |this, cx| {
            let titles = read.await;
            this.update(cx, |this, cx| {
                this.earlier = rows::earlier_rows(this.cockpit.read(cx), titles);
                this.has_read = true;
                this.seek(cx);
            })
            .ok();
        });
        let state = cx.new(|cx| CommandState::new(window, cx));
        state.update(cx, |state, cx| state.set_query(words.clone(), window, cx));
        let mut palette = Self {
            cockpit,
            state,
            shown: found(&sections, (&[], Earlier::Last), &Sought::default()),
            sections,
            earlier: Vec::new(),
            earlier_stands: Earlier::Last,
            has_read: false,
            sought: Sought::default(),
            talks: Talks::default(),
            words: String::new(),
            _reading: reading,
        };
        if !words.is_empty() {
            palette.typed(&words, cx);
        }
        palette
    }

    fn seek(&mut self, cx: &mut Context<Self>) {
        let earlier = (self.earlier.as_slice(), self.earlier_stands);
        self.shown = found(&self.sections, earlier, &self.sought);
        let decided = rows::decided(self.cockpit.read(cx), &self.words);
        self.shown.extend(decided);
        self.shown.extend(self.talks.section());
        cx.notify();
    }

    fn typed(&mut self, query: &str, cx: &mut Context<Self>) {
        self.sought = Sought::new(query);
        query.trim().clone_into(&mut self.words);
        self.earlier_stands = match self.has_read {
            true => Earlier::Ranked,
            false => Earlier::Last,
        };
        self.seek_in_the_talks(query, cx);
        self.seek(cx);
    }

    fn row_at(&self, at: IndexPath) -> Option<&Rc<Row>> {
        self.shown.get(at.section)?.rows.get(at.row)
    }

    fn shows_more(&mut self, at: IndexPath, cx: &mut Context<Self>) -> bool {
        let row = self.row_at(at);
        let is_more = row.is_some_and(|row| matches!(row.target, Target::More));
        if is_more {
            self.show_more_talks(cx);
        }
        is_more
    }

    fn go(&self, at: IndexPath, window: &mut Window, cx: &mut Context<Self>) {
        let Some(row) = self.row_at(at) else {
            return;
        };
        match &row.target {
            Target::Run(_) | Target::More => {}
            Target::Services => self.cockpit.update(cx, |cockpit, cx| {
                cockpit.show_panel(PanelTab::Preview, cx);
                cockpit.show_services(cx);
            }),
            Target::Connections => self
                .cockpit
                .update(cx, |cockpit, cx| cockpit.show_settings(cx)),
            Target::Server(name) => {
                self.cockpit
                    .update(cx, |cockpit, cx| cockpit.open_a_server(name, window, cx));
            }
            Target::Back(session, point) => {
                let (session, point) = (*session, Rc::clone(point));
                let cockpit = self.cockpit.clone();
                window.defer(cx, move |window, cx| {
                    back::open(&cockpit, session, &point, window, cx);
                });
            }
            Target::Place(place) => {
                let place = *place;
                let words = self.state.read(cx).query(cx).to_string();
                self.cockpit
                    .update(cx, |cockpit, cx| cockpit.reach_place(place, words, cx));
            }
            Target::Decision(project, file) => {
                let (project, file) = (*project, file.clone());
                self.cockpit
                    .update(cx, |cockpit, cx| cockpit.show_decision(project, file, cx));
            }
            Target::Session(id) => {
                let id = *id;
                self.cockpit
                    .update(cx, |cockpit, cx| cockpit.reach_session(id, cx));
            }
            Target::Project(id) => {
                let id = *id;
                self.cockpit
                    .update(cx, |cockpit, cx| cockpit.open_project(id, cx));
            }
            Target::Step(action, of) if self.cockpit.read(cx).shown_session() == Some(*of) => {
                window.dispatch_action(action(), cx);
            }
            Target::Step(..) => shortcuts::say_it_is_too_late(window, cx),
        }
    }
}

fn item(row: &Rc<Row>) -> CommandItem {
    let shown = Rc::clone(row);
    let item = CommandItem::new()
        .label(row.label.clone())
        .child(move |window, cx| shown.face.row(&shown.label, window, cx));
    match row.target {
        Target::Run(action) => item.action(action()),
        Target::Step(..)
        | Target::Session(_)
        | Target::Project(_)
        | Target::Place(_)
        | Target::Server(_)
        | Target::Services
        | Target::Connections
        | Target::Decision(..)
        | Target::Back(..)
        | Target::More => item,
    }
}

fn nothing(typed: &str, cx: &App) -> impl IntoElement + use<> {
    let words = typed.trim();
    let told = match words.contains(char::is_whitespace) {
        true => say::commands::nothing_with_the_words(words),
        false => say::commands::nothing_with_the_word(words),
    };
    div()
        .id(ids::PALETTE_NOTHING)
        .w_full()
        .px(space::S2)
        .py(space::S6)
        .truncate()
        .type_body()
        .text_color(cx.theme().muted_foreground)
        .child(SharedString::from(told))
        .test_support()
}

fn note(told: &'static str, cx: &App) -> impl IntoElement + use<> {
    div()
        .id(ids::PALETTE_NOTE)
        .w_full()
        .px(space::S4)
        .pb(space::S3)
        .type_meta()
        .text_color(cx.theme().muted_foreground)
        .child(told)
        .test_support()
}

impl Render for Palette {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let (typing, choosing) = (cx.weak_entity(), cx.weak_entity());
        let is_asked = self.talks.is_asked();
        let list = Command::new(&self.state)
            .placeholder(say::commands::go_to())
            .filterable(false)
            .bordered(false)
            .large()
            .rounded(radius::LG - layout::HAIRLINE)
            .bg(cx.theme().popover)
            .max_h(layout::PALETTE_HEIGHT)
            .empty(move |state, _, cx| match is_asked {
                true => div().into_any_element(),
                false => nothing(&state.query(cx), cx).into_any_element(),
            })
            .on_query(move |query, _, cx| {
                typing.update(cx, |this, cx| this.typed(query, cx)).ok();
            })
            .on_confirm(move |at, window, cx| {
                let chosen = choosing.upgrade();
                let more = chosen.as_ref();
                if more.is_some_and(|it| it.update(cx, |this, cx| this.shows_more(at, cx))) {
                    return;
                }
                window.close_dialog(cx);
                if let Some(palette) = chosen {
                    palette.update(cx, |this, cx| this.go(at, window, cx));
                }
            });
        let list = match self.talks.note() {
            Some(told) => list.footer(move |_, _, cx| note(told, cx)),
            None => list,
        };
        self.shown.iter().fold(list, |list, section| {
            list.group(
                CommandGroup::new()
                    .label(section.title)
                    .items(section.rows.iter().map(item)),
            )
        })
    }
}
