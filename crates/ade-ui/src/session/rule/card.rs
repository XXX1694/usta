use std::path::Path;

use ade_core::EventId;
use ade_project::knowledge::{Meets, NewRule, Spot};
use ade_words as say;
use gpui_kit::assets::IconName;
use gpui_kit::base::TestTextExt as _;
use gpui_kit::component::button::Button;
use gpui_kit::component::input::Escape;
use gpui_kit::component::tooltip::Tooltip;
use gpui_kit::component::{ActiveTheme, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App, Context, Div, SharedString, TestSupportExt, Window, div};

use super::form::Form;
use super::sight::sought;
use crate::cockpit::{RuleCard, RuleFile, RuleStands};
use crate::emblem::emblem;
use crate::folio::{blank, labelled, lines};
use crate::ids;
use crate::motion::Reveal;
use crate::session::SessionView;
use crate::session::sheet::Sheet;
use crate::tokens::{Type, press, sheet, space};
use crate::words::Words as _;

const LONGEST_LINE: usize = 90;
const LINES_OF_A_KEPT_RULE: usize = 2;

fn short(text: &str) -> String {
    match text.chars().count() > LONGEST_LINE {
        true => text.chars().take(LONGEST_LINE - 1).chain(['…']).collect(),
        false => text.to_owned(),
    }
}

fn quiet(words: impl Into<SharedString>, cx: &App) -> Div {
    div()
        .w_full()
        .type_meta()
        .text_color(cx.theme().muted_foreground)
        .child(words.into())
}

fn place_of(spot: &Spot) -> String {
    format!("{}:{}", spot.name, spot.line)
}

fn told_of(meets: &Meets) -> Option<String> {
    let said = |spot: &Spot| (place_of(spot), short(&spot.text));
    match meets {
        Meets::Nothing => None,
        Meets::TheSame(spot) => {
            let (place, line) = said(spot);
            Some(say::rule::stands_already(place, line))
        }
        Meets::Against(clash) => {
            let (place, line) = said(clash.spots.first()?);
            Some(say::rule::quarrels_with(place, line))
        }
    }
}

fn old_one(meets: &Meets) -> Option<(&'static str, RuleFile)> {
    let (label, spot) = match meets {
        Meets::Nothing => return None,
        Meets::TheSame(spot) => (say::rule::open_the_old(), spot),
        Meets::Against(clash) => (say::rule::change_the_old(), clash.spots.first()?),
    };
    let (file, line) = (spot.file.clone(), spot.line);
    Some((label, RuleFile { file, line }))
}

fn files_of(rule: &NewRule) -> String {
    match rule.paths.is_empty() {
        true => say::rule::for_every_file().to_owned(),
        false => say::rule::only_for(rule.paths.join(", ")),
    }
}

fn why(card: &RuleCard) -> String {
    let asked = match card.said.len() {
        0 => None,
        2 => Some(say::rule::asked_twice().to_owned()),
        times => Some(say::rule::asked_often(times)),
    };
    let files = match (card.rule.paths.is_empty(), asked.is_some()) {
        (true, true) => None,
        (true, false) => Some(say::rule::for_every_file().to_owned()),
        (false, _) => Some(card.rule.paths.join(", ")),
    };
    let told: Vec<String> = asked.into_iter().chain(files).collect();
    told.join(" · ")
}

fn whole_why(card: &RuleCard) -> String {
    let said = card.said.iter().map(|words| format!("“{}”", short(words)));
    let told: Vec<String> = said.chain([files_of(&card.rule)]).collect();
    told.join("\n")
}

fn hinted(line: Div, id: &'static str, hint: String) -> impl IntoElement {
    let hint = SharedString::from(hint);
    line.id(id)
        .tooltip(move |window, cx| Tooltip::new(hint.clone()).build(window, cx))
        .test_support()
}

fn written(card: &RuleCard, cx: &App) -> Div {
    let text = div()
        .w_full()
        .type_living()
        .text_color(cx.theme().foreground)
        .child(SharedString::from(card.rule.text.clone()));
    v_flex().w_full().gap(space::S1).child(text).child(hinted(
        quiet(why(card), cx),
        ids::RULE_WHY,
        whole_why(card),
    ))
}

