use std::path::{Component, Path};

use gpui_kit::component::{ActiveTheme, h_flex};
use gpui_kit::prelude::*;
use gpui_kit::{Context, SharedString, TestSupportExt, div};

use super::page::CodePage;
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
    path: &Path,
    cx: &Context<CodePage>,
) -> impl IntoElement + use<> {
    let session = page.cockpit.read(cx).selected_session();
    let root = session.map(|session| session.project_root.as_path());
    let mut names = parts(path, root);
    let file = SharedString::from(names.pop().unwrap_or_default());
    let folders = names.into_iter().map(|name| {
        h_flex()
            .flex_shrink_1()
            .min_w_0()
            .gap(space::S1)
            .child(div().truncate().child(name))
            .child(div().flex_none().child(BETWEEN))
    });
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
        .children(folders)
        .child(
            div()
                .flex_none()
                .text_color(cx.theme().muted_foreground)
                .child(file),
        )
        .test_support()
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
