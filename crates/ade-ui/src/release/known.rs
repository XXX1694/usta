use ade_core::time;
use ade_release::{Offer, Release};
use gpui_kit::App;

use super::Heard;
use super::update::{Shared, Update};
use crate::{layout_memory, prefs};

const BETWEEN_LOOKS: i64 = 4 * 60 * 60;
const AFTER_A_RESTART: i64 = 10 * 60;

pub(super) fn known(cx: &App) -> Option<&Update> {
    Some(cx.try_global::<Shared>()?.0.read(cx))
}

pub(crate) fn here(cx: &App) -> Option<Release> {
    known(cx)?.here().cloned()
}

pub(crate) fn turns(cx: &App) -> bool {
    known(cx).is_some_and(Update::turns)
}

pub(super) fn is_due(is_a_start: bool, cx: &App) -> bool {
    let asked = layout_memory::current(cx).release_asked_at;
    let now = time::now().timestamp();
    let rests = if is_a_start {
        AFTER_A_RESTART
    } else {
        BETWEEN_LOOKS
    };
    let is_old = asked.is_none_or(|asked| !(0..rests).contains(&(now - asked)));
    prefs::read(cx).look_for_releases && is_old
}

pub(super) fn note(heard: &Heard, cx: &mut App) {
    if *heard == Heard::Nobody {
        return;
    }
    let now = time::now().timestamp();
    layout_memory::change(cx, |kept| {
        kept.release_asked_at = Some(now);
        if let Heard::Answer(answer) = heard {
            kept.release = Offer::tag_in(answer).or(kept.release.take());
            kept.release_notes = Offer::notes_in(answer);
            kept.release_headlines = Offer::headlines_in(answer);
        }
    });
}

pub(super) fn newer(cx: &App) -> Option<Release> {
    newer_than(known(cx)?.here()?, cx)
}

pub(super) fn newer_than(here: &Release, cx: &App) -> Option<Release> {
    let tag = layout_memory::current(cx).release?;
    let there = Release::tagged(&tag)?;
    (prefs::read(cx).look_for_releases && there.is_newer_than(here)).then_some(there)
}

pub(super) fn headline(cx: &App) -> Option<String> {
    let kept = layout_memory::current(cx).release_headlines;
    let said = |code: &str| {
        let mut all = kept.iter().filter_map(|line| line.split_once(' '));
        all.find(|(tongue, _)| *tongue == code)
            .map(|(_, words)| words.to_owned())
    };
    said(ade_words::tongue().code())
}

pub(super) fn is_shown(cx: &App) -> bool {
    let Some(own) = known(cx) else { return false };
    let is_offered = || newer(cx).is_some_and(|there| !own.is_kept_back(&there, cx));
    own.way().is_some() && (own.face().staged().is_some() || is_offered())
}

pub(super) fn shown_release(cx: &App) -> Option<Release> {
    let staged = known(cx)?.stage.staged();
    let staged = staged.map(|staged| staged.release.clone());
    staged.or_else(|| newer(cx))
}

pub(super) fn is_put_off(cx: &App) -> bool {
    let kept = layout_memory::current(cx);
    kept.release.is_some() && kept.release_later == kept.release
}