fn fields(form: &Form, cx: &App) -> Div {
    let label = say::rule::text_of_the_rule();
    let files = say::rule::its_files();
    v_flex()
        .w_full()
        .gap(space::S3)
        .child(lines(ids::RULE_TEXT, &form.text, label))
        .child(labelled(
            files,
            blank(ids::RULE_FILES, &form.files).named(files).code(),
            cx,
        ))
}

struct Acts<'a> {
    key: EventId,
    card: &'a RuleCard,
    is_edited: bool,
}

impl Acts<'_> {
    fn save(&self, leads: bool, cx: &Context<SessionView>) -> Button {
        let key = self.key;
        let ink = cx.theme().foreground;
        let label = match self.is_edited {
            true => say::common::save(),
            false => say::rule::save_the_rule(),
        };
        let button = Button::new(ids::RULE_SAVE).label(label);
        let button = match leads {
            true => button.offered(ink, cx),
            false => button.word(ink, cx),
        };
        button.on_click(cx.listener(move |view, _, _, cx| {
            view.saves_the_rule(key, cx);
        }))
    }

    fn open(&self, label: &'static str, file: RuleFile, cx: &Context<SessionView>) -> Button {
        let key = self.key;
        Button::new(ids::RULE_OPEN)
            .label(label)
            .on_click(cx.listener(move |view, _, _, cx| {
                view.opens_the_file_of_a_rule(key, file.clone(), cx);
            }))
    }

    fn no(&self, cx: &Context<SessionView>) -> Button {
        let key = self.key;
        let label = match self.card.is_offered && !self.is_edited {
            true => say::rule::no(),
            false => say::common::cancel(),
        };
        Button::new(ids::RULE_NO)
            .label(label)
            .word(cx.theme().foreground, cx)
            .on_click(cx.listener(move |view, _, window, cx| {
                view.says_no_to_the_rule(key, window, cx);
            }))
    }

    fn row(&self, cx: &Context<SessionView>) -> Div {
        let (key, ink) = (self.key, cx.theme().foreground);
        let meets = match &self.card.stands {
            RuleStands::Open(meets) => meets,
            _ => &Meets::Nothing,
        };
        let old = old_one(meets);
        let leads = old.is_none();
        let old = old.map(|(label, file)| self.open(label, file, cx).offered(ink, cx));
        let may_save = !matches!(meets, Meets::TheSame(_)) || self.is_edited;
        let edit = (!self.is_edited).then(|| {
            Button::new(ids::RULE_EDIT)
                .label(say::rule::edit())
                .word(ink, cx)
                .on_click(cx.listener(move |view, _, window, cx| {
                    view.edits_the_rule(key, window, cx);
                }))
        });
        h_flex()
            .flex_wrap()
            .gap(space::S1)
            .children(old)
            .when(may_save, |row| row.child(self.save(leads, cx)))
            .children(edit)
            .child(self.no(cx))
    }
}

fn kept(key: EventId, card: &RuleCard, file: &Path, cx: &Context<SessionView>) -> Div {
    let (ink, soft) = (cx.theme().foreground, cx.theme().muted_foreground);
    let file = RuleFile {
        file: file.to_path_buf(),
        line: 1,
    };
    let open = Button::new(ids::RULE_OPEN)
        .label(say::rule::open())
        .word(ink, cx)
        .flex_none()
        .on_click(cx.listener(move |view, _, _, cx| {
            view.opens_the_file_of_a_rule(key, file.clone(), cx);
        }));
    let delete = Button::new(ids::RULE_DELETE)
        .label(say::knowledge::delete())
        .word(soft, cx)
        .flex_none()
        .on_click(cx.listener(move |view, _, _, cx| {
            view.cockpit
                .update(cx, |cockpit, cx| cockpit.deletes_the_rule(key, cx));
        }));
    let told = SharedString::from(say::rule::kept(&card.rule.text));
    let saved = div()
        .w_full()
        .line_clamp(LINES_OF_A_KEPT_RULE)
        .type_body()
        .text_color(soft)
        .child(told.clone())
        .test_text(told);
    let saved = div().w_full().child(saved);
    v_flex()
        .w_full()
        .gap(space::S1)
        .child(hinted(saved, ids::RULE_KEPT, card.rule.text.clone()))
        .child(quiet(say::rule::who_reads_it(), cx))
        .child(
            h_flex()
                .ml(-press::PAD)
                .gap(space::S1)
                .child(open)
                .child(delete),
        )
}

