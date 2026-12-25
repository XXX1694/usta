use std::io::Read as _;
use std::sync::Arc;
use std::time::{Duration, Instant};

use ade_core::time;
use anyhow::{Context as _, Result, bail};
use chrono::{DateTime, TimeDelta, Utc};
use gpui_kit::driver::Session;
use gpui_kit::{
    AnyWindowHandle, App, AsyncApp, BackgroundExecutor, ExternalPaths, FileDropEvent,
    PlatformInput, point, px,
};
use serde_json::{Value, json};

use super::clock::Clock;
use super::film::Film;
use super::order::{Carry, Order, orders};
use crate::stage;

const STANDARD_INPUT: &str = "-";
const PUMP: &str = "frame 1";
const ASIDE: &str = "move 1 1";
const RESIZE: &str = "resize ";
const PICTURE: &str = "screenshot ";
const BARS_REST: Duration = Duration::from_millis(2_100);
const BARS_FADE: Duration = Duration::from_millis(700);
const BARS_FRAME: Duration = Duration::from_millis(16);
const COARSE: Duration = Duration::from_millis(50);
const LOOK: Duration = Duration::from_millis(1);
const CALM: usize = 2;
const PATIENCE: Duration = Duration::from_secs(5);
const GIFT_HANGS: Duration = Duration::from_millis(600);
const OPENING: Duration = Duration::from_secs(15);

pub struct Script {
    orders: Vec<(String, Order)>,
    clock: Arc<Clock>,
    real: BackgroundExecutor,
}

impl Script {
    pub fn read(from: &str, clock: Arc<Clock>, real: BackgroundExecutor) -> Result<Self> {
        let mut text = String::new();
        if from == STANDARD_INPUT {
            std::io::stdin()
                .read_to_string(&mut text)
                .context("reading the script from the standard input")?;
        } else {
            text = std::fs::read_to_string(from).with_context(|| format!("reading {from}"))?;
        }
        Ok(Self {
            orders: orders(&text)?,
            clock,
            real,
        })
    }

    pub fn play(self, cx: &mut App) {
        let held = time::held();
        cx.spawn(async move |cx| {
            let Self {
                orders,
                clock,
                real,
            } = self;
            let played = match opened(&real, cx).await {
                Some(window) => {
                    let mut operator = Operator::new(window, clock, real, held);
                    operator.ready(cx).await;
                    operator.carry_out(orders, cx).await
                }
                None => {
                    eprintln!("usta: no window opened for the script");
                    false
                }
            };
            cx.update(|cx| {
                if !played {
                    cx.on_app_quit(|_| async { std::process::exit(1) }).detach();
                }
                cx.quit();
            });
        })
        .detach();
    }
}

async fn opened(real: &BackgroundExecutor, cx: &mut AsyncApp) -> Option<AnyWindowHandle> {
    let began = Instant::now();
    while began.elapsed() < OPENING {
        if let Some(window) = cx.update(|cx| cx.windows().first().copied()) {
            return Some(window);
        }
        real.timer(LOOK).await;
    }
    None
}

struct Operator {
    window: AnyWindowHandle,
    session: Session,
    clock: Arc<Clock>,
    real: BackgroundExecutor,
    held: Option<DateTime<Utc>>,
    film: Option<(Film, Duration)>,
}

impl Operator {
    fn new(
        window: AnyWindowHandle,
        clock: Arc<Clock>,
        real: BackgroundExecutor,
        held: Option<DateTime<Utc>>,
    ) -> Self {
        let mut session = Session::new();
        session.add_window(window);
        Self {
            window,
            session,
            clock,
            real,
            held,
            film: None,
        }
    }

    async fn ready(&mut self, cx: &mut AsyncApp) {
        self.settle(cx).await;
        self.kit(ASIDE, cx);
        let began = Instant::now();
        while began.elapsed() < OPENING {
            let ready =
                cx.update(|cx| stage::current(cx).is_none_or(|stage| stage.read(cx).is_ready(cx)));
            self.kit(PUMP, cx);
            self.settle(cx).await;
            if ready {
                return;
            }
        }
    }

