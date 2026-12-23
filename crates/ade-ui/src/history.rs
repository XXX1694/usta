use std::cell::RefCell;
use std::rc::Rc;
use std::sync::Arc;

use gpui_kit::{App, Entity, Window};

use crate::cockpit::{Cockpit, Door};
use crate::quit;
use crate::storage::{Keeper, Opening, Shut, Stored};
use crate::toasts::{self, Toast};

const KEPT_ASIDE: &str = "Your old history is kept";

pub type Kept = Rc<RefCell<Option<Arc<Stored>>>>;

pub fn settle(
    cockpit: &Entity<Cockpit>,
    opened: Result<Stored, Shut>,
    keeper: Keeper,
    kept: &Kept,
    window: &mut Window,
    cx: &mut App,
) {
    match opened {
        Ok(stored) => {
            let (store, outage) = (Arc::clone(&stored.store), stored.recorder.outage());
            cockpit.update(cx, |cockpit, cx| {
                cockpit.history_opens(outage, cx);
                cockpit.use_store(store, cx);
            });
            let stored = Arc::new(stored);
            quit::save_first(Arc::clone(&stored), cx);
            kept.replace(Some(stored));
        }
        Err(shut) => {
            tracing::error!(said = %shut.said, "the store is not available");
            let door = door(cockpit, keeper, kept, window);
            cockpit.update(cx, |cockpit, cx| cockpit.history_is_shut(shut, door, cx));
        }
    }
}

fn door(cockpit: &Entity<Cockpit>, keeper: Keeper, kept: &Kept, window: &Window) -> Door {
    let (cockpit, kept, handle) = (cockpit.downgrade(), Rc::clone(kept), window.window_handle());
    Rc::new(move |opening, cx| {
        let (cockpit, keeper, kept) = (cockpit.clone(), keeper.clone(), Rc::clone(&kept));
        cx.spawn(async move |cx| {
            let (opened, aside) = match opening {
                Opening::Again => (keeper.open().await, None),
                Opening::Anew => match keeper.begin_anew().await {
                    Ok((stored, aside)) => (Ok(stored), Some(aside)),
                    Err(shut) => (Err(shut), None),
                },
            };
            handle
                .update(cx, |_, window, cx| {
                    let Some(cockpit) = cockpit.upgrade() else {
                        return;
                    };
                    settle(&cockpit, opened, keeper, &kept, window, cx);
                    if let Some(aside) = aside {
                        let name = aside.file_name().unwrap_or_default().to_string_lossy();
                        let toast = Toast::info(name.into_owned())
                            .title(KEPT_ASIDE)
                            .key(KEPT_ASIDE)
                            .on_click(move |_, cx| cx.reveal_path(&aside));
                        toasts::push(toast, window, cx);
                    }
                })
                .ok();
        })
        .detach();
    })
}
