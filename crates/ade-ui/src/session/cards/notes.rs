use std::cell::Cell;
use std::collections::BTreeMap;
use std::rc::Rc;

use ade_core::EventId;
use ade_words as say;
use gpui_kit::assets::IconName;
use gpui_kit::base::TextView;
use gpui_kit::base::text::markdown_ast::Node;
use gpui_kit::base::text::{CaretAffinity, MarkdownNode, TextViewState};
use gpui_kit::component::ActiveTheme;
use gpui_kit::component::button::Button;
use gpui_kit::component::input::{Escape, InputEvent, TextareaState};
use gpui_kit::prelude::*;
use gpui_kit::{
    AnyElement, App, Bounds, Context, Entity, EventEmitter, Focusable, Hsla, KeyDownEvent, Pixels,
    Point, Subscription, TestSupportExt, Window, canvas, div,
};

use super::field::{REPLY_LINES, written};
use super::steps::{Step, name_if_needed, steps, with_room_for_notes};
use crate::ids;
use crate::session::reader::Reading;
use crate::tokens::{answer, space};
use crate::tongue::answering;
use crate::words::Words as _;

const NOTE: &str = "note";

pub(crate) struct Sent;

struct Note {
    words: Entity<TextareaState>,
    _heard: Subscription,
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct Pointed {
    step: usize,
    top: Pixels,
    tall: Pixels,
    wide: Pixels,
}

pub(crate) struct Notes {
    card: EventId,
    mark: String,
    text: String,
    steps: Vec<Step>,
    drawn: Vec<Step>,
    plan: Entity<TextViewState>,
    reading: Reading,
    notes: BTreeMap<usize, Note>,
    pointed: Option<Pointed>,
    frame: Rc<Cell<Bounds<Pixels>>>,
    comes_into_sight: Rc<Cell<bool>>,
}

impl EventEmitter<Sent> for Notes {}

impl Notes {
    pub(super) fn new(
        card: EventId,
        text: String,
        plan: Entity<TextViewState>,
        reading: Reading,
    ) -> Self {
        let own = steps(&text);
        Self {
            card,
            mark: format!("{NOTE}-{card}"),
            drawn: own.clone(),
            steps: own,
            text,
            plan,
            reading,
            notes: BTreeMap::new(),
            pointed: None,
            frame: Rc::default(),
            comes_into_sight: Rc::default(),
        }
    }

    pub(super) fn told(&self, cx: &App) -> Vec<String> {
        let told = self.notes.iter().filter_map(|(ix, note)| {
            let words = note.words.read(cx).value().trim().to_owned();
            let number = self.steps.get(*ix)?.number;
            let name = name_if_needed(&self.text, &self.steps, *ix);
            (!words.is_empty()).then(|| match name {
                Some(name) => say::cards::about_a_named_step(number, name, words),
                None => say::cards::about_a_step(number, words),
            })
        });
        told.collect()
    }

    fn draw_again(&mut self, cx: &mut Context<Self>) {
        let is_noted = |ix: usize| self.notes.contains_key(&ix);
        let whole = with_room_for_notes(&self.text, &self.steps, &self.mark, is_noted);
        self.drawn = steps(&whole);
        self.plan.update(cx, |plan, cx| plan.set_text(&whole, cx));
        cx.notify();
    }

    fn opens(&mut self, step: usize, window: &mut Window, cx: &mut Context<Self>) {
        let Some(number) = self.steps.get(step).map(|step| step.number) else {
            return;
        };
        self.pointed = None;
        self.notes
            .retain(|ix, note| *ix == step || !note.words.read(cx).value().trim().is_empty());
        let note = self.notes.entry(step).or_insert_with(|| {
            let placeholder = say::cards::note_to_a_step(number);
            let words = cx.new(|cx| answering(REPLY_LINES, window, cx).placeholder(placeholder));
            let heard = cx.subscribe_in(&words, window, Self::hears);
            Note {
                words,
                _heard: heard,
            }
        });
        note.words
            .clone()
            .update(cx, |words, cx| words.focus(window, cx));
        self.comes_into_sight.set(true);
        self.draw_again(cx);
    }

    fn hears(
        &mut self,
        _: &Entity<TextareaState>,
        event: &InputEvent,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        match event {
            InputEvent::PressEnter { shift: false, .. } if !self.told(cx).is_empty() => {
                cx.emit(Sent)
            }
            InputEvent::Change => cx.notify(),
            _ => {}
        }
    }

    fn is_left(&mut self, step: usize, window: &mut Window, cx: &mut Context<Self>) {
        window.focus(&self.reading.focus, cx);
        let note = self.notes.get(&step);
        if note.is_some_and(|note| note.words.read(cx).value().trim().is_empty()) {
            self.notes.remove(&step);
            self.draw_again(cx);
        }
    }

    fn points_at(&mut self, at: Option<Point<Pixels>>, cx: &mut Context<Self>) {
        let pointed = at.and_then(|at| self.step_at(at, cx));
        if self.pointed != pointed {
            self.pointed = pointed;
            cx.notify();
        }
    }

