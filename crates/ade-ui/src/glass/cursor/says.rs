use ade_core::deeds::{self, Tense};
use ade_mcp::Act;
use ade_words::{self as say, Tongue, tongue};

const OURS: &str = "usta: ";

fn said(act: &Act, tense: Tense) -> String {
    match act.deed.tool() {
        Some(tool) => deeds::say(&format!("{OURS}{tool}"), tense, act.named.as_deref()),
        None => deeds::counts(&act.words).unwrap_or_else(|| act.words.clone()),
    }
}

pub(super) fn doing(act: &Act) -> String {
    said(
        act,
        match tongue() {
            Tongue::English => Tense::Asked,
            _ => Tense::Running,
        },
    )
}

pub(super) fn done(act: &Act) -> String {
    said(act, Tense::Done)
}

pub(super) fn failed(why: &str) -> String {
    super::marks::reason(&say::again(why))
}

#[cfg(test)]
mod tests {
    use ade_mcp::{Caller, Deed, Look};
    use ade_words::here;

    use super::*;

    fn act(deed: Deed, words: &str, named: Option<&str>) -> Act {
        Act {
            id: 1,
            screen: "ios:phone".to_owned(),
            by: Caller::default(),
            proven: true,
            deed,
            area: None,
            words: words.to_owned(),
            named: named.map(str::to_owned),
        }
    }

    #[test]
    fn an_act_is_said_in_the_tongue_of_the_window() {
        let swipe = Deed::Swipe { ends: None };
        let checked = Deed::Check { passed: true };
        let acts = [
            act(Deed::Tap, "Tap Wait", Some("Wait")),
            act(Deed::Type, "Type password ••••", Some("password ••••")),
            act(Deed::Type, "Type text", Some("text")),
            act(swipe, "Swipe up", Some("up")),
            act(
                Deed::Look(Look::Screen),
                "Read the screen",
                Some("the screen"),
            ),
            act(checked, "4 passed, 0 failed", None),
            act(checked, "Trips are shown", None),
        ];
        let all = |say: fn(&Act) -> String| acts.iter().map(say).collect::<Vec<_>>();
        assert_eq!(
            all(doing),
            [
                "Tap Wait",
                "Type password ••••",
                "Type text",
                "Swipe up",
                "Read the screen",
                "4 passed, 0 failed",
                "Trips are shown"
            ]
        );
        let _here = here(Tongue::Russian);
        assert_eq!(
            all(doing),
            [
                "Нажимает на Wait",
                "Вводит пароль ••••",
                "Вводит текст",
                "Смахивает вверх",
                "Читает экран",
                "прошло\u{a0}4, не\u{a0}прошло\u{a0}0",
                "Trips are shown"
            ]
        );
        assert_eq!(done(&acts[3]), "Смахнул вверх");
    }
}
