mod after;
mod groups;
mod row;
mod sign;

pub(super) use row::row;
pub(super) use sign::{explained, sign};

use std::time::Instant;

use ade_core::{Checkpoint, Foreseen, GoBack, Moment, SessionId};
use ade_words as say;
use gpui_kit::component::button::Button;
use gpui_kit::component::dialog::DialogEntrance;
use gpui_kit::component::tooltip::Tooltip;
use gpui_kit::component::{ActiveTheme, WindowExt as _, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{
    AnyElement, App, Context, Div, Entity, FocusHandle, Pixels, ScrollHandle, SharedString, Task,
    TestSupportExt, Window, div,
};

use self::groups::{Group, group};
use crate::cockpit::{Cockpit, hour};
use crate::commits::cut_below;
use crate::folio::parted;
use crate::ids;
use crate::text_size::within;
use crate::theme::layout;
use crate::tokens::{Type, press, radius, size, space, waits};
use crate::words::Words as _;

const MOST_OF_A_NOTE: usize = 60;
const MOST_DEEDS: usize = 5;

enum Sight {
    Comparing(Instant),
    Seen(Foreseen),
    Failed,
}

struct Back {
    cockpit: Entity<Cockpit>,
    session: SessionId,
    point: Checkpoint,
    sight: Sight,
    changed_at: Option<Instant>,
    unfolded: Vec<Group>,
    yes: FocusHandle,
    scroll: ScrollHandle,
    _looks: Task<()>,
    _watches: Task<()>,
}

pub(crate) fn open(
    cockpit: &Entity<Cockpit>,
    session: SessionId,
    point: &Checkpoint,
    window: &mut Window,
    cx: &mut App,
) {
    if window.has_active_dialog(cx) {
        return;
    }
    let view = cx.new(|cx| Back::new(cockpit.clone(), session, point.clone(), cx));
    let first = view.read(cx).yes.clone();
    window.open_dialog(cx, move |dialog, window, cx| {
        let confirmed = view.clone();
        let answers = view.update(cx, |back, cx| back.answers(cx).into_any_element());
        dialog
            .entrance(DialogEntrance::Fade)
            .rounded(radius::LG)
            .bg(cx.theme().popover)
            .px(space::S6)
            .py(space::S5)
            .w(within(layout::BACK_WIDTH, window))
            .close_button(false)
            .on_ok(move |_, window, cx| {
                confirmed.update(cx, |back, cx| back.takes_the_main_answer(window, cx));
                false
            })
            .child(view.clone())
            .footer(answers)
    });
    first.focus(window, cx);
}

fn alone(word: AnyElement) -> Div {
    h_flex().w_full().ml(-press::PAD).child(word)
}

impl Back {
    fn new(
        cockpit: Entity<Cockpit>,
        session: SessionId,
        point: Checkpoint,
        cx: &mut Context<Self>,
    ) -> Self {
        let watches = cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor()
                    .timer(waits::RETURN_LOOKS_AT_WORK)
                    .await;
                if this.update(cx, |_, cx| cx.notify()).is_err() {
                    return;
                }
            }
        });
        let mut back = Self {
            cockpit,
            session,
            point,
            sight: Sight::Comparing(Instant::now()),
            changed_at: None,
            unfolded: Vec::new(),
            yes: cx.focus_handle(),
            scroll: ScrollHandle::new(),
            _looks: Task::ready(()),
            _watches: watches,
        };
        back.looks(cx);
        back
    }

    fn looks(&mut self, cx: &mut Context<Self>) {
        let (session, point) = (self.session, self.point.id.clone());
        let foreseen = self
            .cockpit
            .update(cx, |cockpit, cx| cockpit.foresees(session, &point, cx));
        self._looks = cx.spawn(async move |this, cx| {
            let foreseen = foreseen.await;
            this.update(cx, |this, cx| {
                this.sight = foreseen.map_or(Sight::Failed, Sight::Seen);
                cx.notify();
            })
            .ok();
        });
    }

    fn takes_the_main_answer(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Sight::Seen(seen) = &self.sight else {
            return;
        };
        if !seen.is_nothing() && !seen.is_only_mine() {
            let keeps_mine = !seen.mine.is_empty();
            self.goes(keeps_mine, window, cx);
        }
    }

    fn goes(&mut self, keeps_mine: bool, window: &mut Window, cx: &mut Context<Self>) {
        let Sight::Seen(seen) = &self.sight else {
            return;
        };
        if self.has_to_settle() || self.cockpit.read(cx).somebody_works_beside(self.session) {
            return;
        }
        let leave = match keeps_mine {
            true => seen.mine.iter().map(|mine| mine.path.clone()).collect(),
            false => Vec::new(),
        };
        let wanted = GoBack {
            session_id: self.session,
            checkpoint: self.point.id.clone(),
            seen: Some(seen.seen.clone()),
            leave,
        };
        let (session, point) = (self.session, self.point.id.clone());
        let again = self
            .cockpit
            .update(cx, |cockpit, cx| cockpit.foresees(session, &point, cx));
        self._looks = cx.spawn_in(window, async move |this, cx| {
            let again = again.await;
            this.update_in(cx, |this, window, cx| {
                match again {
                    Ok(again) if Some(&again.seen) != wanted.seen.as_ref() => {
                        this.sight = Sight::Seen(again);
                        this.changed_at = Some(Instant::now());
                    }
                    Ok(_) => {
                        this.cockpit
                            .update(cx, |cockpit, cx| cockpit.goes_back(wanted, cx));
                        window.close_dialog(cx);
                    }
                    Err(_) => this.sight = Sight::Failed,
                }
                cx.notify();
            })
            .ok();
        });
    }

    fn has_to_settle(&self) -> bool {
        let settles = |at: Instant| at.elapsed() < waits::RETURN_SETTLES;
        self.changed_at.is_some_and(settles)
    }

    fn unfolds(&mut self, group: Group, cx: &mut Context<Self>) {
        self.unfolded.push(group);
        cx.notify();
    }

    fn head(&self, cx: &Context<Self>) -> impl IntoElement + use<> {
        let at = hour(self.point.taken_at);
        let note = match self.point.moment {
            Moment::Saved => say::back::before_the_return(),
            _ => self.point.note.as_str(),
        };
        let mut said: String = note.chars().take(MOST_OF_A_NOTE).collect();
        if said.len() < note.len() {
            said.push('…');
        }
        let is_over = matches!(&self.sight, Sight::Seen(seen) if seen.is_nothing());
        let title = match is_over {
            true => say::back::nothing_changed(at),
            false => say::back::go_back_to(at),
        };
        v_flex().child(div().type_title().child(title)).child(
            div()
                .type_note()
                .truncate()
                .text_color(cx.theme().muted_foreground)
                .child(SharedString::from(said)),
        )
    }

    fn told(&self, seen: &Foreseen, cx: &Context<Self>) -> impl IntoElement + use<> {
        let theme = cx.theme();
        let deeds = self.cockpit.read(cx);
        let deeds = deeds.deeds_since(self.session, self.point.taken_at);
        let named = deeds.iter().take(MOST_DEEDS).copied().collect::<Vec<_>>();
        let named = named.join(", ");
        let deeds = match deeds.len() {
            0 => None,
            all if all > MOST_DEEDS => Some(say::back::and_more(named, all - MOST_DEEDS)),
            _ => Some(named),
        };
        let deeds = deeds.map(say::back::since_then);
        let (more, unknown) = match seen.knows_mine {
            true => (Some(say::back::counts_as_his()), None),
            false => (None, Some(say::back::nobody_knows())),
        };
        let more: Vec<String> = deeds.into_iter().chain(more.map(str::to_owned)).collect();
        let more = SharedString::from(more.join(" "));
        v_flex()
            .pt(space::S4)
            .border_t_1()
            .border_color(theme.border)
            .type_meta()
            .child(
                div()
                    .id(ids::BACK_TOLD)
                    .child(say::back::only_files())
                    .when(!more.is_empty(), |line| {
                        line.tooltip(move |window, cx| Tooltip::new(more.clone()).build(window, cx))
                    })
                    .test_support(),
            )
            .children(unknown)
            .child(
                div()
                    .text_color(theme.muted_foreground)
                    .child(say::back::conversation_stays()),
            )
    }

    fn answers(&self, cx: &Context<Self>) -> impl IntoElement + use<> {
        let ink = cx.theme().foreground;
        let cancel = |label: &'static str| {
            Button::new(ids::BACK_CANCEL)
                .label(label)
                .word(ink, cx)
                .on_click(|_, window, cx| window.close_dialog(cx))
                .into_any_element()
        };
        let Sight::Seen(seen) = &self.sight else {
            return alone(cancel(say::back::cancel()));
        };
        if seen.is_nothing() {
            return alone(cancel(say::back::close()));
        }
        let works = self.cockpit.read(cx).somebody_works_beside(self.session);
        let waits = works || self.has_to_settle();
        let main = |label: &'static str| Button::new(ids::BACK_YES).label(label);
        if waits {
            let label = match works {
                true => say::back::stop_first(),
                false => say::back::go_back(),
            };
            let rests = main(label).at_rest(cx).px(press::PAD);
            return parted(rests, Some(cancel(say::back::cancel())));
        }
        let only_mine = seen.is_only_mine();
        let all = Button::new(ids::BACK_WITH_MINE)
            .label(match only_mine {
                true => say::back::mine_alone(),
                false => say::back::with_mine(),
            })
            .when(only_mine, |all| all.ml(-press::PAD))
            .tooltip(say::back::with_mine_hint())
            .word(ink, cx)
            .on_click(cx.listener(|this, _, window, cx| this.goes(false, window, cx)));
        let has_mine = !seen.mine.is_empty();
        let answers = h_flex().gap(space::S1);
        let answers = match has_mine {
            true if only_mine => answers.child(all),
            _ => {
                let label = match has_mine {
                    true => say::back::keep_mine(),
                    false => say::back::go_back(),
                };
                let yes = main(label)
                    .track_focus(&self.yes)
                    .commit(false, cx)
                    .on_click(cx.listener(move |this, _, window, cx| {
                        this.goes(has_mine, window, cx);
                    }));
                answers.child(yes).children(has_mine.then_some(all))
            }
        };
        parted(answers, Some(cancel(say::back::cancel())))
    }

    fn listed(
        &self,
        groups: impl Iterator<Item = impl IntoElement>,
        around: Pixels,
        window: &Window,
        cx: &Context<Self>,
    ) -> Div {
        let room = window.viewport_size().height - around;
        let most = room
            .min(layout::BACK_LIST_HEIGHT.px())
            .max(size::ROW_XL.px());
        let below = self.scroll.max_offset().y + self.scroll.offset().y;
        let is_cut = (below > Pixels::ZERO).then(|| cut_below(cx));
        div()
            .relative()
            .w_full()
            .child(
                v_flex()
                    .id(ids::BACK_LIST)
                    .w_full()
                    .max_h(most)
                    .overflow_y_scroll()
                    .track_scroll(&self.scroll)
                    .gap(space::S4)
                    .children(groups)
                    .test_support(),
            )
            .children(is_cut)
    }

    fn body(&self, window: &Window, cx: &Context<Self>) -> Option<AnyElement> {
        let quiet = |words: SharedString| {
            div()
                .type_body()
                .text_color(cx.theme().muted_foreground)
                .child(words)
                .into_any_element()
        };
        let seen = match &self.sight {
            Sight::Comparing(began) if began.elapsed() < waits::RETURN_SETTLES => {
                return Some(quiet(SharedString::default()));
            }
            Sight::Comparing(_) => return Some(quiet(say::back::comparing().into())),
            Sight::Failed => return Some(quiet(say::back::could_not_compare().into())),
            Sight::Seen(seen) if seen.is_nothing() => return None,
            Sight::Seen(seen) => seen,
        };
        let at = hour(self.point.taken_at);
        let drawn = |kind: Group| group(kind, seen, &at, self.unfolded.contains(&kind), cx);
        let groups = Group::SCROLLED.into_iter().filter_map(drawn);
        let stays = drawn(Group::Stay).map(|stays| {
            div()
                .id(ids::BACK_STAYS)
                .w_full()
                .max_h(layout::BACK_STAYS_HEIGHT)
                .overflow_y_scroll()
                .child(stays)
        });
        let around = match seen.stay.is_empty() {
            true => layout::BACK_AROUND_THE_LIST.px(),
            false => layout::BACK_AROUND_THE_LIST + layout::BACK_STAYS_HEIGHT.px(),
        };
        let news = self.changed_at.map(|_| {
            div()
                .id(ids::BACK_CHANGED)
                .type_body()
                .child(say::back::look_again())
                .test_support()
        });
        let body = v_flex()
            .w_full()
            .gap(space::S4)
            .children(news)
            .child(self.listed(groups, around, window, cx))
            .children(stays)
            .child(self.told(seen, cx));
        Some(body.into_any_element())
    }
}

impl Render for Back {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        v_flex()
            .id(ids::BACK)
            .w_full()
            .gap(space::S5)
            .child(self.head(cx))
            .children(self.body(window, cx))
            .test_support()
    }
}
