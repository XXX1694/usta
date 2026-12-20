use std::sync::Arc;

use ade_core::{SessionId, Surface};
use ade_devices::{Frame, FrameFormat};
use ade_mcp::Viewport;
use gpui_kit::component::{ActiveTheme, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, Context, RenderImage, Task, TestSupportExt, Window, div, img};

use super::Panel;
use crate::cockpit::{PanelTab, surface_of};
use crate::ids;
use crate::tokens::{Type, space, width};

const WAITING_IOS: &str = "The simulator's screen appears here when the agent starts it with \
                           Usta's device tools.";
const WAITING_ANDROID: &str = "The emulator's screen appears here when the agent starts it \
                               with Usta's device tools.";

pub(super) struct Live {
    session: SessionId,
    viewport: Viewport,
    picture: Option<Arc<RenderImage>>,
    _feed: Task<()>,
}

fn decode(frame: &Frame) -> Option<Arc<RenderImage>> {
    let format = match frame.format {
        FrameFormat::Jpeg => image::ImageFormat::Jpeg,
        FrameFormat::Png => image::ImageFormat::Png,
    };
    let mut pixels = image::load_from_memory_with_format(&frame.bytes, format)
        .ok()?
        .into_rgba8();
    for pixel in pixels.as_chunks_mut::<4>().0 {
        pixel.swap(0, 2);
    }
    Some(Arc::new(RenderImage::new(vec![image::Frame::new(pixels)])))
}

impl Panel {
    pub(super) fn follow_device(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let view = self.cockpit.read(cx);
        let shown = view.panel_tab() == PanelTab::Preview && !view.panel_collapsed();
        let wanted = view
            .selected_session()
            .map(|session| session.id)
            .filter(|_| shown);
        let surface = view.active_surface();
        let outlived = self
            .live
            .as_ref()
            .is_some_and(|live| live.viewport.closed());
        if outlived || self.live.as_ref().map(|live| live.session) != wanted {
            self.leave_device(window, cx);
            self.live = wanted.and_then(|session| self.face_device(session, window, cx));
        }
        if let Some(live) = &self.live {
            let facing = live.viewport.platform().and_then(surface_of);
            live.viewport.watch(facing.is_some() && facing == surface);
        }
    }

    fn leave_device(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(picture) = self.live.take().and_then(|live| live.picture) {
            cx.drop_image(picture, Some(window));
        }
    }

    fn face_device(
        &mut self,
        session: SessionId,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Option<Live> {
        let viewport = self.cockpit.read(cx).viewport(session)?;
        let mut frames = viewport.frames();
        let feed = cx.spawn_in(window, async move |this, cx| {
            loop {
                let picture = match frames.latest() {
                    Some(frame) => {
                        let decoded = cx.background_spawn(async move { decode(&frame) }).await;
                        decoded.map(Some)
                    }
                    None => Some(None),
                };
                if let Some(picture) = picture {
                    let shown = this.update_in(cx, |this, window, cx| {
                        this.show_frame(session, picture, window, cx);
                    });
                    if shown.is_err() {
                        break;
                    }
                }
                if !frames.changed().await {
                    break;
                }
            }
        });
        Some(Live {
            session,
            viewport,
            picture: None,
            _feed: feed,
        })
    }

    fn show_frame(
        &mut self,
        session: SessionId,
        picture: Option<Arc<RenderImage>>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let replaced = match self.live.as_mut().filter(|live| live.session == session) {
            Some(live) => std::mem::replace(&mut live.picture, picture),
            None => picture,
        };
        if let Some(replaced) = replaced {
            cx.drop_image(replaced, Some(window));
        }
        cx.notify();
    }

    pub fn has_frame(&self, session: SessionId) -> bool {
        self.picture_of(session).is_some()
    }

    fn picture_of(&self, session: SessionId) -> Option<&Arc<RenderImage>> {
        let live = self.live.as_ref().filter(|live| live.session == session)?;
        live.picture.as_ref()
    }
}

pub(super) fn screen(
    panel: &Panel,
    session: SessionId,
    surface: Surface,
    cx: &Context<Panel>,
) -> Option<AnyElement> {
    let view = panel.cockpit.read(cx);
    if view.device_surface(session) != Some(surface) {
        return None;
    }
    let picture = panel.picture_of(session)?.clone();
    Some(
        div()
            .id(ids::PREVIEW_FRAME)
            .relative()
            .size_full()
            .overflow_hidden()
            .child(
                div()
                    .absolute()
                    .top(space::S3)
                    .bottom(space::S3)
                    .left(space::S3)
                    .right(space::S3)
                    .child(
                        img(picture)
                            .id(ids::PREVIEW_PICTURE)
                            .absolute()
                            .top_0()
                            .left_0()
                            .size_full()
                            .test_support(),
                    ),
            )
            .test_support()
            .into_any_element(),
    )
}

pub(super) fn waiting(surface: Surface, cx: &Context<Panel>, panel: &Panel) -> AnyElement {
    let theme = cx.theme();
    let sentence = match surface {
        Surface::IosSim => WAITING_IOS,
        _ => WAITING_ANDROID,
    };
    let missing = panel
        .cockpit
        .read(cx)
        .missing_device(surface)
        .map(str::to_owned);
    v_flex()
        .size_full()
        .items_center()
        .justify_center()
        .gap(space::S2)
        .p(space::S6)
        .text_center()
        .text_color(theme.muted_foreground)
        .child(div().child(sentence))
        .children(missing.map(|missing| {
            div()
                .id(ids::PREVIEW_MISSING)
                .max_w(width::NOTE)
                .type_meta()
                .child(missing)
                .test_support()
        }))
        .into_any_element()
}
