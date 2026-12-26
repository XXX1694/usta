use std::path::{Component, Path};

use ade_lsp::Weight;
use ade_words as say;
use gpui_kit::base::TestTextExt as _;
use gpui_kit::component::{ActiveTheme, h_flex};
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, Context, SharedString, TestSupportExt, div};

use super::document::Document;
use super::page::CodePage;
use super::vim;
use crate::bar;
use crate::format::home_path;
use crate::tokens::{Type, size, space};
use crate::{fill, ids};

const BETWEEN: &str = "›";

fn parts(path: &Path, root: Option<&Path>) -> Vec<String> {
    if let Some(inside) = root.and_then(|root| path.strip_prefix(root).ok()) {
        let names = inside.components().filter_map(|part| match part {
            Component::Normal(name) => Some(name.to_string_lossy().into_owned()),
            _ => None,
        });
        return names.collect();
    }
    let from_home = home_path(path);
    let names = from_home.split('/').filter(|name| !name.is_empty());
    names.map(str::to_owned).collect()
}

pub(super) fn path(
    page: &CodePage,
    document: &Document,
    cx: &Context<CodePage>,
) -> impl IntoElement + use<> {
    let path = document.path();
    let root = page.project_of(path, cx);
    let mut names = parts(path, root.as_deref());
    let file = SharedString::from(names.pop().unwrap_or_default());
    let folders = names.into_iter().map(|name| {
        h_flex()
            .flex_shrink_1()
            .min_w_0()
            .gap(space::S1)
            .child(div().truncate().child(name))
            .child(div().flex_none().child(BETWEEN))
    });
    let copy = page.copy_that_holds(path, cx).map(|slot| {
        let name = SharedString::from(say::session::worktree(slot));
        h_flex()
            .flex_none()
            .gap(space::S1)
            .child(div().child(name.clone()).test_text(name))
            .child(BETWEEN)
    });
    let is_the_agents = page.place_of_the_agent(cx) == Some(path);
    let follows = is_the_agents.then(|| page.label_of_following(cx)).flatten();
    let is_front = page.path_in_front() == Some(path);
    let ink = match is_front {
        true => cx.theme().muted_foreground,
        false => fill::idle(cx),
    };
    let is_told_below = is_front && bar::is_shown(page.cockpit.read(cx), cx);
    h_flex()
        .id(ids::CODE_PATH)
        .flex_none()
        .w_full()
        .h(size::ROW_SM)
        .px(space::S4)
        .gap(space::S1)
        .overflow_hidden()
        .type_note()
        .text_color(fill::idle(cx))
        .children(copy)
        .children(folders)
        .child(div().flex_none().text_color(ink).child(file))
        .child(div().flex_1())
        .children(told(page, document, is_told_below, cx))
        .children(mode(page, document, cx))
        .children(follows)
        .test_support()
}

fn mode(page: &CodePage, document: &Document, cx: &Context<CodePage>) -> Option<AnyElement> {
    let is_front = page.path_in_front() == Some(document.path());
    let is_told_below = bar::is_shown(page.cockpit.read(cx), cx);
    let words = vim::told_mode(page).filter(|_| is_front && !is_told_below)?;
    let mode = div().id(ids::CODE_VIM).flex_none().tabular();
    let mode = mode.text_color(cx.theme().muted_foreground).child(words);
    Some(mode.test_support().into_any_element())
}

fn told(
    page: &CodePage,
    document: &Document,
    is_told_below: bool,
    cx: &Context<CodePage>,
) -> Option<AnyElement> {
    let errors = document.count_of(Weight::Error);
    let (words, ink) = match page.tongues().is_reading(document.path()) {
        true => (say::code::reads_the_project().to_owned(), fill::idle(cx)),
        false if errors > 0 && !is_told_below => {
            (say::code::so_many_errors(errors), cx.theme().danger)
        }
        false => return None,
    };
    let told = div().id(ids::CODE_MISTAKES).flex_none();
    let told = told.text_color(ink).child(words).test_support();
    Some(told.into_any_element())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_path_begins_at_the_project_or_at_home() {
        let file = Path::new("/work/shop/lib/total.dart");
        let shop = Some(Path::new("/work/shop"));
        assert_eq!(parts(file, shop), ["lib", "total.dart"]);
        let whole = ["work", "shop", "lib", "total.dart"];
        assert_eq!(parts(file, Some(Path::new("/work/trip"))), whole);
        assert_eq!(parts(file, None), whole);
    }
}
