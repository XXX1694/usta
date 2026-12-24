use std::sync::LazyLock;

use gpui_kit::{App, Global};

const CHOSEN_BY: &str = "USTA_LOOK";

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum Look {
    #[default]
    Calm,
    Question,
    Lines,
}

impl Look {
    fn named(name: &str) -> Self {
        match name {
            "b" => Self::Question,
            "c" => Self::Lines,
            _ => Self::Calm,
        }
    }

    pub(super) fn current(cx: &App) -> Self {
        cx.try_global::<Shown>()
            .map_or(*AT_START, |Shown(look)| *look)
    }

    #[cfg(test)]
    pub(super) fn show(self, cx: &mut App) {
        cx.set_global(Shown(self));
    }
}

static AT_START: LazyLock<Look> =
    LazyLock::new(|| std::env::var(CHOSEN_BY).map_or(Look::Calm, |name| Look::named(&name)));

struct Shown(Look);

impl Global for Shown {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_look_nobody_named_is_the_calm_one() {
        assert_eq!(Look::named("a"), Look::Calm);
        assert_eq!(Look::named("b"), Look::Question);
        assert_eq!(Look::named("c"), Look::Lines);
        assert_eq!(Look::named(""), Look::Calm);
    }
}
