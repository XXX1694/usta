use std::sync::Arc;

use ade_core::team::{Entry, Member, What};
use ade_core::timeline::file_name;
use ade_core::{EventId, Picture, RowLabel, Team, Word, WordKind};
use ade_words::{self as say, Crowd};
use chrono::{DateTime, Utc};
use gpui_kit::assets::IconName;
use gpui_kit::component::button::{Button, ButtonVariants};
use gpui_kit::component::tooltip::Tooltip;
use gpui_kit::component::{ActiveTheme, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{
    AnyElement, App, Context, Div, Hsla, Role as Aria, SharedString, TestSupportExt, div,
};

use super::TeamView;
use super::eye::Eye;
use super::fell::Fell;
use super::ring::{Mood, state};
use super::who::{Cast, mark};
use super::words::{self, cost, is_said, since};
use crate::crew::capitalized;
use crate::fill;
use crate::focus::Keyboard as _;
use crate::ids;
use crate::marks::tool_icon;
use crate::session::said;
use crate::tokens::{Type, radius, sheet, size, space, team};
use crate::widgets::{inline_icon, mono, section_label};
use crate::words::Words as _;

const MOST_STEPS: usize = 60;
const ANY_KIND: [&str; 3] = ["", "claude", "general-purpose"];

fn part(title: &'static str, cx: &App) -> Div {
    v_flex()
        .w_full()
        .pt(space::S5)
        .gap(space::S1)
        .child(section_label(title, cx))
}

fn step_line(entry: &Entry, picture: &Picture, cx: &App) -> Option<AnyElement> {
    let (icon, label, failed) = match &entry.what {
        What::Step(step) => {
            let label = match entry.until.is_none_or(|until| until > picture.at) {
                true => step.now.clone(),
                false => step.done.clone(),
            };
            (tool_icon(step.kind), label, step.failed)
        }
        What::Letter(letter) => (
            IconName::Mail,
            RowLabel {
                text: letter.line.clone(),
                ..RowLabel::default()
            },
            letter.delivery.is_lost(),
        ),
        _ => return None,
    };
    let tint: Hsla = match failed {
        true => cx.theme().danger,
        false => cx.theme().muted_foreground,
    };
    Some(
        h_flex()
            .w_full()
            .h(sheet::ENTRY)
            .gap(space::S2)
            .type_meta()
            .text_color(tint)
            .child(inline_icon(icon).text_color(tint))
            .child(match &label.code {
                Some(_) => div().flex_none().child(SharedString::from(label.text)),
                None => div()
                    .flex_1()
                    .min_w_0()
                    .truncate()
                    .child(SharedString::from(label.text)),
            })
            .children(
                label
                    .code
                    .map(|code| mono(code, cx).flex_1().min_w_0().truncate()),
            )
            .child(
                div()
                    .flex_none()
                    .type_note()
                    .text_color(fill::idle(cx))
                    .child(SharedString::from(since(picture, entry.from))),
            )
            .into_any_element(),
    )
}

fn steps_below(team: &Team, member: &Member, at: DateTime<Utc>) -> Vec<Arc<Entry>> {
    let told_above = words::step_now(member);
    let mut taken = team.steps_of(member.key(), at);
    taken.retain(|entry| Some(entry.id) != told_above);
    taken
}

impl TeamView {
    fn page_head(&self, member: &Member, cast: &Cast, eye: &Eye<'_>, cx: &Context<Self>) -> Div {
        let theme = cx.theme();
        let mood = Mood {
            turns: !eye.is_a_film(),
            ..Mood::default()
        };
        let key = member.key();
        let steps = (member.steps() > 0).then(|| say::crew::steps(member.steps()));
        let denied = (member.denied() > 0).then(|| say::crew::denied(member.denied()));
        let spent = (!member.is_main()).then(|| words::span(member.worked(eye.at)));
        let cost = member.toll().map(|toll| cost(toll.tokens));
        let is_known = !member.is_main() && !ANY_KIND.contains(&member.kind());
        let kind = is_known.then(|| capitalized(member.kind()));
        let (beside_a_given_name, under_the_sign) = match member.name() {
            Some(_) => (kind, None),
            None => (None, kind),
        };
        let standing = Some(words::standing(member).to_owned());
        let facts = [standing, beside_a_given_name, spent, steps, cost, denied];
        let facts: Vec<String> = facts.into_iter().flatten().collect();
        let task = Some(member.task()).filter(|task| !task.is_empty());
        v_flex()
            .w_full()
            .gap(space::S1)
            .child(
                h_flex()
                    .w_full()
                    .items_start()
                    .gap(space::S2)
                    .child(
                        div()
                            .id(ids::TEAM_KIND)
                            .flex_none()
                            .child(mark(member, size::TITLE_LINE.px(), cx))
                            .when_some(under_the_sign, |sign, kind| {
                                let kind = SharedString::from(kind);
                                sign.tooltip(move |window, cx| {
                                    Tooltip::new(kind.clone()).build(window, cx)
                                })
                            }),
                    )
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .type_title()
                            .child(SharedString::from(cast.name(key))),
                    )
                    .child(
                        h_flex()
                            .flex_none()
                            .h(size::TITLE_LINE)
                            .child(state(member, mood, cx)),
                    ),
            )
            .children(task.map(|task| {
                div()
                    .w_full()
                    .type_body()
                    .text_color(fill::soft(cx))
                    .child(SharedString::from(cast.near(task)))
            }))
            .child(
                div()
                    .w_full()
                    .truncate()
                    .type_meta()
                    .text_color(theme.muted_foreground)
                    .child(SharedString::from(facts.join(" · "))),
            )
            .when(member.is_open(), |head| {
                head.child(
                    div()
                        .w_full()
                        .type_meta()
                        .text_color(theme.muted_foreground)
                        .text_ellipsis()
                        .line_clamp(team::PLATE_LINES)
                        .child(SharedString::from(words::now(member, cast))),
                )
            })
    }

    fn files_of(
        &self,
        key: Option<EventId>,
        picture: &Picture,
        cast: &Cast,
        cx: &Context<Self>,
    ) -> Option<Div> {
        let rows: Vec<AnyElement> = picture
            .files_of(key)
            .map(|file| {
                let others = file.by.iter().filter(|by| **by != key);
                let others: Vec<String> = others.map(|by| cast.within(*by)).collect();
                let path = file.path.clone();
                let hover = fill::hover(cx);
                h_flex()
                    .id(ids::team_file(&file.path))
                    .w_full()
                    .h(size::ROW_SM)
                    .gap(space::S2)
                    .rounded(radius::MD)
                    .cursor_pointer()
                    .hover(move |row| row.bg(hover))
                    .role(Aria::Button)
                    .aria_label(file_name(&file.path).to_owned())
                    .keyboard_stop(cx)
                    .child(
                        mono(file_name(&file.path).to_owned(), cx)
                            .min_w_0()
                            .truncate(),
                    )
                    .when(!others.is_empty(), |row| {
                        row.child(
                            div()
                                .min_w_0()
                                .truncate()
                                .type_meta()
                                .text_color(cx.theme().muted_foreground)
                                .child(SharedString::from(say::team::also(
                                    others.join(", "),
                                    match others.len() {
                                        1 => Crowd::One,
                                        _ => Crowd::Several,
                                    },
                                ))),
                        )
                    })
                    .on_click(cx.listener(move |this, _, _, cx| this.show_file(&path, cx)))
                    .test_support()
                    .into_any_element()
            })
            .collect();
        (!rows.is_empty()).then(|| part(say::team::files(), cx).children(rows))
    }

    pub(super) fn page(
        &self,
        (team, key): (&Team, Option<EventId>),
        (picture, cast): (&Picture, &Cast),
        eye: &Eye<'_>,
        cx: &Context<Self>,
    ) -> Option<AnyElement> {
        let member = picture.who(key)?;
        let theme = cx.theme();
        let asked = key
            .and_then(|key| team.launch_of(key))
            .and_then(|launch| launch.prompt.clone());
        let report = member.report().map(|(id, text)| {
            part(say::team::report(), cx)
                .child(div().w_full().type_body().child(said(id, text, cx)))
        });
        let task = asked.map(|asked| {
            part(say::team::task(), cx).child(
                div()
                    .id(ids::TEAM_TASK)
                    .w_full()
                    .type_body()
                    .text_color(theme.muted_foreground)
                    .text_ellipsis()
                    .line_clamp(team::TASK_LINES)
                    .child(SharedString::from(asked)),
            )
        });
        let taken = steps_below(team, member, eye.at);
        let hidden = taken.len().saturating_sub(MOST_STEPS);
        let steps: Vec<AnyElement> = taken[hidden..]
            .iter()
            .filter_map(|entry| step_line(entry, picture, cx))
            .collect();
        let steps = (!steps.is_empty()).then(|| {
            part(say::team::steps(), cx)
                .when(hidden > 0, |list| {
                    list.child(
                        div()
                            .type_meta()
                            .text_color(fill::idle(cx))
                            .child(SharedString::from(say::team::earlier_steps(hidden))),
                    )
                })
                .children(steps)
        });
        let fell = Fell::of(member, picture, cast);
        let reported = member.report().map(|(id, _)| id);
        let is_on_the_page = |word: &Word| match word.kind {
            WordKind::Report => word.from.is(key) && reported == Some(word.id()),
            WordKind::Fault => {
                word.from.is(key) && member.fault().is_none_or(|why| why == word.line())
            }
            _ => false,
        };
        let own: Vec<&Word> = picture
            .words
            .iter()
            .filter(|word| word.is_by_or_to(key) && is_said(word, picture))
            .filter(|word| !is_on_the_page(word))
            .collect();
        let talk = (!own.is_empty()).then(|| {
            let rows = own.iter().enumerate();
            let rows = rows.map(|(place, word)| self.word_row(word, place, (picture, cast), cx));
            part(say::team::messages(), cx).child(v_flex().w_full().mx(-space::S2).children(rows))
        });
        let has_files = picture.files_of(key).next().is_some();
        let ink = theme.foreground;
        let ways = h_flex()
            .w_full()
            .pt(space::S3)
            .gap(space::S2)
            .children(fell.as_ref().and_then(|fell| self.asks_again(fell, cx)))
            .children(key.map(|key| {
                Button::new(ids::TEAM_IN_CHAT)
                    .label(say::team::in_the_chat())
                    .offered(ink, cx)
                    .on_click(cx.listener(move |this, _, _, cx| this.show_in_chat(key, cx)))
            }))
            .when(has_files, |ways| {
                ways.child(
                    Button::new(ids::TEAM_CHANGES)
                        .label(say::team::its_changes())
                        .offered(ink, cx)
                        .on_click(cx.listener(move |this, _, _, cx| this.show_changes(key, cx))),
                )
            });
        let back = Button::new(ids::TEAM_BACK)
            .ghost()
            .icon(IconName::ChevronLeft)
            .label(say::team::back())
            .ml(-space::S2)
            .on_click(cx.listener(|this, _, window, cx| {
                this.close_member(cx);
                window.focus(this.walk.focus(), cx);
            }));
        let page = v_flex()
            .id(ids::TEAM_PAGE)
            .size_full()
            .overflow_y_scroll()
            .track_scroll(&self.page)
            .child(
                v_flex()
                    .flex_none()
                    .w_full()
                    .px(space::S2)
                    .pb(space::S6)
                    .child(h_flex().h(size::SUBBAR).child(back))
                    .child(self.page_head(member, cast, eye, cx))
                    .children(fell.as_ref().map(|fell| self.fell(fell, cx)))
                    .child(ways)
                    .children(report)
                    .children(self.files_of(key, picture, cast, cx))
                    .children(task)
                    .children(steps)
                    .children(talk),
            )
            .test_support();
        Some(page.into_any_element())
    }
}

#[cfg(test)]
mod tests {
    use ade_core::{BusEvent, Scene, Teams};

    use super::*;

    #[test]
    fn the_step_at_work_stands_above_and_not_among_the_steps() {
        let staged = Scene::Team.set();
        let own = staged.events.iter().filter_map(|event| match event {
            BusEvent::Trace(trace) if Some(trace.session_id) == staged.shown => Some(&**trace),
            _ => None,
        });
        let teams = Teams::from_events(own);
        let (team, at) = (teams.latest().unwrap(), Scene::held_at());
        let picture = team.picture(at);
        let mut at_work = 0;
        for member in &picture.members {
            let Some(now) = words::step_now(member) else {
                continue;
            };
            at_work += 1;
            let all = team.steps_of(member.key(), at);
            let below = steps_below(team, member, at);
            assert!(all.iter().any(|entry| entry.id == now));
            assert!(below.iter().all(|entry| entry.id != now));
            assert_eq!(below.len() + 1, all.len());
        }
        assert!(at_work > 0);
    }
}
