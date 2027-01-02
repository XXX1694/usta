use ade_core::asked::revealed;
use ade_core::deeds::SHELL_TOOL;
use ade_core::{Asked, AskedKind, EventId};
use ade_words as say;
use gpui_kit::base::TextView;
use gpui_kit::base::text::TextViewState;
use gpui_kit::component::button::Button;
use gpui_kit::component::{ActiveTheme, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{
    App, Bounds, Div, Entity, Hsla, Pixels, canvas, div, fill as fill_quad, point, size as area,
};

use super::Held;
use super::held::Measured;
use super::notes::{hears_numbers, noted_steps, with_notes};
use crate::code::code_block;
use crate::detail::{DetailLine, LineTone};
use crate::fill;
use crate::ids;
use crate::session::reader::reader;
use crate::session::said::{AS_IT_IS, dressed, said};
use crate::surface::ground_of_what_waits;
use crate::syntax::Lang;
use crate::tokens::{DIM_ALPHA, Type, answer, press, size, space};
use crate::words::Words as _;

const PROBES: [f32; 4] = [0.02, 0.1, 0.25, 0.5];

pub(super) fn count(hidden: u64) -> usize {
    usize::try_from(hidden).unwrap_or(usize::MAX)
}

fn gap_note(hidden: u64) -> String {
    say::cards::hidden_here(count(hidden))
}

fn without_final_newline(text: &str) -> &str {
    text.strip_suffix('\n').unwrap_or(text)
}

fn toned(kind: AskedKind, line: &str) -> LineTone {
    if kind != AskedKind::Change {
        return LineTone::Plain;
    }
    match line.chars().next() {
        Some('+') => LineTone::Added,
        Some('-') => LineTone::Removed,
        Some('@') => LineTone::Quiet,
        _ => LineTone::Plain,
    }
}

fn part(kind: AskedKind, text: &str) -> impl Iterator<Item = DetailLine> {
    revealed(without_final_newline(text))
        .split('\n')
        .map(|line| DetailLine::new(line, toned(kind, line)))
        .collect::<Vec<_>>()
        .into_iter()
}

fn lines(asked: &Asked) -> Vec<DetailLine> {
    if asked.shown().is_empty() && asked.tail.is_empty() {
        return Vec::new();
    }
    let mut lines: Vec<DetailLine> = part(asked.kind, asked.shown()).collect();
    if asked.hidden > 0 {
        lines.push(DetailLine::new(&gap_note(asked.hidden), LineTone::Quiet));
        lines.extend(part(asked.kind, &asked.tail));
    }
    lines
}

pub(super) fn markdown(asked: &Asked) -> String {
    if asked.hidden == 0 {
        return revealed(asked.shown()).into_owned();
    }
    format!(
        "{}\n\n**{}**\n\n{}",
        revealed(asked.shown()),
        gap_note(asked.hidden),
        revealed(&asked.tail)
    )
}

fn all_of(lines: &[DetailLine]) -> String {
    match lines {
        [only] => say::cards::show_all_characters(only.text.chars().count()),
        many => say::cards::show_all_lines(many.len()),
    }
}

fn whole_lines(room: Pixels) -> Pixels {
    let lines = ((room - space::S2) / size::CODE_LINE.lines(1.))
        .floor()
        .max(1.);
    space::S2 + size::CODE_LINE.lines(lines)
}

fn noted<N: Fn(&mut Measured, Pixels) + 'static>(
    held: &Held,
    note: N,
) -> impl IntoElement + use<N> {
    let measured = held.measured.clone();
    canvas(
        move |bounds, window, cx| {
            let mut now = measured.get();
            note(&mut now, bounds.size.height);
            if measured.replace(now) != now {
                let view = window.current_view();
                window.defer(cx, move |_, cx| cx.notify(view));
            }
        },
        |_, (), _, _| {},
    )
    .absolute()
    .inset_0()
}

pub(super) fn noted_card(held: &Held) -> impl IntoElement + use<> {
    let room = held.room;
    noted(held, move |measured, height| {
        measured.card = height;
        measured.room = room;
    })
}