    async fn carry_out(&mut self, orders: Vec<(String, Order)>, cx: &mut AsyncApp) -> bool {
        let mut passed = true;
        for (line, order) in orders {
            if matches!(order, Order::Quit) {
                break;
            }
            let reply = match self.obey(order, cx).await {
                Ok(reply) => reply,
                Err(error) => {
                    passed = false;
                    json!({ "ok": false, "error": format!("{error:#}"), "line": line }).to_string()
                }
            };
            println!("{reply}");
        }
        if self.film.is_some()
            && let Err(error) = self.stop()
        {
            eprintln!("usta: {error:#}");
            passed = false;
        }
        passed
    }

    async fn obey(&mut self, order: Order, cx: &mut AsyncApp) -> Result<String> {
        let mut said = json!({ "ok": true });
        match order {
            Order::Wait(span) => {
                self.pass(span, cx).await?;
                said["at_ms"] = json!(self.clock.passed().as_millis());
            }
            Order::Rest(span) => {
                let began = Instant::now();
                while began.elapsed() < span {
                    self.pass(COARSE, cx).await?;
                    self.real.timer(COARSE).await;
                }
            }
            Order::Next(count) => {
                for _ in 0..count {
                    self.cue(cx)?;
                    self.settle(cx).await;
                }
            }
            Order::Repeat(count, line) => {
                for _ in 0..count {
                    self.kit_line(&line, cx).await?;
                    self.pass(self.beat(), cx).await?;
                }
            }
            Order::Type { delay, text } => {
                for letter in text.chars() {
                    self.kit_line(&format!("type {}", quoted(letter)), cx)
                        .await?;
                    self.pass(delay, cx).await?;
                }
            }
            Order::Start(film) => {
                if self.film.is_some() {
                    bail!("a recording is already running");
                }
                self.let_the_bars_fade(cx).await;
                said["file"] = json!(film.file());
                self.film = Some((film, self.clock.passed()));
            }
            Order::Stop => {
                let frames = self.stop()?;
                said["frames"] = json!(frames);
            }
            Order::Kit(line) => {
                if line.starts_with(PICTURE) && self.film.is_none() {
                    self.let_the_bars_fade(cx).await;
                }
                return self.kit_line(&line, cx).await;
            }
            Order::Carry(carry) => self.carry(carry, cx).await?,
            Order::Quit => {}
        }
        Ok(said.to_string())
    }

    async fn carry(&mut self, carry: Carry, cx: &mut AsyncApp) -> Result<()> {
        let tell = |event: FileDropEvent, cx: &mut AsyncApp| {
            self.window
                .update(cx, |_, window, cx| {
                    window.dispatch_event(PlatformInput::FileDrop(event), cx);
                })
                .context("the window has closed")
        };
        match carry {
            Carry::Over(x, y, files) => {
                let position = point(px(x), px(y));
                if !files.is_empty() {
                    let paths = ExternalPaths(files.into());
                    tell(FileDropEvent::Entered { position, paths }, cx)?;
                }
                tell(FileDropEvent::Pending { position }, cx)?;
            }
            Carry::LetGo => {
                let position = self
                    .window
                    .update(cx, |_, window, _| window.mouse_position())
                    .context("the window has closed")?;
                tell(FileDropEvent::Submit { position }, cx)?;
                tell(FileDropEvent::Exited, cx)?;
            }
            Carry::Away => tell(FileDropEvent::Exited, cx)?,
            #[cfg(target_os = "macos")]
            Carry::Gift(x, y, kind, file) => {
                let gift = self
                    .window
                    .update(cx, |_, window, _| {
                        super::gift::Gift::new(window, (x, y), &kind, &file)
                    })
                    .context("the window has closed")??;
                if !gift.comes() {
                    bail!("the window refuses it");
                }
                self.pass(GIFT_HANGS, cx).await?;
                if !gift.drops() {
                    bail!("the window did not take it");
                }
            }
            #[cfg(not(target_os = "macos"))]
            Carry::Gift(..) => bail!("a gift needs macOS"),
        }
        self.settle(cx).await;
        Ok(())
    }

