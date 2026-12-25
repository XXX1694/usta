use ade_board::Variant;
use ade_devices::{Orientation, TextSize, Theme};
use ade_words as say;
use gpui_kit::assets::IconName;
use gpui_kit::component::button::{Button, ButtonVariants};
use gpui_kit::component::{ActiveTheme, h_flex};
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, Context, Div, Role, Stateful};

use super::form::{MOST_VARIANTS, StartForm};
use super::heard;
use crate::choice::{Hang, Options, choice};
use crate::ids;
use crate::page::{self, Leaf};
use crate::tokens::{press, size, space};
use crate::widgets::Idle as _;
use crate::words::Words as _;

type Named = (&'static str, fn() -> &'static str);

const LANGUAGES: [Named; 7] = [
    ("en", say::board::english),
    ("ru", say::board::russian),
    ("kk", say::board::kazakh),
    ("de", say::board::german),
    ("ar", say::board::arabic),
    ("zh-Hans", say::board::chinese),
    ("ja", say::board::japanese),
];

pub(super) fn capital(word: &str) -> String {
    let mut letters = word.chars();
    let first = letters.next().map(char::to_uppercase);
    first.into_iter().flatten().chain(letters).collect()
}

fn part<T: Copy + PartialEq + 'static>(
    at: usize,
    (id, name): (&'static str, &'static str),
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
        ids::board_variant(at, id),
        Hang::Start,
        Options::named(current, &options, label).unset(current.is_none()),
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
        known.map_or_else(|| code.to_owned(), |(_, name)| name().to_owned())
    };
    let choices = h_flex()
        .flex_1()
        .min_w_0()
        .flex_wrap()
        .gap(space::S3)
        .child(part(
            at,
            ("theme", say::board::theme()),
            (variant.theme, &Theme::ALL),
            |theme| say::board::a_theme(capital(&say::again(theme.word()))),
            |variant, theme| variant.theme = theme,
            cx,
        ))
        .child(part(
            at,
            ("text-size", say::board::text_size()),
            (variant.text_size, &TextSize::ALL),
            |size| say::board::a_text(capital(&say::again(size.word()))),
            |variant, size| variant.text_size = size,
            cx,
        ))
        .child(part(
            at,
            ("language", say::board::language()),
            (language, languages.as_slice()),
            named,
            |variant, language| variant.language = language.map(str::to_owned),
            cx,
        ))
        .child(part(
            at,
            ("orientation", say::board::orientation()),
            (variant.orientation, &Orientation::ALL),
            |way| capital(&say::again(way.word())),
            |variant, way| variant.orientation = way,
            cx,
        ));
    let words = variant.words();
    let name = if words.is_empty() {
        say::board::as_it_is().to_owned()
    } else {
        capital(&heard::variant(&words))
    };
    let remove = (form.variants.len() > 1).then(|| {
        Button::new(ids::board_variant(at, "remove"))
            .ghost()
            .icon(IconName::X)
            .text_color(cx.theme().muted_foreground)
            .accessibility_label(say::board::remove_a_variant(&name))
            .tooltip(say::board::remove())
            .on_click(cx.listener(move |this, _, _, cx| this.drop_variant(at, cx)))
    });
    page::entry(ids::board_variant(at, "row"))
        .role(Role::Group)
        .aria_label(name)
        .py(space::S2)
        .min_h(size::ROW_TWO)
        .child(choices)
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
            .label(say::board::add_variant())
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
        page::chapter(leaf, say::board::variants(), body, cx)
    }
}
