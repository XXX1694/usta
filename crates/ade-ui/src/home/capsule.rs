use gpui_kit::base::TestTextExt as _;
use gpui_kit::component::tooltip::Tooltip;
use gpui_kit::component::{ActiveTheme, StyledExt as _, h_flex};
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App, Hsla, Pixels, Role, SharedString, TestSupportExt, div};

use crate::cockpit::HomeKey;
use crate::surface::capsule;
use crate::tokens::{Type, home, space};
use crate::widgets::dot;
use crate::{fill, ids};

pub(super) struct Head {
    pub(super) name: &'static str,
    pub(super) title: &'static str,
    pub(super) count: Option<usize>,
    pub(super) mark: Option<Hsla>,
    pub(super) hint: Option<&'static str>,
}

impl Head {
    pub(super) fn named(name: &'static str, title: &'static str) -> Self {
        Self {
            name,
            title,
            count: None,
            mark: None,
            hint: None,
        }
    }

    pub(super) fn of(key: HomeKey, count: usize, cx: &App) -> Self {
        let mark = match key {
            HomeKey::NeedsYou => Some(fill::waiting(cx)),
            HomeKey::Review => Some(cx.theme().success),
            HomeKey::Working | HomeKey::Away | HomeKey::Idle => None,
        };
        Self {
            count: (count > 0).then_some(count),
            mark: mark.filter(|_| count > 0),
            ..Self::named(key.name(), key.title())
        }
    }

    pub(super) fn uncounted(self) -> Self {
        Self {
            count: None,
            ..self
        }
    }

    pub(super) fn drawn(self, aside: Option<impl IntoElement>, cx: &App) -> AnyElement {
        let theme = cx.theme();
        let count = self.count.map(|count| {
            let told = SharedString::from(count.to_string());
            div()
                .tabular()
                .text_color(theme.muted_foreground)
                .child(told.clone())
                .test_text(told)
        });
        let said = capsule(cx)
            .h(home::CAPSULE)
            .px(space::S3)
            .gap(space::S2)
            .type_caption()
            .font_medium()
            .text_color(theme.foreground)
            .children(self.mark.map(dot))
            .child(self.title)
            .children(count);
        let aside = aside.map(|aside| {
            capsule(cx)
                .h(home::CAPSULE)
                .px(space::S2)
                .type_caption()
                .text_color(theme.muted_foreground)
                .child(aside)
        });
        h_flex()
            .id(ids::home_section(self.name))
            .role(Role::Heading)
            .aria_label(self.title)
            .when_some(self.hint, |heading, hint| {
                let heading = heading.aria_description(hint);
                heading.tooltip(move |window, cx| Tooltip::new(hint).build(window, cx))
            })
            .flex_none()
            .w_full()
            .h(home::CAPSULE)
            .justify_between()
            .child(said)
            .children(aside)
            .test_support()
            .into_any_element()
    }
}

pub(super) fn under(over: Pixels, heading: AnyElement) -> AnyElement {
    div().w_full().pt(over).child(heading).into_any_element()
}
