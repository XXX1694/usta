mod edits;
mod told;
mod track;

use ade_bridge::broke::{Culprit, Finding};
use ade_core::{Checkpoint, SessionId, TaskSession, TraceEvent};
use ade_words as say;
use gpui_kit::assets::IconName;
use gpui_kit::component::button::Button;
use gpui_kit::component::tooltip::Tooltip;
use gpui_kit::component::{ActiveTheme, StyledExt, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App, Context, Div, Hsla, SharedString, TestSupportExt, Window, div};

use self::told::{Told, bases, brief, called, checks, found};
use self::track::{legend, track};
use super::SessionView;
use super::sheet::Sheet;
use crate::closed::Part;
use crate::cockpit::{Hunt, Hunted};
use crate::craft::clock;
use crate::emblem::emblem;
use crate::motion::{entering, now};
use crate::tokens::{Type, broke as token, press, size, space};
use crate::words::Words as _;
use crate::{fill, ids};

impl SessionView {
    pub(super) fn asks_when_it_broke(&self, cx: &mut Context<Self>) {
        let Some(session) = self.shown else { return };
        self.cockpit
            .update(cx, |cockpit, cx| cockpit.asks_when_it_broke(session, cx));
    }

    pub(super) fn when_it_broke(
        &mut self,
        session: &TaskSession,
        rests: bool,
        sheet: Sheet,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        let hunted = self.cockpit.read(cx).hunted(session.id).cloned()?;
        if !Part::Broke.is_open() || !(rests || hunted.is_on()) {
            return None;
        }
        if hunted.is_on() && !cx.reduce_motion() {
            self.keep_the_clock(cx);
        }
        let quiet = cx.theme().muted_foreground;
        let (icon, ink) = match &hunted.hunt {
            Hunt::Over(Finding::Broke(_)) => (IconName::X, cx.theme().danger),
            _ => (IconName::Search, quiet),
        };
        let named = say::broke::find_when();
        let first_line = match &hunted.hunt {
            Hunt::Over(_) => size::LIVING_LINE,
            Hunt::Offered | Hunt::Copies | Hunt::Runs { .. } => size::ROW,
        };
        let sign = emblem(ids::BROKE_SIGN.into(), icon, named, first_line.px(), ink);
        let (beside, inline) = sheet.placed(sign.into_any_element());
        self.lays_the_places(&hunted, window);
        let body = match &hunted.hunt {
            Hunt::Offered => offered(session.id, &hunted, cx),
            Hunt::Copies | Hunt::Runs { .. } => goes(self, session.id, &hunted, window, cx),
            Hunt::Over(finding) => over(self, session.id, &hunted, finding, window, cx),
        };
        let body = h_flex()
            .id(ids::BROKE)
            .w_full()
            .items_start()
            .gap(space::S2)
            .children(inline)
            .child(body.flex_1().min_w_0())
            .test_support();
        Some(sheet.row(beside, body).into_any_element())
    }

    fn goes_to_the_message(
        &mut self,
        session: SessionId,
        message: &Checkpoint,
        cx: &mut Context<Self>,
    ) {
        let led_to = self.cockpit.read(cx).message_of_a_point(session, message);
        if let Some(event) = led_to {
            self.arrive_at(event, message.taken_at, cx);
        }
    }

    pub(super) fn is_what_broke_it(&self, event: &TraceEvent, cx: &App) -> bool {
        let cockpit = self.cockpit.read(cx);
        let hunted = cockpit.hunted(event.session_id);
        let Some(Hunt::Over(Finding::Broke(found))) = hunted.map(|hunted| &hunted.hunt) else {
            return false;
        };
        match found.turns.as_slice() {
            [turn] => cockpit.message_of_a_point(event.session_id, &turn.message) == Some(event.id),
            _ => false,
        }
    }
}

const BETWEEN: &str = " · ";
fn row() -> Div {
    h_flex().w_full().min_h(size::ROW).gap(space::S2)
}

fn words(text: impl Into<SharedString>, ink: Hsla) -> Div {
    div()
        .min_w_0()
        .truncate()
        .type_meta()
        .text_color(ink)
        .child(text.into())
}

fn offered(session: SessionId, hunted: &Hunted, cx: &Context<SessionView>) -> Div {
    let theme = cx.theme();
    let about = say::broke::about_runs(called(&hunted.check), hunted.survey.about_runs);
    let took = hunted
        .took
        .map(|took| say::broke::last_run_took(clock(took)));
    let find = Button::new(ids::BROKE_FIND)
        .label(say::broke::find_when())
        .offered(theme.foreground, cx)
        .when_some(took, |button, took| button.tooltip(took))
        .on_click(cx.listener(move |view, _, _, cx| {
            view.cockpit
                .update(cx, |cockpit, cx| cockpit.begins_the_hunt(session, cx));
        }));
    let bases = bases(&hunted.survey.bases).map(|bases| {
        div()
            .id(ids::BROKE_BASES)
            .w_full()
            .py(space::S2)
            .type_meta()
            .text_color(theme.foreground)
            .child(SharedString::from(bases))
            .test_support()
    });
    v_flex()
        .child(row().child(find).child(words(about, fill::idle(cx))))
        .children(bases)
}