fn name_of(card: &RuleCard) -> &'static str {
    match card.is_offered {
        true => say::rule::looks_like_a_rule(),
        false => say::rule::a_rule_of_the_project(),
    }
}

fn asks(
    key: EventId,
    card: &RuleCard,
    form: Option<&Form>,
    strangers: Option<String>,
    cx: &Context<SessionView>,
) -> Div {
    let title = form.map(|_| quiet(say::rule::a_rule_of_the_project(), cx));
    let told = match &card.stands {
        RuleStands::Open(meets) => told_of(meets),
        _ => None,
    };
    let failed = match (form.and_then(|form| form.fault.as_ref()), &card.stands) {
        (Some(fault), _) | (None, RuleStands::Failed(fault)) => Some(fault.clone()),
        _ => None,
    };
    let failed = failed.map(|why| {
        let why = quiet(why, cx).text_color(cx.theme().danger);
        why.id(ids::RULE_FAILED).test_support()
    });
    let strangers = strangers.map(|told| {
        let told = quiet(told, cx);
        told.id(ids::RULE_STRANGERS).test_support()
    });
    let told = told.map(|told| {
        let told = quiet(told, cx).text_color(cx.theme().foreground);
        told.id(ids::RULE_MEETS).test_support()
    });
    let acts = Acts {
        key,
        card,
        is_edited: form.is_some(),
    };
    v_flex()
        .w_full()
        .gap(space::S3)
        .children(title)
        .child(match form {
            Some(form) => fields(form, cx),
            None => written(card, cx),
        })
        .children(strangers)
        .children(told)
        .children(failed)
        .child(acts.row(cx))
}

fn strangers_near(view: &SessionView, card: &RuleCard, cx: &App) -> Option<String> {
    let state = view.cockpit.read(cx).state();
    let strangers = state.session(card.session)?.strangers.as_ref()?;
    (card.is_offered && strangers.are_watched()).then(|| strangers.said())
}

fn body(
    view: &SessionView,
    key: EventId,
    page: Sheet,
    window: &Window,
    cx: &Context<SessionView>,
) -> Option<AnyElement> {
    let card = view.cockpit.read(cx).rule_card(key)?;
    let since = view.folds.since(view.fold_of_a_rule(key));
    let id = ids::rule_card(key);
    let reveal = Reveal::new(&id, card.is_shown(), since, window, cx);
    if !reveal.shown() {
        return None;
    }
    let form = view.rules.form_of(key);
    let told = match &card.stands {
        RuleStands::Kept(file) => kept(key, card, file, cx),
        _ => asks(key, card, form, strangers_near(view, card, cx), cx),
    };
    let told = v_flex()
        .id(id)
        .w_full()
        .pb(space::S1)
        .on_action(cx.listener(move |view, _: &Escape, window, cx| {
            view.leaves_the_form(key, window, cx);
        }))
        .child(told)
        .test_support();
    let sign = emblem(
        ids::rule_mark(key),
        IconName::Scale,
        name_of(card),
        sheet::ENTRY.px(),
        cx.theme().muted_foreground,
    );
    let sign = sign.into_any_element();
    let told = div()
        .relative()
        .w_full()
        .child(reveal.wrap(told))
        .children(sought(view, key, cx));
    Some(page.row(Some(sign), told).into_any_element())
}

pub(in crate::session) fn offered(
    view: &SessionView,
    key: EventId,
    page: Sheet,
    window: &Window,
    cx: &Context<SessionView>,
) -> AnyElement {
    let body = body(view, key, page, window, cx);
    body.unwrap_or_else(|| div().into_any_element())
}

pub(in crate::session) fn under(
    view: &SessionView,
    message: EventId,
    window: &Window,
    cx: &Context<SessionView>,
) -> Option<AnyElement> {
    let body = body(view, message, view.sheet(), window, cx)?;
    Some(div().w_full().pt(space::S4).child(body).into_any_element())
}
