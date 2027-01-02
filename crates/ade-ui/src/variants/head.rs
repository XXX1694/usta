use ade_core::{GroupState, VariantGroup, VariantsDo};
use ade_words as say;
use gpui_kit::assets::IconName;
use gpui_kit::base::TestTextExt as _;
use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::menu::{DropdownMenu as _, PopupMenuItem};
use gpui_kit::component::{ActiveTheme, h_flex};
use gpui_kit::prelude::*;
use gpui_kit::{Anchor, App, Div, Entity, SharedString, div};

use super::VariantsPage;
use super::acts::asks_to_take_none;
use crate::cockpit::name_of;
use crate::ids;
use crate::tokens::{Type, space};
use crate::widgets::inline_icon;
use crate::words::Words as _;

fn from(group: &VariantGroup) -> String {
    let name = group.base_name.as_deref().unwrap_or_default();
    let from = [name, group.short_base()].join(" ");
    say::variants::so_many_from(group.variants.len(), from.trim())
}

fn pairs(group: &VariantGroup) -> Vec<(u8, u8)> {
    let numbers = || group.variants.iter().map(|variant| variant.no);
    let all = numbers().flat_map(|one| numbers().map(move |other| (one, other)));
    all.filter(|(one, other)| one < other).collect()
}

fn pair(page: &Entity<VariantsPage>, group: &VariantGroup, cx: &App) -> impl IntoElement {
    let pairs = pairs(group);
    let shown = page.read(cx).pair.as_ref().map(|pair| pair.of);
    let label = shown.map_or_else(
        || say::variants::compare_code().to_owned(),
        |of| say::variants::diff_of(of.0, of.1),
    );
    let page = page.clone();
    Button::new(ids::VARIANTS_PAIR)
        .label(label)
        .word(cx.theme().foreground, cx)
        .opens(cx)
        .dropdown_menu_with_anchor(Anchor::TopRight, move |menu, _, _| {
            pairs.iter().fold(menu, |menu, of| {
                let (page, of) = (page.clone(), *of);
                let item = PopupMenuItem::new(say::variants::diff_of(of.0, of.1));
                menu.item(item.checked(shown == Some(of)).on_click(move |_, _, cx| {
                    page.update(cx, |page, cx| page.compares(of, cx));
                }))
            })
        })
}

fn more(page: &Entity<VariantsPage>, group: &VariantGroup) -> impl IntoElement {
    let (page, id, all) = (page.clone(), group.id, group.variants.len());
    Button::new(ids::VARIANTS_MORE)
        .ghost()
        .icon(IconName::Ellipsis)
        .tooltip(say::variants::more_acts())
        .dropdown_menu_with_anchor(Anchor::TopRight, move |menu, _, _| {
            let (snaps, none) = (page.clone(), page.clone());
            let again = PopupMenuItem::new(say::variants::snap_again());
            let again = again.on_click(move |_, _, cx| {
                let cockpit = snaps.read(cx).cockpit.clone();
                cockpit.update(cx, |cockpit, cx| {
                    let again = VariantsDo::SnapAgain {
                        group: id,
                        page: None,
                    };
                    cockpit.tells_the_variants(again, cx);
                });
            });
            let nobody = PopupMenuItem::new(say::variants::take_none());
            let nobody = nobody.on_click(move |_, window, cx| {
                let cockpit = none.read(cx).cockpit.clone();
                asks_to_take_none(&cockpit, id, all, window, cx);
            });
            menu.item(again).separator().item(nobody)
        })
}

pub(crate) fn head(row: Div, page: &Entity<VariantsPage>, cx: &App) -> Div {
    let Some(group) = page.read(cx).group(cx) else {
        return row;
    };
    let name = SharedString::from(name_of(&group));
    let from = SharedString::from(from(&group));
    let reads = page.read(cx).pair.is_some();
    let back = page.clone();
    let back = reads.then(|| {
        Button::new(ids::VARIANTS_FROM_THE_DIFF)
            .icon(inline_icon(IconName::ArrowLeft))
            .label(say::variants::variants())
            .word(cx.theme().muted_foreground, cx)
            .on_click(move |_, _, cx| {
                back.update(cx, |page, cx| {
                    page.pair = None;
                    cx.notify();
                });
            })
    });
    let is_open = group.state == GroupState::Ready;
    let title = h_flex()
        .flex_1()
        .min_w_0()
        .gap(space::S4)
        .items_baseline()
        .child(
            div()
                .min_w_0()
                .truncate()
                .type_running_head()
                .child(name.clone())
                .test_text(name),
        )
        .child(
            div()
                .flex_none()
                .type_meta()
                .text_color(cx.theme().muted_foreground)
                .child(from.clone())
                .test_text(from),
        );
    row.gap(space::S3)
        .children(back)
        .child(title)
        .child(div().flex_none().child(pair(page, &group, cx)))
        .children(is_open.then(|| div().flex_none().child(more(page, &group))))
}

#[cfg(test)]
mod tests {
    use ade_core::{ProjectId, VariantDraft, VariantGroupId, VariantsDraft, time};

    use super::*;

    #[test]
    fn every_two_are_a_pair_once() {
        let each = vec![VariantDraft::default(); 3];
        let draft = VariantsDraft::new(ProjectId::new(), "Fix", each);
        let base = ("7c2e91a0d4".to_owned(), Some("main".to_owned()));
        let (group, _) = VariantGroup::of(VariantGroupId::new(), &draft, base, 0, time::now());
        assert_eq!(pairs(&group), [(1, 2), (1, 3), (2, 3)]);
        assert_eq!(from(&group), "3 variants from main 7c2e91a");
    }
}
