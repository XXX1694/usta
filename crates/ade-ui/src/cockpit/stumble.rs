use ade_bridge::Falls;
use gpui_kit::{Context, Task};
use tokio::sync::watch;

use super::Cockpit;
use super::keeping::LASTS;
use crate::fault::{Fault, STUMBLE, about_a_stumble};

pub(super) struct Stumble {
    series: u32,
    said: Option<String>,
    _follows: Task<()>,
}

impl Default for Stumble {
    fn default() -> Self {
        Self {
            series: 0,
            said: None,
            _follows: Task::ready(()),
        }
    }
}

impl Stumble {
    pub(super) fn fault(&self) -> Option<Fault> {
        self.said.as_deref().map(about_a_stumble)
    }
}

impl Cockpit {
    pub fn hears_nothing(&mut self, said: String, cx: &mut Context<Self>) {
        self.keeping.deaf = Some(said);
        cx.notify();
    }

    pub fn hears(&mut self, mut falls: watch::Receiver<Falls>, cx: &mut Context<Self>) {
        self.keeping.deaf = None;
        self.keeping.stumble._follows = cx.spawn(async move |this, cx| {
            while falls.changed().await.is_ok() {
                if falls.borrow().is_deaf() {
                    cx.background_executor().timer(LASTS).await;
                }
                let told = falls.borrow_and_update().clone();
                if this
                    .update(cx, |this, cx| this.learn_of_a_fall(&told, cx))
                    .is_err()
                {
                    return;
                }
            }
        });
        cx.notify();
    }

    fn learn_of_a_fall(&mut self, told: &Falls, cx: &mut Context<Self>) {
        self.keeping.deaf = told.is_deaf().then(|| told.said().to_owned());
        if self.keeping.stumble.series != told.series() {
            self.keeping.stumble.series = told.series();
            self.keeping.stumble.said = Some(told.said().to_owned());
            self.keeping.put_away.remove(STUMBLE);
        }
        cx.notify();
    }
}
