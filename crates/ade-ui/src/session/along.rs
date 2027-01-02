use ade_core::{SessionId, TaskSession};
use ade_git::{LeftOut, WhyLeftOut};
use ade_words as say;
use gpui_kit::assets::IconName;
use gpui_kit::component::ActiveTheme;
use gpui_kit::component::button::Button;
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, Context};

use super::SessionView;
use super::notice::{Face, face};
use super::sheet::Sheet;
use crate::cockpit::Along;
use crate::format::disk;
use crate::ids;
use crate::tokens::press;
use crate::trouble::Told;
use crate::words::Words as _;

const ENV: &str = ".env";
const NAMED: usize = 4;

pub(crate) fn named(names: &[String]) -> String {
    let shown = names.iter().take(NAMED).map(String::as_str);
    let shown: Vec<&str> = shown.collect();
    let more = if names.len() > NAMED { "…" } else { "" };
    format!("{}{more}", shown.join(", "))
}

fn left_out(left: &LeftOut) -> String {
    let name = &left.path;
    match left.why {
        WhyLeftOut::TooBig => say::along::too_big(name, disk(left.bytes)),
        WhyLeftOut::LeadsOut => say::along::leads_out(name),
        WhyLeftOut::Changed => say::along::changed_here(name),
        WhyLeftOut::Stands | WhyLeftOut::Shown | WhyLeftOut::Refused => {
            say::along::could_not_come(name)
        }
    }
}

fn told(along: &Along) -> Told {
    let sentences = |left: &[LeftOut]| left.iter().map(left_out).collect::<Vec<_>>().join(" ");
    match along {
        Along::Asks(names) | Along::Brings(names) => {
            let first = names.iter().find(|name| *name == ENV).or(names.first());
            let first = first.map(String::as_str).unwrap_or(ENV);
            Told::new(
                say::along::no_file_here(first),
                say::along::git_ignores_it(named(names)),
            )
        }
        Along::Here(left) => {
            let kept = say::along::commit_the_list();
            let advice = format!("{kept} {}", sentences(left));
            Told::new(say::along::they_are_here(), advice.trim_end())
        }
        Along::Stayed(left) => Told::new(say::along::some_stayed(), sentences(left)),
    }
}

impl SessionView {
    pub(super) fn along(
        &self,
        session: &TaskSession,
        sheet: Sheet,
        cx: &Context<Self>,
    ) -> Option<AnyElement> {
        let along = self.cockpit.read(cx).along(session.id)?;
        let drawn = Face {
            told: told(along),
            sign: IconName::FileLock,
            waits: false,
            answers: self.answers_about(along, session.id, cx),
            starts_with_a_word: matches!(along, Along::Here(_) | Along::Stayed(_)),
            raw: None,
            command: None,
            to_copy: None,
        };
        Some(face(drawn, sheet, cx))
    }

    fn answers_about(&self, along: &Along, id: SessionId, cx: &Context<Self>) -> Vec<AnyElement> {
        let ink = cx.theme().foreground;
        let bring = Button::new(ids::SESSION_ALONG_MAIN).label(say::along::bring_them());
        match along {
            Along::Asks(_) => {
                let bring =
                    bring
                        .offered(ink, cx)
                        .on_click(cx.listener(move |view, _, window, cx| {
                            view.cockpit.update(cx, |cockpit, cx| {
                                cockpit.brings_them_along(id, window, cx);
                            });
                        }));
                let refuse = Button::new(ids::SESSION_ALONG_ALSO)
                    .label(say::along::not_needed())
                    .word(ink, cx)
                    .on_click(cx.listener(move |view, _, _, cx| {
                        view.cockpit
                            .update(cx, |cockpit, cx| cockpit.needs_no_files(id, cx));
                    }));
                vec![bring.into_any_element(), refuse.into_any_element()]
            }
            Along::Brings(_) => {
                vec![bring.at_rest(cx).px(press::PAD).into_any_element()]
            }
            Along::Here(_) | Along::Stayed(_) => {
                let fine = Button::new(ids::SESSION_ALONG_MAIN)
                    .label(say::along::understood())
                    .word(ink, cx)
                    .on_click(cx.listener(move |view, _, _, cx| {
                        view.cockpit
                            .update(cx, |cockpit, cx| cockpit.closes_along(id, cx));
                    }));
                vec![fine.into_any_element()]
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn left(path: &str, bytes: u64, why: WhyLeftOut) -> LeftOut {
        LeftOut {
            path: path.to_owned(),
            bytes,
            why,
        }
    }

    #[test]
    fn the_window_names_files_and_never_what_is_in_them() {
        let names = ["config/a.key", ".env", ".env.local"].map(str::to_owned);
        let asks = told(&Along::Asks(names.to_vec()));
        assert_eq!(asks.headline, "This worktree has no .env");
        assert!(
            asks.advice
                .contains("in the project: config/a.key, .env, .env.local. Usta can")
        );
        let many: Vec<String> = (0..6).map(|at| format!("{at}.key")).collect();
        assert_eq!(named(&many), "0.key, 1.key, 2.key, 3.key…");
    }

    #[test]
    fn a_file_that_did_not_come_says_why() {
        let here = told(&Along::Here(Vec::new()));
        assert_eq!(here.advice, "Commit .worktreeinclude to keep it.");
        let stayed = told(&Along::Stayed(vec![
            left("secrets", 10, WhyLeftOut::LeadsOut),
            left(".env", 10, WhyLeftOut::Changed),
        ]));
        assert_eq!(
            stayed.advice,
            "secrets leads out of the project and was not brought along. \
             .env was changed here and was left alone."
        );
        let big = left_out(&left("icon-pack", 340_000_000, WhyLeftOut::TooBig));
        assert!(big.starts_with("icon-pack is 3"), "{big}");
        assert!(big.ends_with("MB and was not brought along."), "{big}");
    }
}