pub(super) fn hands_the_keyboard_on(held: &Held) -> impl IntoElement + use<> {
    let is_seen = held.is_seen();
    let passes = !held.takes_keys();
    let has_passed = held.has_passed.clone();
    let (from, to) = (held.reading.focus.clone(), held.first_stop().clone());
    canvas(
        move |_, window, cx| {
            let is_the_first_look = is_seen && !has_passed.replace(true);
            if is_the_first_look && passes && from.is_focused(window) {
                window.defer(cx, move |window, cx| window.focus(&to, cx));
            }
        },
        |_, (), _, _| {},
    )
    .absolute()
    .size_0()
}

fn cut_line(plan: &TextViewState, seen: Bounds<Pixels>) -> Option<Bounds<Pixels>> {
    let foot = seen.bottom() - answer::OVER_THE_RULE;
    PROBES.into_iter().find_map(|share| {
        let at = point(seen.left() + seen.size.width * share, foot);
        let hit = plan.source_offset_for_point(at)?;
        let line = plan.bounds_for_source_offset(hit.offset(), hit.affinity())?;
        (line.top() < foot && line.bottom() > foot).then_some(line)
    })
}

fn whole_last_line(plan: &Entity<TextViewState>, surface: Hsla) -> impl IntoElement + use<> {
    let plan = plan.clone();
    canvas(
        |_, _, _| (),
        move |bounds, (), window, cx| {
            let Some(line) = cut_line(plan.read(cx), bounds) else {
                return;
            };
            let from = point(bounds.left(), line.top());
            let foot = bounds.bottom() - answer::RULE;
            let cover = area(bounds.size.width, foot - line.top());
            window.paint_quad(fill_quad(Bounds::new(from, cover), surface));
        },
    )
    .absolute()
    .inset_0()
}

pub(super) fn body(
    id: EventId,
    tool: &str,
    asked: Option<&Asked>,
    detail: &str,
    (held, takes_keys): (&Held, bool),
    (open, sent): (Button, bool),
    cx: &App,
) -> Div {
    let theme = cx.theme();
    let plain;
    let asked = match asked {
        Some(asked) => asked,
        None => {
            plain = Asked::new(AskedKind::Input, detail);
            &plain
        }
    };
    let lines = lines(asked);
    if lines.is_empty() {
        return div();
    }
    let plan = asked.kind == AskedKind::Plan;
    let cut = !held.whole && held.is_cut();
    let ground = match !sent || asked.in_terminal {
        true => ground_of_what_waits(cx),
        false => fill::card(cx),
    };
    let content = match held.plan.as_ref().filter(|_| plan) {
        Some(state) => {
            let text = dressed(TextView::new(state), AS_IT_IS, cx);
            let prose = div().type_prose();
            match &held.notes {
                Some(notes) => {
                    let text = with_notes(text, notes, sent, cx);
                    prose.child(noted_steps(text, notes, ground, cx))
                }
                None => prose.child(text),
            }
        }
        None if plan => div().type_prose().child(said(id, &markdown(asked), cx)),
        None => {
            let lang = match asked.kind {
                AskedKind::Change => asked.path.as_deref().and_then(Lang::of_path),
                _ => (tool == SHELL_TOOL && lines.len() > 1).then_some(Lang::Shell),
            };
            code_block(&lines, lang, cx)
                .rounded(Pixels::ZERO)
                .bg(ground)
                .when(asked.kind != AskedKind::Change, |code| code.ml(-space::S3))
        }
    };
    let content = div()
        .relative()
        .flex_none()
        .w_full()
        .child(content)
        .child(noted(held, |measured, height| measured.content = height));
    let room = match (held.whole, cut) {
        (true, _) => Pixels::MAX,
        (false, false) => held.room,
        (false, true) if plan => held.room - size::ROW_XL,
        (false, true) => whole_lines(held.room - size::ROW_XL),
    };
    let line = if !cut && !held.whole {
        ground
    } else {
        theme.input.opacity(DIM_ALPHA)
    };
    let whole = held.plan.as_ref().filter(|_| plan && cut);
    let stands_while_one_writes = cut && held.says;
    v_flex()
        .relative()
        .w_full()
        .gap(space::S1)
        .child(noted(held, |measured, height| measured.block = height))
        .child(
            div()
                .relative()
                .w_full()
                .when(stands_while_one_writes, |block| {
                    block.min_h(held.room - size::ROW_XL)
                })
                .when_some(held.notes.as_ref(), |block, notes| {
                    block.on_key_down(hears_numbers(notes))
                })
                .child(
                    reader(
                        ids::permission_body(id),
                        (&held.reading, takes_keys),
                        room,
                        ground,
                        content,
                        cx,
                    )
                    .border_x_0()
                    .rounded(Pixels::ZERO)
                    .border_color(line),
                )
                .children(whole.map(|plan| whole_last_line(plan, ground))),
        )
        .when(cut || held.whole, |block| {
            let label = match held.whole {
                true => say::cards::show_less().to_owned(),
                false => all_of(&lines),
            };
            block.child(
                h_flex()
                    .h(size::ROW_LG)
                    .ml(-press::PAD)
                    .child(open.label(label).word(fill::control(cx), cx)),
            )
        })
}

