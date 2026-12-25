mod face;
mod rank;
mod rows;

use std::rc::Rc;

use ade_words as say;
use gpui_kit::base::IndexPath;
use gpui_kit::component::command::{Command, CommandGroup, CommandItem, CommandState};
use gpui_kit::component::{ActiveTheme, Sizable, WindowExt as _};
use gpui_kit::prelude::*;
use gpui_kit::{App, Context, Entity, SharedString, Task, TestSupportExt, Window, div};

use crate::cockpit::Cockpit;
use crate::text_size::within;
use crate::theme::layout;
use crate::tokens::{Type, radius, space};
use crate::{ids, shortcuts};

pub use rank::Sought;
pub use rows::{Earlier, Row, Section, Target, found, sections};

struct Palette {
    cockpit: Entity<Cockpit>,
    state: Entity<CommandState>,
    sections: Vec<Section>,
    earlier: Vec<Rc<Row>>,
    earlier_stands: Earlier,
    has_read: bool,
    sought: Sought,
    shown: Vec<Section>,
    _reading: Task<()>,
}

pub fn open(cockpit: &Entity<Cockpit>, window: &mut Window, cx: &mut App) {
    if window.has_active_dialog(cx) {
        return;
    }
    let palette = cx.new(|cx| Palette::new(cockpit.clone(), window, cx));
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
    fn new(cockpit: Entity<Cockpit>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let sections = sections(cockpit.read(cx), cx);
        let read = cockpit.update(cx, |cockpit, cx| cockpit.earlier_titles(cx));
        let reading = cx.spawn(async move |this, cx| {
            let titles = read.await;
            this.update(cx, |this, cx| {
                this.earlier = rows::earlier_rows(this.cockpit.read(cx), titles);
                this.has_read = true;
                this.seek(cx);
            })
            .ok();
        });
        Self {
            cockpit,
            state: cx.new(|cx| CommandState::new(window, cx)),
            shown: found(&sections, (&[], Earlier::Last), &Sought::default()),
            sections,
            earlier: Vec::new(),
            earlier_stands: Earlier::Last,
            has_read: false,
            sought: Sought::default(),
            _reading: reading,
        }
    }

    fn seek(&mut self, cx: &mut Context<Self>) {
        let earlier = (self.earlier.as_slice(), self.earlier_stands);
        self.shown = found(&self.sections, earlier, &self.sought);
        cx.notify();
    }

    fn typed(&mut self, query: &str, cx: &mut Context<Self>) {
        self.sought = Sought::new(query);
        self.earlier_stands = match self.has_read {
            true => Earlier::Ranked,
            false => Earlier::Last,
        };
        self.seek(cx);
    }

    fn go(&self, at: IndexPath, window: &mut Window, cx: &mut Context<Self>) {
        let section = self.shown.get(at.section);
        let Some(row) = section.and_then(|section| section.rows.get(at.row)) else {
            return;
        };
        match row.target {
            Target::Run(_) => {}
            Target::Session(id) => {
                self.cockpit
                    .update(cx, |cockpit, cx| cockpit.reach_session(id, cx));
            }
            Target::Project(id) => {
                self.cockpit
                    .update(cx, |cockpit, cx| cockpit.open_project(id, cx));
            }
            Target::Step(action, of) if self.cockpit.read(cx).shown_session() == Some(of) => {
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
        Target::Step(..) | Target::Session(_) | Target::Project(_) => item,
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

impl Render for Palette {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let (typing, choosing) = (cx.weak_entity(), cx.weak_entity());
        let list = Command::new(&self.state)
            .placeholder(say::commands::go_to())
            .filterable(false)
            .bordered(false)
            .large()
            .rounded(radius::LG - layout::HAIRLINE)
            .bg(cx.theme().popover)
            .max_h(layout::PALETTE_HEIGHT)
            .empty(|state, _, cx| nothing(&state.query(cx), cx))
            .on_query(move |query, _, cx| {
                typing.update(cx, |this, cx| this.typed(query, cx)).ok();
            })
            .on_confirm(move |at, window, cx| {
                let chosen = choosing.upgrade();
                window.close_dialog(cx);
                if let Some(palette) = chosen {
                    palette.update(cx, |this, cx| this.go(at, window, cx));
                }
            });
        self.shown.iter().fold(list, |list, section| {
            list.group(
                CommandGroup::new()
                    .label(section.title)
                    .items(section.rows.iter().map(item)),
            )
        })
    }
}
