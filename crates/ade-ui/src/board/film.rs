use std::path::PathBuf;
use std::sync::Arc;
use std::time::{Duration, Instant};

use ade_words as say;
use gpui_kit::assets::IconName;
use gpui_kit::component::button::Button;
use gpui_kit::component::{ActiveTheme, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{App, Context, EventEmitter, RenderImage, Role, Task, TestSupportExt, Window, div};

use super::pictures::{Reel, Still, reel, still};
use crate::glass::{Print, flat};
use crate::home::leaf::progress_rule;
use crate::tokens::waits;
use crate::tokens::{Type, board, press, size, space};
use crate::widgets::inline_icon;
use crate::words::Words as _;
use crate::{ids, motion};

#[derive(Clone, Copy, Debug, PartialEq)]
enum Reeling {
    Rests,
    Loads,
    Runs { since: Instant, from: Duration },
    Paused { at: Duration },
}

pub struct Film {
    lane: usize,
    platform: String,
    name: String,
    still: Option<Still>,
    file: Option<PathBuf>,
    reel: Option<Reel>,
    reeling: Reeling,
    trouble: Option<String>,
    _still: Task<()>,
    loading: Option<Task<()>>,
}

pub struct Evidence {
    pub lane: usize,
    pub platform: String,
    pub name: String,
    pub still: Option<PathBuf>,
    pub film: Option<PathBuf>,
    pub unseen: Option<String>,
}

pub struct Played;

impl EventEmitter<Played> for Film {}

impl Film {
    pub fn of(evidence: Evidence, cx: &mut Context<Self>) -> Self {
        let Evidence {
            lane,
            platform,
            name,
            still: taken,
            film,
            unseen,
        } = evidence;
        let read = cx.background_spawn(async move { taken.map(|file| still(&file)) });
        let loaded = cx.spawn(async move |this, cx| {
            let read = read.await;
            this.update(cx, |this, cx| {
                match read {
                    Some(Ok(still)) => this.still = Some(still),
                    Some(Err(why)) => {
                        tracing::warn!(why, "a still of a report was not read");
                        this.trouble = Some(say::board::there_is_no_picture().to_owned());
                    }
                    None => {
                        this.trouble =
                            unseen.or_else(|| Some(say::board::there_is_no_picture().to_owned()))
                    }
                }
                cx.notify();
            })
            .ok();
        });
        Self {
            lane,
            platform,
            name,
            still: None,
            file: film,
            reel: None,
            reeling: Reeling::Rests,
            trouble: None,
            _still: loaded,
            loading: None,
        }
    }

    pub fn still(&self) -> Option<(Print, (u32, u32))> {
        let still = self.still.as_ref()?;
        let image = Arc::clone(&still.image);
        Some((Print::Image { image, frame: 0 }, still.size))
    }

    pub fn has_its_still(&self) -> bool {
        self.still.is_some() || self.trouble.is_some()
    }

    pub fn is_running(&self) -> bool {
        matches!(self.reeling, Reeling::Runs { .. })
    }

    pub fn put_away(&mut self, cx: &mut Context<Self>) {
        self.reeling = Reeling::Rests;
        self.loading = None;
        if let Some(reel) = self.reel.take() {
            cx.drop_image(reel.image, None);
        }
        cx.notify();
    }

    pub fn press(&mut self, cx: &mut Context<Self>) {
        cx.emit(Played);
        self.reeling = match self.reeling {
            Reeling::Rests if self.reel.is_none() => {
                self.load(cx);
                Reeling::Loads
            }
            Reeling::Rests => Reeling::Runs {
                since: motion::now(cx),
                from: Duration::ZERO,
            },
            Reeling::Loads => Reeling::Loads,
            Reeling::Runs { .. } => Reeling::Paused { at: self.at(cx) },
            Reeling::Paused { at } => Reeling::Runs {
                since: motion::now(cx),
                from: at,
            },
        };
        cx.notify();
    }

    fn load(&mut self, cx: &mut Context<Self>) {
        let Some(file) = self.file.clone() else {
            return;
        };
        let read = cx.background_spawn(async move { reel(&file) });
        self.loading = Some(cx.spawn(async move |this, cx| {
            let read = read.await;
            this.update(cx, |this, cx| {
                match read {
                    Ok(reel) => {
                        this.reel = Some(reel);
                        this.reeling = Reeling::Runs {
                            since: motion::now(cx),
                            from: Duration::ZERO,
                        };
                    }
                    Err(why) => {
                        tracing::warn!(why, "a film of a report was not read");
                        this.file = None;
                        this.reeling = Reeling::Rests;
                    }
                }
                cx.notify();
            })
            .ok();
        }));
    }

    fn at(&self, cx: &App) -> Duration {
        match self.reeling {
            Reeling::Rests | Reeling::Loads => Duration::ZERO,
            Reeling::Paused { at } => at,
            Reeling::Runs { since, from } => {
                from + motion::now(cx).saturating_duration_since(since)
            }
        }
    }

    fn length(&self) -> Duration {
        let times = self.reel.as_ref().map(|reel| &reel.times);
        let last = times.and_then(|times| times.last()).copied();
        last.unwrap_or_default() + waits::STILL_LAST
    }

    fn frame(&mut self, window: &Window, cx: &App) -> Option<(Arc<RenderImage>, usize)> {
        if matches!(self.reeling, Reeling::Rests | Reeling::Loads) {
            return None;
        }
        let at = self.at(cx);
        if at >= self.length() {
            self.reeling = Reeling::Rests;
            return None;
        }
        if self.is_running() {
            window.request_animation_frame();
        }
        let reel = self.reel.as_ref()?;
        let after = reel.times.partition_point(|time| *time <= at);
        Some((Arc::clone(&reel.image), after.saturating_sub(1)))
    }
}

impl Render for Film {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let running = self.frame(window, cx);
        let size_of_the_still = self.still.as_ref().map(|still| still.size);
        let print = match running {
            Some((image, frame)) => Some(Print::Image { image, frame }),
            None => self.still().map(|(print, _)| print),
        };
        let done = (!matches!(self.reeling, Reeling::Rests | Reeling::Loads))
            .then(|| self.at(cx).as_secs_f32() / self.length().as_secs_f32().max(f32::EPSILON));
        let tall = window.viewport_size().height * board::PICTURE_SHARE;
        let picture = div()
            .id(ids::board_evidence(self.lane))
            .w_full()
            .h(tall.clamp(board::PICTURE.start, board::PICTURE.end))
            .role(Role::Image)
            .aria_label(say::board::when_it_failed(&self.name))
            .child(flat(&self.platform, size_of_the_still, print, cx))
            .test_support();
        let runs = self.is_running();
        let control = self.file.is_some().then(|| {
            let (icon, label) = if runs {
                (IconName::Pause, say::board::pause())
            } else {
                (IconName::Play, say::board::play_seconds_before())
            };
            Button::new(ids::board_film(self.lane))
                .icon(inline_icon(icon))
                .label(if runs {
                    say::board::pause()
                } else {
                    say::board::play()
                })
                .accessibility_label(label)
                .tooltip(label)
                .word(cx.theme().foreground, cx)
                .ml(-press::PAD)
                .loading(self.reeling == Reeling::Loads)
                .on_click(cx.listener(|this, _, _, cx| this.press(cx)))
        });
        let trouble = self.trouble.clone().map(|trouble| {
            div()
                .type_note()
                .text_color(cx.theme().muted_foreground)
                .child(trouble)
        });
        v_flex()
            .w_full()
            .gap(space::S1)
            .child(picture)
            .children(trouble)
            .when(self.file.is_some(), |film| {
                film.child(
                    h_flex()
                        .w_full()
                        .h(size::ROW_SM)
                        .gap(space::S2)
                        .children(control)
                        .child(
                            div()
                                .flex_1()
                                .min_w_0()
                                .child(progress_rule(done, runs, cx)),
                        ),
                )
            })
    }
}
