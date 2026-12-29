use gpui_kit::{Context, Entity, Task};

use crate::cockpit::{CenterView, Cockpit};
use crate::shell::Shell;
use crate::sidebar::Sidebar;
use crate::tokens::motion;

pub(crate) fn kept_fresh(
    cockpit: &Entity<Cockpit>,
    sidebar: &Entity<Sidebar>,
    cx: &Context<Shell>,
) -> Task<()> {
    let (cockpit, sidebar) = (cockpit.clone(), sidebar.clone());
    cx.spawn(async move |shell, cx| {
        loop {
            cx.background_executor().timer(motion::AGES).await;
            let told = shell.update(cx, |_, cx| {
                let view = cockpit.read(cx);
                let (lists, at_home) = (view.projects_open(), view.view() == CenterView::Home);
                if lists {
                    sidebar.update(cx, |_, cx| cx.notify());
                }
                if at_home {
                    cx.notify();
                }
            });
            if told.is_err() {
                return;
            }
        }
    })
}
