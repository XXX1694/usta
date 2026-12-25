use ade_ui::cockpit::{CenterView, PanelTab};
use ade_ui::ids;
use gpui_kit::test::TestWindowExt as _;
use gpui_kit::{TestAppContext, px, size};

use crate::files_tree::{Yard, yard};
use crate::support::frame;

const SHOP: [&str; 2] = ["lib/total.dart", "README.md"];

impl Yard<'_> {
    pub fn is_wide(&mut self, width: f32) {
        self.cx.simulate_resize(size(px(width), px(900.)));
        frame(self.cx);
        frame(self.cx);
    }

    fn panel(&self) -> (bool, PanelTab) {
        self.shell.read_with(self.cx, |shell, cx| {
            let cockpit = shell.cockpit().read(cx);
            (cockpit.fit().panel, cockpit.panel_tab())
        })
    }

    fn hides_the_panel(&mut self) {
        let cockpit = self
            .shell
            .read_with(self.cx, |shell, _| shell.cockpit().clone());
        cockpit.update(self.cx, |cockpit, cx| {
            if cockpit.fit().panel {
                cockpit.toggle_panel(cx);
            }
        });
        frame(self.cx);
    }

    fn sees(&mut self, id: &'static str) -> bool {
        self.cx.update(|window, _| window.try_find(id).is_some())
    }
}

#[gpui_kit::test]
fn the_chat_stands_beside_the_code_and_goes_back(cx: &mut TestAppContext) {
    let mut yard = yard(cx, &SHOP);
    yard.is_wide(1440.);
    yard.hides_the_panel();
    yard.reads("lib/total.dart");
    assert_eq!(yard.view(), CenterView::Code);
    assert_eq!(yard.panel(), (true, PanelTab::Chat));
    assert!(yard.shows_the_chat());
    assert!(yard.sees(ids::COMPOSER) && yard.sees(ids::CODE_PAGE));
    let kept = yard.shell.read_with(yard.cx, |shell, cx| {
        shell.cockpit().read(cx).panel_to_keep()
    });
    assert!(kept.0, "it is remembered as the person left it");
    yard.presses("cmd-e");
    frame(yard.cx);
    assert_eq!(yard.view(), CenterView::Session);
    assert!(!yard.panel().0, "the panel is as it was");
    assert_ne!(yard.panel().1, PanelTab::Chat);
}

#[gpui_kit::test]
fn another_tab_of_the_panel_takes_the_place_of_the_chat(cx: &mut TestAppContext) {
    let mut yard = yard(cx, &SHOP);
    yard.is_wide(1440.);
    yard.reads("lib/total.dart");
    let cockpit = yard
        .shell
        .read_with(yard.cx, |shell, _| shell.cockpit().clone());
    cockpit.update(yard.cx, |cockpit, cx| {
        cockpit.show_panel(PanelTab::Changes, cx);
    });
    frame(yard.cx);
    assert_eq!(yard.panel(), (true, PanelTab::Changes));
    assert!(!yard.shows_the_chat());
    yard.presses("cmd-up shift-end cmd-l");
    frame(yard.cx);
    assert_eq!(yard.panel(), (true, PanelTab::Chat));
    assert_eq!(yard.view(), CenterView::Code, "the code stays");
}

#[gpui_kit::test]
fn a_window_without_room_gives_all_of_it_to_the_code(cx: &mut TestAppContext) {
    let mut yard = yard(cx, &SHOP);
    yard.is_wide(1000.);
    yard.hides_the_panel();
    yard.reads("lib/total.dart");
    assert!(!yard.panel().0 && !yard.shows_the_chat());
    yard.presses("cmd-up shift-end cmd-l");
    frame(yard.cx);
    assert_eq!(yard.view(), CenterView::Session);
}