    fn stop(&mut self) -> Result<u32> {
        let (film, _) = self.film.take().context("no recording is running")?;
        let frames = film.frames();
        film.finish()?;
        Ok(frames)
    }

    fn cue(&self, cx: &mut AsyncApp) -> Result<()> {
        cx.update(|cx| {
            let stage = stage::current(cx).context("only a scene has a next step: use --scene")?;
            if !stage.update(cx, |stage, cx| stage.cue(cx)) {
                bail!("this scene has no steps left");
            }
            Ok(())
        })
    }

    fn beat(&self) -> Duration {
        match &self.film {
            Some((film, _)) => Duration::from_secs(1) / film.rate(),
            None => Duration::from_secs(1) / 60,
        }
    }

    async fn pass(&mut self, span: Duration, cx: &mut AsyncApp) -> Result<()> {
        let Some((film, _)) = &self.film else {
            let until = self.clock.passed() + span;
            while self.clock.passed() < until {
                let next = (self.clock.passed() + COARSE).min(until);
                self.frame(next, cx).await;
            }
            return Ok(());
        };
        let rate = film.rate();
        let frames = (span.as_secs_f64() * f64::from(rate)).round() as u32;
        for _ in 0..frames {
            let Some((film, began)) = &self.film else {
                break;
            };
            let next = *began + Duration::from_secs(1) * (film.frames() + 1) / rate;
            self.frame(next, cx).await;
            self.shoot(cx)?;
        }
        Ok(())
    }

    async fn frame(&mut self, at: Duration, cx: &mut AsyncApp) {
        stage::pass(at.saturating_sub(self.clock.passed()));
        self.clock.move_to(at);
        if let Some(held) = self.held {
            let passed = TimeDelta::from_std(at).unwrap_or_default();
            time::hold_for_all(held + passed);
        }
        self.settle(cx).await;
        self.kit(PUMP, cx);
    }

    fn shoot(&mut self, cx: &mut AsyncApp) -> Result<()> {
        let (picture, scale) = self
            .window
            .update(cx, |_, window, _| {
                (window.render_to_image(), window.scale_factor())
            })
            .context("the window has closed")?;
        let Some((film, _)) = &mut self.film else {
            return Ok(());
        };
        film.take(&picture?, scale)
    }

    async fn settle(&self, cx: &mut AsyncApp) {
        let began = Instant::now();
        let mut calm = 0;
        while calm < CALM && began.elapsed() < PATIENCE {
            self.real.timer(LOOK).await;
            let still =
                cx.update(|cx| stage::current(cx).is_none_or(|on| on.read(cx).is_settled(cx)));
            calm = if still && self.clock.is_idle() {
                calm + 1
            } else {
                0
            };
        }
    }

    async fn let_the_bars_fade(&mut self, cx: &mut AsyncApp) {
        self.settle(cx).await;
        self.kit(PUMP, cx);
        self.real.timer(BARS_REST).await;
        let began = Instant::now();
        while began.elapsed() < BARS_FADE {
            self.kit(PUMP, cx);
            self.real.timer(BARS_FRAME).await;
        }
        self.settle(cx).await;
    }

    fn kit(&mut self, line: &str, cx: &mut AsyncApp) -> Option<String> {
        cx.update(|cx| self.session.execute(line, cx))
    }

    async fn kit_line(&mut self, line: &str, cx: &mut AsyncApp) -> Result<String> {
        self.settle(cx).await;
        let reply = self.kit(line, cx).unwrap_or_default();
        self.settle(cx).await;
        if line.starts_with(RESIZE) {
            self.kit(ASIDE, cx);
        }
        let told: Value = serde_json::from_str(&reply).unwrap_or_default();
        if told["ok"] == json!(false) {
            bail!("{}", told["error"].as_str().unwrap_or(&reply));
        }
        Ok(reply)
    }
}

fn quoted(letter: char) -> String {
    json!(letter.to_string()).to_string()
}
