use ade_core::Standing;
use ade_core::team::Member;
use gpui_kit::assets::IconName;
use gpui_kit::component::tooltip::Tooltip;
use gpui_kit::component::{ActiveTheme, h_flex};
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App, Div, FontWeight, Hsla, SharedString, Window, div, px};

use super::around::Around;
use super::eye::Fold;
use super::who::Cast;
use super::words::{self, Said};
use crate::craft::shimmer;
use crate::fill;
use crate::ids;
use crate::pulse::in_time;
use crate::tokens::{Type, mix, motion, space, team};
use crate::widgets::{dot, inline_icon, mono};

const LEAST_LETTERS: usize = 14;
const LEAST_WORDS: usize = 2;
const LOOPS: [&str; 5] = ["for", "while", "until", "if", "["];
const META: f32 = 13.;

fn told(said: Said, cx: &App) -> Div {
    h_flex()
        .min_w_0()
        .gap(space::S1)
        .type_meta()
        .text_color(cx.theme().muted_foreground)
        .child(match said.code {
            Some(_) => div().flex_none().child(SharedString::from(said.text)),
            None => div()
                .min_w_0()
                .truncate()
                .child(SharedString::from(said.text)),
        })
        .children(said.code.map(|code| mono(code, cx).min_w_0().truncate()))
}

pub(super) fn doing(member: &Member, cast: &Cast, cx: &App) -> Div {
    told(words::now(member, cast), cx)
}

fn runs(member: &Member, around: &Around<'_>, cx: &App) -> bool {
    let is_now = member.doing().is_some_and(|(_, is_now)| is_now);
    let is_seen_live = !around.eye.is_a_film() && !cx.reduce_motion();
    is_now && is_seen_live && member.standing() == Standing::Works
}

fn without_the_way_there(command: &str) -> &str {
    let after = command
        .strip_prefix("cd ")
        .and_then(|it| it.split_once("&& "));
    after.map_or(command, |(_, rest)| rest.trim_start())
}

fn says_something(word: &str) -> bool {
    word.starts_with(|first: char| first.is_alphanumeric() || first == '.' || first == '/')
}

fn start_of(command: &str, room: f32, width: impl Fn(&str) -> f32) -> Option<String> {
    let words: Vec<&str> = command.split_whitespace().collect();
    if words.first().is_none_or(|first| LOOPS.contains(first)) {
        return None;
    }
    let told = |count: usize| words[..count].join(" ");
    let fits = (LEAST_WORDS..=words.len())
        .rev()
        .filter(|count| says_something(words[count - 1]));
    let mut fits = fits.map(told).filter(|start| width(start) <= room);
    fits.next()
}

fn in_room(said: &Said, room: f32, width: impl Fn(&str) -> f32) -> Option<String> {
    let whole = said
        .code
        .as_deref()
        .map_or(said.text.as_str(), without_the_way_there);
    if width(whole) <= room {
        return Some(whole.to_owned());
    }
    if said.code.is_some() && whole.contains(' ') {
        return start_of(whole, room, width);
    }
    let least: String = whole.chars().take(LEAST_LETTERS).collect();
    (width(&least) <= room).then(|| whole.to_owned())
}

pub(super) fn act(
    member: &Member,
    around: &Around<'_>,
    room: f32,
    window: &Window,
    cx: &App,
) -> Option<Div> {
    let theme = cx.theme();
    let said = match around.eye.folded(member) {
        Fold::Stands => words::last_act(member, around.cast)?,
        _ => words::now(member, around.cast),
    };
    let is_code = said.code.is_some();
    let face = match is_code {
        true => theme.mono_font_family.clone(),
        false => theme.font_family.clone(),
    };
    let shown = in_room(&said, room, |text| {
        width_of(text, META, face.clone(), FontWeight::NORMAL, window)
    })?;
    let base = theme.muted_foreground;
    let line = div()
        .flex_1()
        .min_w_0()
        .truncate()
        .type_meta()
        .text_color(base)
        .when(is_code, |line| line.font_family(face));
    let shown = SharedString::from(shown);
    if !runs(member, around, cx) {
        return Some(line.child(shown));
    }
    let bright = mix(base, theme.foreground, team::SHIMMERS);
    Some(line.child(in_time(motion::SHIMMER, move |at| {
        shimmer(shown, base, bright, at).into_any_element()
    })))
}

pub(super) fn width_of(
    text: &str,
    size: f32,
    face: SharedString,
    weight: FontWeight,
    window: &Window,
) -> f32 {
    let text = text.replace('\n', " ");
    let mut style = window.text_style();
    style.font_family = face;
    style.font_weight = weight;
    let run = style.to_run(text.len());
    let system = window.text_system();
    let line = system.shape_line(text.into(), px(size), &[run], None);
    f32::from(line.width())
}

pub(super) fn state(member: &Member, cx: &App) -> AnyElement {
    let theme = cx.theme();
    let standing = member.standing();
    let icon = |icon: IconName, ink: Hsla| inline_icon(icon).text_color(ink).into_any_element();
    let mark = match standing {
        Standing::Starts | Standing::Works => icon(IconName::LoaderCircle, theme.ring),
        Standing::Waits => icon(IconName::CircleDashed, fill::idle(cx)),
        Standing::AsksYou => dot(fill::waiting(cx)).into_any_element(),
        Standing::Done => icon(IconName::Check, theme.muted_foreground),
        Standing::Failed => icon(IconName::X, theme.danger),
        Standing::Stopped | Standing::Left => icon(IconName::Minus, fill::idle(cx)),
    };
    let told = SharedString::from(words::standing(member));
    h_flex()
        .id(ids::team_state(member.key()))
        .flex_none()
        .size(team::SLOT)
        .justify_center()
        .child(mark)
        .tooltip(move |window, cx| Tooltip::new(told.clone()).build(window, cx))
        .into_any_element()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn shown(text: &str, code: Option<&str>, letters: usize) -> Option<String> {
        let said = Said {
            text: text.to_owned(),
            code: code.map(str::to_owned),
        };
        in_room(&said, letters as f32, |text| text.chars().count() as f32)
    }

    #[test]
    fn a_command_is_told_by_as_many_of_its_first_words_as_fit() {
        let command = Some("python3 -m unittest tests.test_money");
        let at = |letters| shown("Running", command, letters);
        assert_eq!(at(36).as_deref(), command);
        assert_eq!(at(30).as_deref(), Some("python3 -m unittest"));
        assert_eq!(at(12), None, "two words that say nothing");
        assert_eq!(
            shown("Running", Some("flutter test test/sync"), 13).as_deref(),
            Some("flutter test")
        );
        assert_eq!(
            shown("Running", Some("cd /a/b && ls -la"), 9).as_deref(),
            Some("ls -la")
        );
        assert_eq!(shown("Running", Some("flutter test x"), 11), None);
    }

    #[test]
    fn a_name_of_a_file_or_a_sentence_needs_room_for_fourteen_letters() {
        let file = Some("receipt_upload.dart");
        assert_eq!(shown("Reading", file, 14).as_deref(), file);
        assert_eq!(shown("Reading", file, 13), None);
        assert_eq!(shown("Reading", Some("a.rs"), 4).as_deref(), Some("a.rs"));
        assert_eq!(shown("Waits for 3 agents", None, 10), None);
        assert!(shown("Waits for 3 agents", None, 15).is_some());
    }
}
