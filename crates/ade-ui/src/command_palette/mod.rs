mod arranged;
pub mod asked;
mod face;
mod finder;
mod foot;
mod found;
mod found_face;
mod given;
mod here;
mod in_text;
mod named;
mod rank;
mod rows;
mod talks;
#[cfg(test)]
mod tests;

use std::path::PathBuf;
use std::rc::Rc;

use ade_files::tree::create_file;
use ade_words as say;
use gpui_kit::base::IndexPath;
use gpui_kit::base::actions::Confirm;
use gpui_kit::component::command::{Command, CommandGroup, CommandItem, CommandState};
use gpui_kit::component::{ActiveTheme, Disableable as _, Sizable, WindowExt as _};
use gpui_kit::prelude::*;
use gpui_kit::{
    AnyWindowHandle, App, Context, Entity, SharedString, Task, TestSupportExt, Window, div,
};

use crate::cockpit::{Cockpit, PanelTab};
use crate::session::back;
use crate::text_size::within;
use crate::theme::layout;
use crate::toasts::{self, Toast};
use crate::tokens::radius;
use crate::{files, ids, shortcuts};

use asked::{Asked, Sign};
use finder::Finder;
pub(crate) use given::{Places, open_places};
pub use rank::Sought;
pub use rows::{Earlier, Kind, Row, Section, Target, found, sections};
use talks::Talks;

struct Palette {
    cockpit: Entity<Cockpit>,
    state: Entity<CommandState>,
    sections: Vec<Section>,
    earlier: Vec<Rc<Row>>,
    earlier_stands: Earlier,
    has_read: bool,
    sought: Sought,
    meant: Sought,
    shown: Vec<Section>,
    talks: Talks,
    finder: Option<Finder>,
    window: AnyWindowHandle,
    words: String,
    _reading: Task<()>,
}

pub(crate) fn open_asking(
    cockpit: &Entity<Cockpit>,
    words: String,
    window: &mut Window,
    cx: &mut App,
) {
    open_with(cockpit, words, window, cx);
}

pub fn open(cockpit: &Entity<Cockpit>, window: &mut Window, cx: &mut App) {
    open_with(cockpit, String::new(), window, cx);
}

