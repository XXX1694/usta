use ade_core::{Foreseen, Stays};
use ade_words as say;
use gpui_kit::component::button::Button;
use gpui_kit::component::{ActiveTheme, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{Context, Pixels, SharedString, TestSupportExt, div};

use super::Back;
use super::whole::Parts;
use crate::format::split_path;
use crate::ids;
use crate::tip;
use crate::tokens::{Type, press, size, space};
use crate::widgets::diff_stat;
use crate::words::Words as _;

const SHOWN: usize = 6;
const SHOWN_OF_THE_SAFE: usize = 3;
const SHOWN_THAT_STAY: usize = 2;
const NAMED_THAT_STAY: usize = 3;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Group {
    Change,
    Go,
    ComeAgain,
    Mine,
    Stay,
}

pub(super) struct Row {
    path: String,
    why: Option<&'static str>,
    hint: Option<&'static str>,
}

impl Row {
    fn with_its_reason(&self) -> Option<String> {
        let name = split_path(&self.path).1;
        self.why.map(|why| format!("{name}: {why}"))
    }
}

impl Group {
    pub(super) const SCROLLED: [Self; 4] = [Self::Mine, Self::Go, Self::Change, Self::ComeAgain];

    fn name(self) -> &'static str {
        match self {
            Self::Change => "change",
            Self::Go => "go",
            Self::ComeAgain => "come-again",
            Self::Mine => "mine",
            Self::Stay => "stay",
        }
    }

    fn shown(self) -> usize {
        match self {
            Self::Change => SHOWN_OF_THE_SAFE,
            Self::Stay => SHOWN_THAT_STAY,
            _ => SHOWN,
        }
    }

    fn title(self, count: usize, at: &str) -> String {
        match self {
            Self::Change => say::back::change(count),
            Self::Go => say::back::go(at, count),
            Self::ComeAgain => say::back::come_again(at, count),
            Self::Mine => say::back::mine(count),
            Self::Stay => say::back::stay(count),
        }
    }

    pub(super) fn rows(self, seen: &Foreseen) -> Vec<Row> {
        let is_mine = |path: &String| seen.mine.iter().any(|mine| mine.path == *path);
        let others = |paths: &[String]| {
            let paths = paths.iter().filter(|path| !is_mine(path));
            let rows = paths.map(|path| Row {
                path: path.clone(),
                why: None,
                hint: None,
            });
            rows.collect()
        };
        match self {
            Self::Change => others(&seen.change),
            Self::Go => others(&seen.go),
            Self::ComeAgain => others(&seen.come_again),
            Self::Mine => {
                let mine = seen.mine.iter().map(|mine| Row {
                    path: mine.path.clone(),
                    why: None,
                    hint: mine.agent_too.then(say::back::agent_too),
                });
                mine.collect()
            }
            Self::Stay => {
                let stay = seen.stay.iter().map(|(path, why)| Row {
                    path: path.clone(),
                    why: Some(reason(*why)),
                    hint: None,
                });
                stay.collect()
            }
        }
    }
}

pub(super) fn height(kind: Group, seen: &Foreseen, is_whole: bool) -> Option<Pixels> {
    let count = kind.rows(seen).len();
    let shown = if is_whole {
        count
    } else {
        count.min(kind.shown())
    };
    let row = size::BODY_LINE.px() + space::S1;
    let rows = (0..shown).fold(Pixels::ZERO, |all, _| all + row);
    let more = match count > shown {
        true => size::ROW.px() + space::S1,
        false => Pixels::ZERO,
    };
    (count > 0).then(|| size::META_LINE.px() + rows + more)
}

pub(super) fn named_in_a_line(seen: &Foreseen, cx: &Context<Back>) -> impl IntoElement + use<> {
    let rows = Group::Stay.rows(seen);
    let title = Group::Stay.title(rows.len(), "");
    let why = rows.iter().take(NAMED_THAT_STAY);
    let mut why: Vec<String> = why.filter_map(Row::with_its_reason).collect();
    let names = rows.iter().map(|row| split_path(&row.path).1);
    let mut names = names.take(NAMED_THAT_STAY).collect::<Vec<_>>().join(", ");
    if rows.len() > NAMED_THAT_STAY {
        names.push('…');
        why.push(say::back::more(rows.len() - NAMED_THAT_STAY));
    }
    let spoken = format!("{title}. {}", why.join(", "));
    h_flex()
        .id(ids::back_group(Group::Stay.name()))
        .aria_label(title.clone())
        .w_full()
        .h(size::BODY_LINE)
        .gap(space::S2)
        .child(div().flex_none().type_note().child(title))
        .child(
            Button::new(ids::back_more(Group::Stay.name()))
                .label(names)
                .accessibility_label(spoken)
                .tooltip(SharedString::from(why.join("\n")))
                .word(cx.theme().muted_foreground, cx)
                .on_click(cx.listener(|this, _, _, cx| this.unfolds(Group::Stay, cx))),
        )
        .test_support()
}

