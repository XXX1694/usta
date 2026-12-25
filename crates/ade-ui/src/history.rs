use std::cell::RefCell;
use std::path::PathBuf;
use std::rc::Rc;
use std::sync::Arc;

use ade_words as say;
use gpui_kit::{AnyWindowHandle, App, AsyncApp, Entity, WeakEntity, Window};

use crate::closed;
use crate::cockpit::{Cockpit, Door};
use crate::quit;
use crate::release;
use crate::storage::{Keeper, Opening, Shut, Stored};
use crate::toasts::{self, Toast};

pub type Kept = Rc<RefCell<Option<Arc<Stored>>>>;

pub fn settle(
    cockpit: &Entity<Cockpit>,
    opened: Result<Stored, Shut>,
    keeper: Keeper,
    kept: &Kept,
    window: &mut Window,
    cx: &mut App,
) {
    let door = Gate {
        cockpit: cockpit.downgrade(),
        keeper,
        kept: Rc::clone(kept),
        window: window.window_handle(),
    }
    .door();
    match opened {
        Ok(stored) => {
            let (store, outage) = (Arc::clone(&stored.store), stored.recorder.outage());
            let (host, writes) = (stored.recorder.host(), stored.recorder.writes());
            cockpit.update(cx, |cockpit, cx| {
                cockpit.reads_after(writes);
                cockpit.history_opens(outage, door, cx);
                cockpit.use_store(store, cx);
                if let Some(host) = host {
                    cockpit.finds_what_runs_at(&host, window, cx);
                    cockpit.write_at_the_host(host, cx);
                }
            });
            if let Some(aside) = stored.aside.clone() {
                say_where_the_old_one_is(aside, window, cx);
            }
            let stored = Arc::new(stored);
            quit::save_first(Arc::clone(&stored), cx);
            kept.replace(Some(stored));
            release::has_its_history(cx);
        }
        Err(shut) => {
            tracing::error!(kind = ?shut.trouble, "the store is not available");
            cockpit.update(cx, |cockpit, cx| cockpit.history_is_shut(shut, door, cx));
        }
    }
}

fn say_where_the_old_one_is(aside: PathBuf, window: &mut Window, cx: &mut App) {
    let name = aside.file_name().unwrap_or_default().to_string_lossy();
    let toast = Toast::info(name.into_owned())
        .title(say::window::history_from_before_is())
        .key(say::window::history_from_before_is())
        .on_click(move |_, cx| cx.reveal_path(&aside));
    toasts::push(toast, window, cx);
}

#[derive(Clone)]
struct Gate {
    cockpit: WeakEntity<Cockpit>,
    keeper: Keeper,
    kept: Kept,
    window: AnyWindowHandle,
}

impl Gate {
    fn door(self) -> Door {
        Rc::new(move |opening, cx| {
            let gate = self.clone();
            let at_work = self.kept.borrow().clone();
            cx.spawn(async move |cx| match at_work {
                Some(stored) => gate.change_at_work(&stored, cx).await,
                None => gate.open(opening, cx).await,
            })
            .detach();
        })
    }

    async fn open(self, opening: Opening, cx: &mut AsyncApp) {
        let opened = match opening {
            Opening::Again => self.keeper.open().await,
            Opening::WithANewHost => {
                let is_for_good = !closed::agents_outlive_the_window();
                if self.keeper.ends_its_host(is_for_good).await && is_for_good {
                    cx.update(|cx| cx.restart());
                    return;
                }
                self.keeper.open().await
            }
            Opening::Anew => self.keeper.begin_anew().await,
            Opening::Back(copy) => self.keeper.go_back(copy).await,
        };
        let Gate {
            cockpit,
            keeper,
            kept,
            window,
        } = self;
        window
            .update(cx, |_, window, cx| {
                if let Some(cockpit) = cockpit.upgrade() {
                    settle(&cockpit, opened, keeper, &kept, window, cx);
                }
            })
            .ok();
    }

    async fn change_at_work(self, stored: &Stored, cx: &mut AsyncApp) {
        let held = self.cockpit.read_with(cx, |cockpit, _| cockpit.all_held());
        let Ok(held) = held else {
            return;
        };
        let store = Arc::clone(&stored.store);
        let changed = self.keeper.change_at_work(store, held).await;
        self.window
            .update(cx, |_, window, cx| {
                let Some(cockpit) = self.cockpit.upgrade() else {
                    return;
                };
                match changed {
                    Ok(aside) => {
                        cockpit.update(cx, |cockpit, cx| cockpit.history_was_changed(cx));
                        if let Some(aside) = aside {
                            say_where_the_old_one_is(aside, window, cx);
                        }
                    }
                    Err(shut) => {
                        tracing::error!(kind = ?shut.trouble, "a new history could not begin");
                        cockpit.update(cx, |cockpit, cx| {
                            cockpit.history_stays_as_it_is(shut.trouble, cx);
                        });
                    }
                }
            })
            .ok();
    }
}