fn goes(
    view: &SessionView,
    session: SessionId,
    hunted: &Hunted,
    window: &Window,
    cx: &Context<SessionView>,
) -> Div {
    let theme = cx.theme();
    let (said, count) = match hunted.hunt {
        Hunt::Runs {
            at,
            run,
            about,
            since,
            ..
        } => {
            let spent = clock(now(cx).saturating_duration_since(since));
            let count = say::broke::run_of(run, about.max(run));
            let count = [count, spent].join(BETWEEN);
            (checks(&hunted.survey.states, at), Some(count))
        }
        _ => (say::broke::copies().to_owned(), None),
    };
    let stop = Button::new(ids::BROKE_STOP)
        .label(say::common::cancel())
        .word(theme.foreground, cx)
        .on_click(cx.listener(move |view, _, _, cx| {
            view.cockpit
                .update(cx, |cockpit, cx| cockpit.calls_the_hunt_off(session, cx));
        }));
    let has_places = !hunted.answers.is_empty() && !view.has_a_line(session, cx);
    let count = count.map(|count| words(count, fill::idle(cx)).flex_none().type_note());
    let way = h_flex()
        .w_full()
        .gap(space::S3)
        .pb(space::S3)
        .when(has_places, |way| {
            way.child(track(view, session, hunted, None, window, cx))
        })
        .children(count);
    v_flex()
        .child(
            row()
                .child(words(said, theme.foreground).flex_1())
                .child(stop),
        )
        .child(way)
}

fn over(
    view: &SessionView,
    session: SessionId,
    hunted: &Hunted,
    finding: &Finding,
    window: &Window,
    cx: &Context<SessionView>,
) -> Div {
    let theme = cx.theme();
    let Told {
        headline,
        beside,
        proof,
    } = found(finding);
    let headline = div()
        .id(ids::BROKE_HEADLINE)
        .w_full()
        .type_living()
        .font_medium()
        .child(SharedString::from(headline))
        .when_some(proof, |headline, proof| {
            let proof = SharedString::from(proof);
            headline.tooltip(move |window, cx| Tooltip::new(proof.clone()).build(window, cx))
        })
        .test_support();
    let beside = beside.into_iter().filter(|line| !line.is_empty());
    let beside = beside.map(|line| {
        div()
            .w_full()
            .type_meta()
            .text_color(theme.muted_foreground)
            .child(SharedString::from(line))
    });
    let has_places = !hunted.answers.is_empty() && !view.has_a_line(session, cx);
    let told = v_flex()
        .w_full()
        .gap(space::S2)
        .pb(space::S3)
        .child(headline)
        .when(has_places, |told| {
            let under = matches!(finding, Finding::Broke(_));
            let under = under.then(|| legend(hunted, cx).into_any_element());
            let room = under.is_some().then(|| div().flex_none().w(token::WORD));
            told.child(
                h_flex()
                    .w_full()
                    .child(track(view, session, hunted, under, window, cx))
                    .children(room),
            )
        })
        .children(beside)
        .child(answers(session, finding, cx));
    v_flex().child(entering(told, ids::BROKE_FOUND.into(), cx))
}

fn answers(session: SessionId, finding: &Finding, cx: &Context<SessionView>) -> Div {
    let theme = cx.theme();
    let close = Button::new(ids::BROKE_CLOSE)
        .label(say::common::close())
        .word(theme.muted_foreground, cx)
        .on_click(cx.listener(move |view, _, _, cx| {
            view.cockpit
                .update(cx, |cockpit, cx| cockpit.puts_the_finding_away(session, cx));
        }));
    let row = h_flex().w_full().flex_wrap().gap(space::S1);
    let Finding::Broke(culprit) = finding else {
        let again = Button::new(ids::BROKE_AGAIN)
            .label(say::broke::again())
            .word(theme.foreground, cx)
            .ml(-press::PAD)
            .on_click(cx.listener(move |view, _, _, cx| {
                view.cockpit
                    .update(cx, |cockpit, cx| cockpit.begins_the_hunt(session, cx));
            }));
        return row.child(again).child(close);
    };
    let back = back_to(culprit).map(|point| {
        Button::new(ids::BROKE_BACK)
            .label(say::broke::back_here())
            .offered(theme.foreground, cx)
            .on_click(cx.listener(move |view, _, window, cx| {
                super::back::open(&view.cockpit, session, &point, window, cx);
            }))
    });
    let (trees, note) = (culprit.trees.clone(), title_of(culprit));
    let edits = Button::new(ids::BROKE_EDITS)
        .label(say::broke::show_edits())
        .word(theme.foreground, cx)
        .on_click(cx.listener(move |view, _, window, cx| {
            edits::open(
                &view.cockpit,
                session,
                trees.clone(),
                note.clone(),
                window,
                cx,
            );
        }));
    row.children(back).child(edits).child(close)
}

fn title_of(culprit: &Culprit) -> String {
    let first = culprit.turns.first();
    say::broke::edits_after(brief(first.map_or("", |turn| &turn.message.note)))
}

fn back_to(culprit: &Culprit) -> Option<Checkpoint> {
    let point = culprit.back_to.as_ref()?;
    let note = match point.is_for_a_person() {
        true => point.note.clone(),
        false => {
            let first = culprit.turns.first()?;
            say::broke::after(brief(&first.message.note))
        }
    };
    Some(Checkpoint {
        note,
        ..point.clone()
    })
}