fn open_with(
    cockpit: &Entity<Cockpit>,
    words: String,
    window: &mut Window,
    cx: &mut App,
) -> Option<Entity<Palette>> {
    if window.has_active_dialog(cx) {
        return None;
    }
    let palette = cx.new(|cx| Palette::new(cockpit.clone(), words, window, cx));
    let state = palette.read(cx).state.clone();
    let opened = palette.clone();
    window.open_dialog(cx, move |dialog, window, _| {
        let heeds = palette.clone();
        dialog
            .w(within(layout::PALETTE_WIDTH, window))
            .rounded(radius::LG)
            .close_button(false)
            .p_0()
            .child(
                div()
                    .id(ids::PALETTE)
                    .capture_action(move |_: &Confirm, _, cx| {
                        heeds.update(cx, |palette, _| palette.heeds_the_enter());
                    })
                    .child(palette.clone())
                    .test_support(),
            )
    });
    state.update(cx, |state, cx| state.focus(window, cx));
    Some(opened)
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
        let finder = Finder::at_hand(&cockpit, cx);
        let mut palette = Self {
            cockpit,
            state,
            shown: found(&sections, (&[], Earlier::Last), &Sought::default()),
            sections,
            earlier: Vec::new(),
            earlier_stands: Earlier::Last,
            has_read: false,
            sought: Sought::default(),
            meant: Sought::default(),
            talks: Talks::default(),
            finder,
            window: window.window_handle(),
            words: String::new(),
            _reading: reading,
        };
        palette.reads_the_files(cx);
        match words.is_empty() {
            true => palette.seek(cx),
            false => palette.typed(&words, cx),
        }
        palette
    }

    fn seek(&mut self, cx: &mut Context<Self>) {
        if self.finder.is_some() {
            self.arranges(cx);
        } else {
            let earlier = (self.earlier.as_slice(), self.earlier_stands);
            self.shown = found(&self.sections, earlier, &self.sought);
            let decided = here::decided(self.cockpit.read(cx), &self.words);
            self.shown.extend(decided);
            self.shown.extend(self.talks.section());
        }
        cx.notify();
    }

    fn typed(&mut self, query: &str, cx: &mut Context<Self>) {
        let asked = match self.finder {
            Some(_) => Asked::of(query),
            None => Asked::plainly(query),
        };
        self.sought = Sought::new(&asked.words);
        asked.words.trim().clone_into(&mut self.words);
        self.earlier_stands = match self.has_read {
            true => Earlier::Ranked,
            false => Earlier::Last,
        };
        let is_said = asked.sign == Sign::Everything && asked.spot.is_none();
        self.seek_in_the_talks(if is_said { &asked.words } else { "" }, cx);
        match self.finder {
            Some(_) => self.finds(asked, cx),
            None => self.seek(cx),
        }
    }

    fn row_at(&self, at: IndexPath) -> Option<&Rc<Row>> {
        self.shown.get(at.section)?.rows.get(at.row)
    }

    fn first_place(&self) -> Option<IndexPath> {
        let mut places = self.shown.iter().enumerate().flat_map(|(section, of)| {
            let rows = of.rows.iter().enumerate();
            rows.map(move |(row, of)| (IndexPath::new(row).section(section), of))
        });
        let first = places.find(|(_, row)| !matches!(row.target, Target::Nowhere));
        first.map(|(at, _)| at)
    }

    fn stays(&mut self, at: IndexPath, window: &mut Window, cx: &mut Context<Self>) -> bool {
        let is_first = self.first_place() == Some(at);
        let is_behind = |finder: &&mut Finder| is_first && finder.is_behind();
        if let Some(finder) = self.finder.as_mut().filter(is_behind) {
            finder.goes_when_told = true;
            return true;
        }
        let Some(row) = self.row_at(at).cloned() else {
            return false;
        };
        match &row.target {
            Target::More => self.show_more_talks(cx),
            Target::Rest(kind) => {
                if let Some(finder) = &mut self.finder {
                    finder.open.insert(*kind);
                }
                self.seek(cx);
            }
            Target::InText(words) => {
                let query = format!("{}{words}", Sign::Text.letter());
                self.state
                    .update(cx, |state, cx| state.set_query(query, window, cx));
            }
            Target::Nowhere => {}
            _ => return false,
        }
        true
    }

    fn goes_if_it_was_told(&mut self, cx: &mut Context<Self>) {
        let is_told = |finder: &&mut Finder| finder.goes_when_told && !finder.is_behind();
        let Some(finder) = self.finder.as_mut().filter(is_told) else {
            return;
        };
        finder.goes_when_told = false;
        if let Some(at) = self.first_place() {
            let (palette, window) = (cx.entity(), self.window);
            cx.defer(move |cx| {
                window
                    .update(cx, |_, window, cx| chosen(&palette, at, window, cx))
                    .ok();
            });
        }
    }

    fn creates(&self, folder: PathBuf, name: String, cx: &mut Context<Self>) {
        let (cockpit, window) = (self.cockpit.clone(), self.window);
        let created = cx.background_spawn(async move { create_file(&folder, &name) });
        cx.spawn(async move |_, cx| {
            let created = created.await;
            let tells = |window: &mut Window, cx: &mut App| match created {
                Ok(path) => cockpit.update(cx, |cockpit, cx| cockpit.open_in_code(path, false, cx)),
                Err(error) => toasts::push(Toast::warning(files::about(&error)), window, cx),
            };
            window.update(cx, |_, window, cx| tells(window, cx)).ok();
        })
        .detach();
    }

    fn go(&self, at: IndexPath, window: &mut Window, cx: &mut Context<Self>) {
        let Some(row) = self.row_at(at) else {
            return;
        };
        match &row.target {
            Target::Run(action) if self.finder.is_some() => window.dispatch_action(action(), cx),
            Target::Run(_)
            | Target::More
            | Target::Rest(_)
            | Target::InText(_)
            | Target::Nowhere => {}
            Target::File { path, spot } => {
                let (path, spot) = (path.clone(), spot.clone());
                self.cockpit
                    .update(cx, |cockpit, cx| cockpit.open_at(path, spot, cx));
            }
            Target::NewFile { folder, name } => self.creates(folder.clone(), name.clone(), cx),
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
                let (cockpit, session, point) = (self.cockpit.clone(), *session, Rc::clone(point));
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

fn item(row: &Rc<Row>, lit: Option<&Sought>) -> CommandItem {
    let shown = Rc::clone(row);
    let letters = lit.map(|sought| row.lit(sought)).unwrap_or_default();
    let item = CommandItem::new()
        .label(row.spoken())
        .disabled(matches!(row.target, Target::Nowhere))
        .child(move |window, cx| shown.face.row(&shown.label, &letters, window, cx));
    match row.target {
        Target::Run(action) if lit.is_none() => item.action(action()),
        _ => item,
    }
}

fn chosen(palette: &Entity<Palette>, at: IndexPath, window: &mut Window, cx: &mut App) {
    if palette.update(cx, |this, cx| this.stays(at, window, cx)) {
        return;
    }
    window.close_dialog(cx);
    palette.update(cx, |this, cx| this.go(at, window, cx));
}

impl Render for Palette {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let (typing, choosing) = (cx.weak_entity(), cx.weak_entity());
        let is_asked = self.talks.is_asked() || self.finder.is_some();
        let list = Command::new(&self.state)
            .placeholder(match self.finder {
                Some(_) => say::commands::files_sessions_commands(),
                None => say::commands::go_to(),
            })
            .filterable(false)
            .bordered(false)
            .large()
            .rounded(radius::LG - layout::HAIRLINE)
            .bg(cx.theme().popover)
            .max_h(layout::PALETTE_HEIGHT)
            .empty(move |state, _, cx| match is_asked {
                true => div().into_any_element(),
                false => foot::nothing(&state.query(cx), cx).into_any_element(),
            })
            .on_query(move |query, _, cx| {
                typing.update(cx, |this, cx| this.typed(query, cx)).ok();
            })
            .on_confirm(move |at, window, cx| match choosing.upgrade() {
                Some(palette) => chosen(&palette, at, window, cx),
                None => window.close_dialog(cx),
            });
        let of_the_finder = self.finder.as_ref();
        let in_text = of_the_finder.and_then(|finder| finder.in_text.note());
        let told = in_text.map(SharedString::from);
        let named = of_the_finder.filter(|finder| finder.is_about_symbols());
        let named = named.and_then(|finder| finder.named.note(cx));
        let told = told.or_else(|| named.map(SharedString::from));
        let told = told.or_else(|| self.talks.note().map(SharedString::from));
        let is_at_rest = of_the_finder.is_some_and(|finder| finder.is_at_rest());
        let list = match told {
            Some(told) => list.footer(move |_, _, cx| foot::note(told.clone(), cx)),
            None if is_at_rest => {
                let state = self.state.clone();
                list.footer(move |_, _, cx| foot::signs(&state, cx))
            }
            None => list,
        };
        let lit = of_the_finder.map(|_| &self.meant);
        self.shown.iter().fold(list, |list, section| {
            let rows = section.rows.iter().map(|row| item(row, lit));
            let group = CommandGroup::new().items(rows);
            list.group(match (&section.told, section.title) {
                (Some(told), _) => group.label(told.clone()),
                (None, "") => group,
                (None, title) => group.label(title),
            })
        })
    }
}