    fn step_at(&self, at: Point<Pixels>, cx: &App) -> Option<Pointed> {
        let plan = self.plan.read(cx);
        let offset = plan.source_offset_for_point(at)?.offset();
        let holds = |step: &Step| step.said.start <= offset && offset <= step.said.end;
        let step = self.drawn.iter().position(holds)?;
        if self.notes.contains_key(&step) {
            return None;
        }
        let begins = self.drawn[step].said.start;
        let line = plan.bounds_for_source_offset(begins, CaretAffinity::Downstream)?;
        let frame = self.frame.get();
        Some(Pointed {
            step,
            top: line.top() - frame.top(),
            tall: line.size.height,
            wide: line.left() - frame.left(),
        })
    }

    fn hears_a_number(
        &mut self,
        event: &KeyDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let mut notes = self.notes.values();
        let writes = notes.any(|note| note.words.focus_handle(cx).is_focused(window));
        let is_read = self.reading.focus.contains_focused(window, cx) && !writes;
        if !is_read || event.keystroke.modifiers.modified() {
            return;
        }
        let number = event.keystroke.key.parse::<usize>().ok();
        let step = number.and_then(|number| {
            let mut steps = self.steps.iter();
            steps.position(|step| step.number == number)
        });
        if let Some(step) = step.filter(|_| !event.is_held) {
            cx.stop_propagation();
            self.opens(step, window, cx);
        }
    }
}

fn is_the_place(node: &Node, mark: &str) -> Option<MarkdownNode> {
    let Node::Code(code) = node else {
        return None;
    };
    let step: usize = code.value.trim().parse().ok()?;
    (code.lang.as_deref() == Some(mark)).then(|| MarkdownNode::new(NOTE, step))
}

fn field(notes: &Entity<Notes>, step: usize, sent: bool, cx: &App) -> Option<AnyElement> {
    let own = notes.read(cx);
    let number = own.steps.get(step)?.number;
    let words = &own.notes.get(&step)?.words;
    let label = say::cards::note_to_a_step(number);
    let line = written(ids::plan_note(own.card, step), words, label, sent, cx);
    let (leaves, reading) = (notes.clone(), own.reading.clone());
    let comes = Rc::clone(&own.comes_into_sight);
    let looked_for = canvas(
        move |bounds, window, cx| {
            if comes.replace(false) && reading.shows(bounds) {
                let view = window.current_view();
                window.defer(cx, move |_, cx| cx.notify(view));
            }
        },
        |_, (), _, _| {},
    );
    let line = line.on_action(move |_: &Escape, window, cx| {
        leaves.update(cx, |notes, cx| notes.is_left(step, window, cx));
    });
    let place = div()
        .relative()
        .w_full()
        .py(space::S2)
        .child(line.test_support());
    Some(
        place
            .child(looked_for.absolute().inset_0())
            .into_any_element(),
    )
}

pub(super) fn with_notes(text: TextView, notes: &Entity<Notes>, sent: bool, cx: &App) -> TextView {
    let mark = notes.read(cx).mark.clone();
    let notes = notes.clone();
    text.markdown_block_parser(move |node, _| is_the_place(node, &mark))
        .markdown_block_renderer(NOTE, move |node, _, cx| {
            let step = node.data::<usize>();
            let field = step.and_then(|step| field(&notes, *step, sent, cx));
            field.unwrap_or_else(|| div().into_any_element())
        })
}

fn sign(notes: &Entity<Notes>, ground: Hsla, cx: &App) -> Option<AnyElement> {
    let own = notes.read(cx);
    let Pointed {
        step,
        top,
        tall,
        wide,
    } = own.pointed?;
    let label = say::cards::note_to_a_step(own.steps.get(step)?.number);
    let opens = notes.clone();
    let button = Button::new(ids::plan_step(own.card, step))
        .icon(IconName::MessageSquarePlus)
        .word(cx.theme().muted_foreground, cx)
        .size_full()
        .p_0()
        .tooltip(label.clone())
        .accessibility_label(label)
        .on_click(move |_, window, cx| {
            opens.update(cx, |notes, cx| notes.opens(step, window, cx));
        });
    let place = div().absolute().left_0().top(top).h(tall);
    let place = place.w(wide.max(answer::SIGN_OF_A_NOTE)).bg(ground);
    Some(place.child(button).into_any_element())
}

pub(super) fn noted_steps(
    content: impl IntoElement,
    notes: &Entity<Notes>,
    ground: Hsla,
    cx: &App,
) -> AnyElement {
    let own = notes.read(cx);
    let frame = Rc::clone(&own.frame);
    let (points, leaves) = (notes.clone(), notes.clone());
    div()
        .id(ids::plan_steps(own.card))
        .relative()
        .w_full()
        .on_mouse_move(move |event, _, cx| {
            points.update(cx, |notes, cx| notes.points_at(Some(event.position), cx));
        })
        .on_hover(move |is_over, _, cx| {
            if !is_over {
                leaves.update(cx, |notes, cx| notes.points_at(None, cx));
            }
        })
        .child(content.into_any_element())
        .child(
            canvas(move |bounds, _, _| frame.set(bounds), |_, (), _, _| {})
                .absolute()
                .inset_0(),
        )
        .children(sign(notes, ground, cx))
        .test_support()
        .into_any_element()
}

pub(super) fn hears_numbers(
    notes: &Entity<Notes>,
) -> impl Fn(&KeyDownEvent, &mut Window, &mut App) + use<> {
    let notes = notes.clone();
    move |event, window, cx| {
        notes.update(cx, |notes, cx| notes.hears_a_number(event, window, cx));
    }
}
