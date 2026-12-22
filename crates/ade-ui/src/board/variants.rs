use ade_board::Variant;
use ade_devices::{Orientation, TextSize, Theme};
use gpui_kit::assets::IconName;
use gpui_kit::component::button::{Button, ButtonVariants};
use gpui_kit::component::{ActiveTheme, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, Context, Div, SharedString, Stateful, div};

use super::form::{MOST_VARIANTS, StartForm};
use crate::choice::{Hang, Options, choice};
use crate::ids;
use crate::page::{self, Leaf};
use crate::tokens::{Type, press, space};
use crate::widgets::Idle as _;
use crate::words::Words as _;

const AS_IT_IS: &str = "As it is";
const LANGUAGES: [(&str, &str); 7] = [
    ("en", "English"),
    ("ru", "Russian"),
    ("kk", "Kazakh"),
    ("de", "German"),
    ("ar", "Arabic"),
    ("zh-Hans", "Chinese"),
    ("ja", "Japanese"),
];

pub(super) fn capital(word: &str) -> String {
    let mut letters = word.chars();
    let first = letters.next().map(char::to_uppercase);
    first.into_iter().flatten().chain(letters).collect()
}

fn part<T: Copy + PartialEq + 'static>(
    at: usize,
    name: &'static str,
    (current, all): (Option<T>, &[T]),
    word: impl Fn(T) -> String,
    set: impl Fn(&mut Variant, Option<T>) + 'static,
    cx: &Context<StartForm>,
) -> AnyElement {
    let options: Vec<Option<T>> = [None]
        .into_iter()
        .chain(all.iter().copied().map(Some))
        .collect();
    let label = |option: Option<T>| option.map_or_else(|| name.to_owned(), &word);
    let form = cx.entity();
    choice(
        ids::board_variant(at, name),
        Hang::Start,
        Options::named(current, &options, label),
        move |wanted, cx| {
            form.update(cx, |form, cx| {
                form.change_variant(at, |variant| set(variant, wanted), cx);
            });
        },
        cx,
    )
    .into_any_element()
}

fn variant_row(
    form: &StartForm,
    at: usize,
    variant: &Variant,
    cx: &Context<StartForm>,
) -> Stateful<Div> {
    let known = LANGUAGES.iter().map(|(code, _)| *code);
    let language = known
        .clone()
        .find(|code| variant.language.as_deref() == Some(*code));
    let languages: Vec<&'static str> = known.collect();
    let named = |code: &str| {
        let known = LANGUAGES.iter().find(|(known, _)| *known == code);
        known.map_or_else(|| code.to_owned(), |(_, name)| (*name).to_owned())
    };
    let choices = h_flex()
        .flex_1()
        .min_w_0()
        .flex_wrap()
        .gap(space::S3)
        .child(part(
            at,
            "Theme",
            (variant.theme, &Theme::ALL),
            |theme| format!("{} theme", capital(theme.word())),
            |variant, theme| variant.theme = theme,
            cx,
        ))
        .child(part(
            at,
            "Text size",
            (variant.text_size, &TextSize::ALL),
            |size| format!("{} text", capital(size.word())),
            |variant, size| variant.text_size = size,
            cx,
        ))
        .child(part(
            at,
            "Language",
            (language, languages.as_slice()),
            named,
            |variant, language| variant.language = language.map(str::to_owned),
            cx,
        ))
        .child(part(
            at,
            "Orientation",
            (variant.orientation, &Orientation::ALL),
            |way| capital(way.word()),
            |variant, way| variant.orientation = way,
            cx,
        ));
    let words = variant.words();
    let name = if words.is_empty() {
        AS_IT_IS.to_owned()
    } else {
        capital(&words)
    };
    let remove = (form.variants.len() > 1).then(|| {
        Button::new(ids::board_variant(at, "remove"))
            .ghost()
            .icon(IconName::X)
            .text_color(cx.theme().muted_foreground)
            .accessibility_label(format!("Remove {name}"))
            .tooltip("Remove this variant")
            .on_click(cx.listener(move |this, _, _, cx| this.drop_variant(at, cx)))
    });
    page::entry(ids::board_variant(at, "row"))
        .child(
            v_flex()
                .flex_1()
                .min_w_0()
                .child(div().type_body().child(SharedString::from(name)))
                .child(choices.type_meta()),
        )
        .children(remove)
}

impl StartForm {
    pub(super) fn variant_rows(&self, leaf: Leaf, cx: &Context<Self>) -> Div {
        let rows = self.variants.iter().enumerate();
        let rows: Vec<Stateful<Div>> = rows
            .map(|(at, variant)| variant_row(self, at, variant, cx))
            .collect();
        let full = self.variants.len() >= MOST_VARIANTS;
        let add = Button::new(ids::BOARD_ADD_VARIANT)
            .label("Add a variant")
            .word(cx.theme().foreground, cx)
            .ml(-press::PAD)
            .idle(cx, full)
            .on_click(cx.listener(|this, _, _, cx| {
                let dark = Variant {
                    theme: Some(Theme::Dark),
                    ..Variant::default()
                };
                this.add_variant(dark, cx);
            }));
        let body = page::ruled(rows, cx).child(h_flex().pt(space::S2).child(add));
        page::chapter(leaf, "Variants", body, cx)
    }
}
