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
                if view.fit().sidebar {
                    sidebar.update(cx, |_, cx| cx.notify());
                } else if view.view() == CenterView::Home {
                    cx.notify();
                }
            });
            if told.is_err() {
                return;
            }
        }
    })
}