#[cfg(test)]
mod tests {
    use gpui_kit::{Context, Render, TestAppContext, Window, px};

    use super::*;

    struct Framed {
        plan: Entity<TextViewState>,
        tall: Pixels,
    }

    impl Render for Framed {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            let text = div().w_full().flex_none().child(TextView::new(&self.plan));
            let frame = div().w(px(300.)).h(self.tall);
            let frame = frame.border_y_1().border_color(cx.theme().foreground);
            frame.overflow_hidden().child(text)
        }
    }

    #[gpui_kit::test]
    fn a_line_cut_by_the_frame_is_found_wherever_it_is_cut(cx: &mut TestAppContext) {
        cx.update(gpui_kit::init);
        let words = "word ".repeat(200);
        let (framed, cx) = cx.add_window_view(|_, cx| Framed {
            plan: cx.new(|cx| TextViewState::markdown(&words, cx).hit_testable(true)),
            tall: px(20.),
        });
        for tall in [30., 41., 52., 63., 74.].map(px) {
            framed.update(cx, |framed, cx| {
                framed.tall = tall;
                cx.notify();
            });
            cx.run_until_parked();
            let seen = Bounds::new(point(px(0.), px(0.)), area(px(300.), tall));
            let line = framed.read_with(cx, |framed, cx| cut_line(framed.plan.read(cx), seen));
            let line = line.unwrap_or_else(|| panic!("nothing is cut at {tall:?}"));
            assert!(line.top() < seen.bottom() && line.bottom() >= seen.bottom() - px(2.));
        }
    }

    fn texts(asked: &Asked) -> Vec<(String, LineTone)> {
        lines(asked)
            .into_iter()
            .map(|line| (line.text, line.tone))
            .collect()
    }

    #[test]
    fn stored_text_is_spelled_out_before_it_is_drawn() {
        let asked = Asked::new(AskedKind::Command, "ls \u{202E}a\r\nrm b\n");
        assert_eq!(
            texts(&asked),
            [
                ("ls ⟨U+202E⟩a␍".to_owned(), LineTone::Plain),
                ("rm b".to_owned(), LineTone::Plain),
            ]
        );
    }

    #[test]
    fn a_text_that_is_never_saved_is_still_read_on_the_card() {
        let asked = Asked::new(AskedKind::Input, "text: ••••").never_saving("text: hunter2");
        assert_eq!(
            texts(&asked),
            [("text: hunter2".to_owned(), LineTone::Plain)]
        );
        assert_eq!(markdown(&asked), "text: hunter2");
    }

    #[test]
    fn a_cut_request_says_where_the_gap_is() {
        let mut asked = Asked::new(AskedKind::Change, "-old");
        asked.tail = "+new".to_owned();
        asked.hidden = 12;
        assert_eq!(
            texts(&asked),
            [
                ("-old".to_owned(), LineTone::Removed),
                ("⋯ 12 characters hidden here ⋯".to_owned(), LineTone::Quiet),
                ("+new".to_owned(), LineTone::Added),
            ]
        );
        assert_eq!(
            markdown(&asked),
            "-old\n\n**⋯ 12 characters hidden here ⋯**\n\n+new"
        );
    }
}