fn reason(why: Stays) -> &'static str {
    match why {
        Stays::TooLarge => say::back::too_large(),
        Stays::Ignored => say::back::ignored(),
        Stays::OwnRepository => say::back::own_repository(),
        Stays::NotKept => say::back::not_kept(),
    }
}

pub(super) fn group(
    kind: Group,
    seen: &Foreseen,
    at: &str,
    is_whole: bool,
    parts: &Parts,
    cx: &Context<Back>,
) -> Option<impl IntoElement + use<>> {
    let rows = kind.rows(seen);
    let count = rows.len();
    if count == 0 {
        return None;
    }
    let theme = cx.theme();
    let ink = match kind {
        Group::Mine | Group::Stay => theme.foreground,
        _ => theme.muted_foreground,
    };
    let shown = if is_whole { count } else { kind.shown() };
    let rows = rows.into_iter().take(shown);
    let mut rows = rows.map(|row| file_row(kind, row, seen, cx));
    let first = rows.next();
    let rows = rows.map(|row| parts.part(row)).collect::<Vec<_>>();
    let more = (count > shown).then(|| {
        Button::new(ids::back_more(kind.name()))
            .label(say::back::more(count - shown))
            .word(theme.muted_foreground, cx)
            .ml(-press::PAD)
            .on_click(cx.listener(move |this, _, _, cx| this.unfolds(kind, cx)))
    });
    let title = SharedString::from(kind.title(count, at));
    let group = v_flex()
        .id(ids::back_group(kind.name()))
        .aria_label(title.clone())
        .w_full()
        .gap(space::S1)
        .child(
            parts.part(
                v_flex()
                    .w_full()
                    .gap(space::S1)
                    .child(div().type_note().text_color(ink).child(title))
                    .children(first),
            ),
        )
        .children(rows)
        .children(more.map(|more| parts.part(h_flex().child(more))))
        .test_support();
    Some(group)
}

fn file_row(
    kind: Group,
    row: Row,
    seen: &Foreseen,
    cx: &Context<Back>,
) -> impl IntoElement + use<> {
    let theme = cx.theme();
    let (folder, name) = split_path(&row.path);
    let folder = SharedString::from(folder.trim_end_matches('/').to_owned());
    let count = seen.counts.iter().find(|count| count.path == row.path);
    let quiet = |words: SharedString| {
        div()
            .flex_none()
            .type_note()
            .text_color(theme.muted_foreground)
            .child(words)
    };
    let hint = row.hint;
    h_flex()
        .id(ids::back_file(kind.name(), &row.path))
        .w_full()
        .gap(space::S2)
        .type_body()
        .when_some(hint, |line, hint| {
            line.tooltip(move |window, cx| tip::words(hint).build(window, cx))
        })
        .child(
            div()
                .flex_none()
                .max_w_full()
                .truncate()
                .child(SharedString::from(name.to_owned())),
        )
        .child(
            div()
                .flex_1()
                .min_w_0()
                .truncate()
                .text_color(theme.muted_foreground)
                .child(folder),
        )
        .children(row.why.map(|why| quiet(why.into())))
        .children(count.map(|count| diff_stat(count.added, count.removed, false, cx)))
        .test_support()
}

#[cfg(test)]
mod tests {
    use ade_core::Mine;

    use super::*;

    #[test]
    fn a_file_of_mine_stands_in_one_group_only() {
        let path = |name: &str| name.to_owned();
        let seen = Foreseen {
            change: vec![path("cart.rs"), path("old.rs")],
            go: vec![path("notes.md")],
            mine: vec![
                Mine {
                    path: path("old.rs"),
                    agent_too: true,
                },
                Mine {
                    path: path("notes.md"),
                    agent_too: false,
                },
            ],
            stay: vec![(path(".env"), Stays::Ignored)],
            ..Foreseen::default()
        };
        let named = |group: Group| -> Vec<String> {
            let rows = group.rows(&seen).into_iter();
            rows.map(|row| row.path).collect()
        };
        assert_eq!(named(Group::Change), ["cart.rs"]);
        assert!(named(Group::Go).is_empty());
        assert_eq!(named(Group::Mine), ["old.rs", "notes.md"]);
        let hints: Vec<_> = Group::Mine.rows(&seen).iter().map(|row| row.hint).collect();
        assert_eq!(hints, [Some("The agent changed it too"), None]);
        assert_eq!(Group::Stay.rows(&seen)[0].why, Some("ignored by git"));
    }
}
