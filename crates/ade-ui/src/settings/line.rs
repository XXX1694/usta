use gpui_kit::component::ActiveTheme;
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App, Div, ElementId, SharedString, Stateful};

use crate::choice::{self, Hang, Options};
use crate::page::{self, Aside};

pub(super) struct Switched(pub(super) AnyElement);

impl IntoElement for Switched {
    type Element = AnyElement;

    fn into_element(self) -> AnyElement {
        self.0
    }
}

pub(super) struct Control {
    said: Vec<SharedString>,
    drawn: AnyElement,
}

impl Control {
    pub(super) fn says<W: Into<SharedString>>(
        words: impl IntoIterator<Item = W>,
        drawn: impl IntoElement,
    ) -> Self {
        Self {
            said: words.into_iter().map(Into::into).collect(),
            drawn: drawn.into_any_element(),
        }
    }
}

impl From<Switched> for Control {
    fn from(switched: Switched) -> Self {
        Self {
            said: Vec::new(),
            drawn: switched.0,
        }
    }
}

pub(super) fn choice<T: Copy + PartialEq + 'static>(
    id: &'static str,
    options: Options<T>,
    pick: impl Fn(T, &mut App) + 'static,
    cx: &App,
) -> Control {
    let chosen = options.shown();
    Control::says([chosen], choice::choice(id, Hang::End, options, pick, cx))
}

pub(crate) struct Line {
    said: SharedString,
    drawn: Stateful<Div>,
}

impl Line {
    pub(crate) fn told(said: impl Into<String>, drawn: Stateful<Div>) -> Self {
        Self::sought_as(said.into().to_lowercase().into(), drawn)
    }

    pub(super) fn sought_as(said: SharedString, drawn: Stateful<Div>) -> Self {
        Self { said, drawn }
    }

    pub(crate) fn under_a_rule(self, cx: &App) -> Self {
        Self {
            said: self.said,
            drawn: self.drawn.border_t_1().border_color(cx.theme().border),
        }
    }

    pub(super) fn quiet(id: impl Into<ElementId>, text: impl Into<SharedString>, cx: &App) -> Self {
        let text = text.into();
        Self::told(text.to_string(), page::quiet_row(id, text, cx))
    }

    pub(super) fn setting(
        title: fn() -> &'static str,
        aside: Aside,
        control: impl Into<Control>,
        cx: &App,
    ) -> Self {
        let Control {
            said: written,
            drawn,
        } = control.into();
        let asides = [aside.regret.as_deref(), aside.told.as_deref()];
        let said = [Some(title())].into_iter().chain(asides).flatten();
        let said = said.chain(written.iter().map(SharedString::as_ref));
        let said = said.collect::<Vec<_>>().join("\n");
        Self::told(said, page::setting(title, aside, drawn, cx))
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(super) struct Sought(Vec<String>);

impl Sought {
    pub(super) fn of(typed: &str) -> Self {
        let words = typed.split_whitespace();
        Self(words.map(str::to_lowercase).collect())
    }

    pub(super) fn fits(&self, said: &str) -> bool {
        self.0.iter().all(|word| said.contains(word.as_str()))
    }

    pub(super) fn spelled(&self) -> String {
        self.0.join(" ")
    }

    pub(super) fn lines(&self, lines: Vec<Line>) -> Vec<Stateful<Div>> {
        let kept = lines.into_iter().filter(|line| self.fits(&line.said));
        kept.map(|line| line.drawn).collect()
    }
}

pub(super) fn named_in_words(names: &[fn() -> &'static str]) -> String {
    let all: Vec<&str> = names.iter().map(|name| name()).collect();
    all.join("\n").to_lowercase()
}

#[cfg(test)]
mod tests {
    use super::Sought;

    #[test]
    fn every_word_is_looked_for_whatever_its_order_and_its_case() {
        let sought = Sought::of("  Макет ТЕМА ");
        assert!(sought.fits("тема\nмакет дня"));
        assert!(!sought.fits("тема"));
        assert!(Sought::of("   ").fits(""));
    }
}
