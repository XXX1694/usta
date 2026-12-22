use std::sync::Arc;

use ade_core::{SessionId, Surface};
use ade_devices::live::{Pace, Picture, Pixels};
use ade_devices::{Frame, FrameFormat};
use ade_mcp::{ScreenView, Viewport};
use gpui_kit::component::{ActiveTheme, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{
    AnyElement, Context, RenderImage, SharedString, Task, TestSupportExt, Window, div, img,
};

use super::Panel;
use super::preview::Stage;
use super::run_control::RunControl;
use super::touch::{self, Gesture};
use crate::cockpit::{PanelTab, surface_of};
use crate::ids;
use crate::tokens::{Type, space, width};
use crate::widgets::empty_state;

const NO_SIMULATOR: &str = "No simulator is running";
const NO_EMULATOR: &str = "No emulator is running";
const WAITING: &str =
    "Its screen shows here, live, when the agent starts it with Usta's device tools.";

pub(super) struct Live {
    session: SessionId,
    viewport: Viewport,
    screens: Vec<LiveScreen>,
    _lineup: Task<()>,
}

struct LiveScreen {
    id: String,
    platform: &'static str,
    label: String,
    view: ScreenView,
    picture: Option<Arc<RenderImage>>,
    gesture: Arc<Gesture>,
    _feed: Task<()>,
    _trouble: Task<()>,
}

impl Drop for LiveScreen {
    fn drop(&mut self) {
        self.view.live().pace(Pace::Paused);
    }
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

fn image_of(picture: &Picture) -> Option<Arc<RenderImage>> {
    match &picture.pixels {
        Pixels::Encoded(frame) => decode(frame),
        _ => None,
    }
}

fn shown_on(platform: &str, surface: Option<Surface>) -> bool {
    match (surface_of(platform), surface) {
        (Some(own), Some(shown)) => own == shown,
        _ => false,
    }
}

fn platform_name(platform: &str) -> &str {
    match platform {
        "ios" => "iOS",
        "android" => "Android",
        "web" => "Web",
        other => other,
    }
}

impl Panel {
    pub(super) fn follow_device(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let view = self.cockpit.read(cx);
        let shown = view.panel_tab() == PanelTab::Preview && view.panel_shown();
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
            if let Some(session) = wanted {
                self.regroup(session, window, cx);
            }
        }
        if let Some(live) = &self.live {
            for screen in &live.screens {
                let pace = if shown_on(screen.platform, surface) {
                    Pace::Full
                } else {
                    Pace::Paused
                };
                screen.view.live().pace(pace);
            }
        }
    }

    fn leave_device(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(live) = self.live.take() else {
            return;
        };
        for mut screen in live.screens {
            if let Some(picture) = screen.picture.take() {
                cx.drop_image(picture, Some(window));
            }
        }
    }

    fn face_device(
        &mut self,
        session: SessionId,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Option<Live> {
        let viewport = self.cockpit.read(cx).viewport(session)?;
        let mut lineup = viewport.lineup();
        let watcher = cx.spawn_in(window, async move |this, cx| {
            while lineup.changed().await {
                let moved = this.update_in(cx, |this, window, cx| {
                    this.regroup(session, window, cx);
                    this.follow_device(window, cx);
                });
                if moved.is_err() {
                    break;
                }
            }
        });
        Some(Live {
            session,
            viewport,
            screens: Vec::new(),
            _lineup: watcher,
        })
    }

    fn regroup(&mut self, session: SessionId, window: &mut Window, cx: &mut Context<Self>) {
        let Some(live) = self.live.as_mut().filter(|live| live.session == session) else {
            return;
        };
        let views = live.viewport.screens();
        let mut kept = Vec::new();
        for mut screen in std::mem::take(&mut live.screens) {
            if views.iter().any(|view| view.id() == screen.id) {
                kept.push(screen);
            } else if let Some(picture) = screen.picture.take() {
                cx.drop_image(picture, Some(window));
            }
        }
        let mut ordered = Vec::new();
        for view in views {
            let at = kept.iter().position(|screen| screen.id == view.id());
            match at {
                Some(at) => ordered.push(kept.remove(at)),
                None => ordered.push(Self::feed(session, view, window, cx)),
            }
        }
        if let Some(live) = self.live.as_mut().filter(|live| live.session == session) {
            live.screens = ordered;
        }
        cx.notify();
    }

    fn feed(
        session: SessionId,
        view: ScreenView,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> LiveScreen {
        let id = view.id().to_owned();
        let shown_id = id.clone();
        let mut pictures = view.live().pictures();
        let feed = cx.spawn_in(window, async move |this, cx| {
            loop {
                let latest = pictures.borrow_and_update().clone();
                let picture = match latest {
                    Some(latest) => {
                        let decoded = cx.background_spawn(async move { image_of(&latest) }).await;
                        decoded.map(Some)
                    }
                    None => Some(None),
                };
                if let Some(picture) = picture {
                    let shown = this.update_in(cx, |this, window, cx| {
                        this.show_frame(session, &shown_id, picture, window, cx);
                    });
                    if shown.is_err() {
                        break;
                    }
                }
                if pictures.changed().await.is_err() {
                    break;
                }
            }
        });
        LiveScreen {
            id,
            platform: view.platform(),
            label: view.label().to_owned(),
            _trouble: touch::say_trouble(view.live().hand(), window, cx),
            view,
            picture: None,
            gesture: Arc::default(),
            _feed: feed,
        }
    }

    fn show_frame(
        &mut self,
        session: SessionId,
        id: &str,
        picture: Option<Arc<RenderImage>>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let screen = self
            .live
            .as_mut()
            .filter(|live| live.session == session)
            .and_then(|live| live.screens.iter_mut().find(|screen| screen.id == id));
        let replaced = match screen {
            Some(screen) => std::mem::replace(&mut screen.picture, picture),
            None => picture,
        };
        if let Some(replaced) = replaced {
            cx.drop_image(replaced, Some(window));
        }
        cx.notify();
    }

    pub fn has_frame(&self, session: SessionId) -> bool {
        self.live
            .as_ref()
            .filter(|live| live.session == session)
            .is_some_and(|live| live.screens.iter().any(|screen| screen.picture.is_some()))
    }

    pub fn shown_screens(&self, session: SessionId) -> usize {
        self.live
            .as_ref()
            .filter(|live| live.session == session)
            .map_or(0, |live| {
                live.screens
                    .iter()
                    .filter(|screen| screen.picture.is_some())
                    .count()
            })
    }
}

pub(super) fn screen(
    panel: &Panel,
    session: SessionId,
    surface: Surface,
    cx: &Context<Panel>,
) -> Option<AnyElement> {
    let live = panel.live.as_ref().filter(|live| live.session == session)?;
    let shown: Vec<(&LiveScreen, Arc<RenderImage>)> = live
        .screens
        .iter()
        .filter(|screen| shown_on(screen.platform, Some(surface)))
        .filter_map(|screen| Some((screen, screen.picture.clone()?)))
        .collect();
    if shown.is_empty() {
        return None;
    }
    let theme = cx.theme();
    let captioned = shown.len() > 1;
    Some(
        h_flex()
            .id(ids::PREVIEW_FRAME)
            .size_full()
            .gap(space::S3)
            .p(space::S3)
            .overflow_hidden()
            .children(
                shown
                    .into_iter()
                    .enumerate()
                    .map(|(index, (screen, picture))| {
                        let caption = SharedString::from(format!(
                            "{} · {}",
                            platform_name(screen.platform),
                            screen.label
                        ));
                        v_flex()
                            .flex_1()
                            .min_w_0()
                            .h_full()
                            .gap(space::S2)
                            .when(captioned, |column| {
                                column.child(
                                    div()
                                        .flex_none()
                                        .type_meta()
                                        .truncate()
                                        .text_center()
                                        .text_color(theme.muted_foreground)
                                        .child(caption),
                                )
                            })
                            .child(
                                div()
                                    .relative()
                                    .flex_1()
                                    .min_h_0()
                                    .child(
                                        img(picture.clone())
                                            .id(ids::preview_screen(index))
                                            .absolute()
                                            .top_0()
                                            .left_0()
                                            .size_full()
                                            .test_support(),
                                    )
                                    .child(touch::layer(
                                        index,
                                        screen.view.clone(),
                                        &picture,
                                        Arc::clone(&screen.gesture),
                                    )),
                            )
                            .children(screen.view.live().hand().trouble().borrow().clone().map(
                                |failure| {
                                    div()
                                        .flex_none()
                                        .type_meta()
                                        .text_center()
                                        .text_color(theme.danger)
                                        .child(SharedString::from(format!(
                                            "The touch did not reach the device: {failure}"
                                        )))
                                },
                            ))
                    }),
            )
            .test_support()
            .into_any_element(),
    )
}

pub(super) fn waiting(
    surface: Surface,
    run: &RunControl,
    cx: &Context<Panel>,
    panel: &Panel,
) -> Stage {
    let title = match surface {
        Surface::IosSim => NO_SIMULATOR,
        _ => NO_EMULATOR,
    };
    let missing = panel
        .cockpit
        .read(cx)
        .missing_device(surface)
        .map(str::to_owned);
    let runs_here = !run.is_running() && missing.is_none();
    let note = missing.is_none().then(|| WAITING.into());
    let help = match missing {
        Some(missing) => Some(
            div()
                .id(ids::PREVIEW_MISSING)
                .max_w(width::NOTE)
                .type_meta()
                .text_color(cx.theme().muted_foreground)
                .child(missing)
                .test_support()
                .into_any_element(),
        ),
        None => runs_here.then(|| run.button()),
    };
    Stage {
        body: empty_state(title, note, help, cx).into_any_element(),
        runs_here,
    }
}
