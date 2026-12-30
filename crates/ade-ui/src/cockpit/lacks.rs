use std::collections::HashMap;
use std::time::Duration;

use ade_core::Surface;
use ade_devices::{
    Lack, android_studio, has_homebrew, lacks_for_android, lacks_for_ios, lacks_for_web,
};
use gpui_kit::{AppContext as _, Context, Task};

use super::{Cockpit, PanelTab};
use crate::fault::{Around, Fault, about_lack};
use crate::sight;

const LOOKS_EVERY: Duration = Duration::from_secs(5);

#[derive(Default)]
pub(super) struct Lacks {
    probes: bool,
    known: HashMap<Surface, Lack>,
    around: Around,
    looking: Option<(Surface, Task<()>)>,
}

fn look_for(surface: Surface) -> (Option<Lack>, Around) {
    let lack = match surface {
        Surface::IosSim => lacks_for_ios(),
        Surface::Android => lacks_for_android(),
        Surface::Web => lacks_for_web(),
        Surface::Runtime => None,
    };
    let around = Around {
        has_homebrew: has_homebrew(),
        android_studio: android_studio(),
    };
    (lack, around)
}

impl Lacks {
    pub(super) fn may_look(&self) -> bool {
        self.probes
    }
}

impl Cockpit {
    pub fn may_look_for_devices(&mut self) {
        self.lacks.probes = true;
    }

    fn shows(&self, surface: Surface) -> bool {
        let shown = self.panel_tab() == PanelTab::Preview && self.panel_shown();
        shown && self.active_surface() == Some(surface)
    }

    pub fn look_while_shown(&mut self, shown: Option<Surface>, cx: &mut Context<Self>) {
        let wanted = shown.filter(|surface| self.lacks.probes && *surface != Surface::Runtime);
        if self.lacks.looking.as_ref().map(|(surface, _)| *surface) == wanted {
            return;
        }
        self.lacks.looking = wanted.map(|surface| {
            let looking = cx.spawn(async move |this, cx| {
                loop {
                    let seen = cx.background_spawn(async move { look_for(surface) }).await;
                    let goes_on = this.update(cx, |this, cx| {
                        let lacks = seen.0.is_some();
                        this.learn_lack(surface, seen.0, seen.1, cx);
                        lacks && this.shows(surface)
                    });
                    if !goes_on.unwrap_or(false) {
                        break;
                    }
                    cx.background_executor().timer(LOOKS_EVERY).await;
                    cx.update(sight::returns).await;
                }
                this.update(cx, |this, _| {
                    if !this.shows(surface) {
                        this.lacks.looking = None;
                    }
                })
                .ok();
            });
            (surface, looking)
        });
    }

    fn learn_lack(
        &mut self,
        surface: Surface,
        lack: Option<Lack>,
        around: Around,
        cx: &mut Context<Self>,
    ) {
        let known = match lack {
            Some(lack) => self.lacks.known.insert(surface, lack),
            None => self.lacks.known.remove(&surface),
        };
        let is_news = known != lack || self.lacks.around != around;
        self.lacks.around = around;
        if is_news {
            cx.notify();
        }
    }

    pub fn use_lack(&mut self, surface: Surface, lack: Option<Lack>, cx: &mut Context<Self>) {
        self.learn_lack(surface, lack, Around::default(), cx);
    }

    pub fn fault_of_device(&self, surface: Surface) -> Option<Fault> {
        let lack = self.lacks.known.get(&surface)?;
        Some(about_lack(*lack, &self.lacks.around))
    }
}
