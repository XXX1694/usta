use ade_core::Lack;
use ade_words as say;
use gpui_kit::component::ActiveTheme;
use gpui_kit::component::button::Button;
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, Context};

use super::ServicesView;
use crate::ids;
use crate::tokens::services;
use crate::widgets::empty_state;
use crate::words::Words as _;

impl ServicesView {
    pub(super) fn lacks(
        &self,
        lack: &Lack,
        opens_its_app: bool,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let is_starting = self.starting.is_some();
        let title = match lack {
            Lack::NoProgram => say::services::docker_is_not_here(),
            Lack::NotRunning if is_starting => say::services::docker_is_starting(),
            Lack::NotRunning => say::services::docker_is_not_running(),
            _ => say::services::docker_does_not_answer(),
        };
        let open = (opens_its_app && !is_starting).then(|| {
            Button::new(ids::OPEN_DOCKER)
                .label(say::services::open_docker())
                .offered(cx.theme().foreground, cx)
                .on_click(cx.listener(|this, _, _, cx| this.open_docker(cx)))
                .into_any_element()
        });
        empty_state(title, open, cx).into_any_element()
    }

    fn open_docker(&mut self, cx: &mut Context<Self>) {
        let Some(finds) = self.cockpit.read(cx).docker() else {
            return;
        };
        let opening = async move { finds().map(|docker| docker.open_its_app()) };
        let opening = cx.background_spawn(opening);
        self.starting = Some(cx.spawn(async move |this, cx| {
            if let Some(Err(lack)) = opening.await {
                tracing::warn!(?lack, "Docker could not be opened");
            } else {
                cx.background_executor()
                    .timer(services::DOCKER_STARTS)
                    .await;
            }
            let _ = this.update(cx, |this, cx| {
                this.starting = None;
                cx.notify();
            });
        }));
        cx.notify();
    }
}
