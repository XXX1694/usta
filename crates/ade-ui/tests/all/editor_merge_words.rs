use ade_ui::cockpit::{GitAction, PanelTab};
use ade_ui::ids;
use ade_words::{Tongue, here};
use gpui_kit::test::TestWindowExt as _;
use gpui_kit::{TestAppContext, px, size};

use crate::editor_merge::{Bench, LEFT, two_branches};
use crate::support::review::FILE;
use crate::support::{open, wait_and_tell};

const OTHER: &str = "theirs";

impl Bench<'_> {
    fn reads_at(&mut self, file: &str, wanted: &str) {
        let path = self.desk.repo.root.join(file);
        self.desk.cockpit.update(self.cx, |cockpit, cx| {
            cockpit.open_at(path, None, cx);
        });
        wait_and_tell(self.cx, wanted, |cx| {
            cx.update(|window, _| {
                let reason = window.try_find(ids::CODE_REASON);
                let said = reason.and_then(|reason| reason.label().map(str::to_owned));
                (said.as_deref() != Some(wanted)).then(|| format!("{said:?}"))
            })
        });
    }
}

#[gpui_kit::test]
fn a_branch_is_told_as_a_place_in_a_real_merge(cx: &mut TestAppContext) {
    let _here = here(Tongue::Russian);
    let (shell, cx) = open(cx, None);
    let mut bench = two_branches(&shell, cx);
    bench.cx.simulate_resize(size(px(1000.), px(744.)));
    bench.desk.cockpit.update(bench.cx, |cockpit, cx| {
        cockpit.show_panel(PanelTab::Changes, cx);
    });
    bench.acts(GitAction::MergeHere(OTHER.to_owned()));
    bench
        .desk
        .wait_for(bench.cx, "the merge", |view| view.merging.is_some());
    bench.reads_at(LEFT, "В theirs файл удалён, у вас изменён.");
    bench.reads_at(FILE, "В theirs изменены те же строки. Ваш текст не тронут.");
}
