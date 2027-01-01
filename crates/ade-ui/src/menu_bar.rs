mod arrives;
#[cfg(target_os = "macos")]
mod native;
mod opens;
pub mod says;
pub mod talks;
pub mod unseen;

use std::sync::mpsc::Sender;
use std::thread;

use ade_core::{Prefs, SessionId};
use ade_host::Roll;
use ade_host::lamp::{SHOWN, UNSEEN};
use anyhow::{Context as _, Result};
use gpui_kit::{App, Global};
use tokio::sync::mpsc::unbounded_channel;

pub use self::arrives::opens_on;
pub use self::opens::{Door, SHOW};
use self::talks::{Bar, talks};
use crate::launch::Launch;
use crate::{prefs, storage, tongue};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Lit {
    Shown,
    Unseen,
}

impl Lit {
    pub fn named(name: &str) -> Option<Self> {
        match name {
            SHOWN => Some(Lit::Shown),
            UNSEEN => Some(Lit::Unseen),
            _ => None,
        }
    }

    fn is_seen(self) -> bool {
        self == Lit::Shown && cfg!(target_os = "macos")
    }
}

struct MayBeLit;

impl Global for MayBeLit {}

pub fn may_be_lit(cx: &mut App) {
    cx.set_global(MayBeLit);
}

pub fn is_wanted(cx: &App) -> bool {
    cx.has_global::<MayBeLit>() && prefs::read(cx).shows_a_sign_in_the_menu_bar()
}

struct Told {
    door: Door,
    unseen: Option<Sender<Roll>>,
}

impl Bar for Told {
    fn shows(&mut self, roll: Roll) {
        match &self.unseen {
            Some(tells) => drop(tells.send(roll)),
            #[cfg(target_os = "macos")]
            None => native::shows(roll),
            #[cfg(not(target_os = "macos"))]
            None => {}
        }
    }

    fn opens(&mut self, session: Option<SessionId>) {
        if let Err(error) = self.door.opens(session) {
            tracing::warn!(%error, "Usta does not open from the menu bar");
        }
    }
}

fn goes_out(lit: Lit) {
    #[cfg(target_os = "macos")]
    if lit.is_seen() {
        native::goes_out();
    }
    let _ = lit;
}

fn speaks_as_the_person(launch: &Launch) {
    let chosen = launch.prefs_file().and_then(|file| Prefs::load(&file).ok());
    ade_words::speak(tongue::of_the_person(chosen.and_then(|prefs| prefs.tongue)));
}

fn door_of(launch: &Launch) -> Result<Door> {
    let program = std::env::current_exe().context("finding the program of Usta")?;
    let is_usual = launch.data == storage::default_path();
    let data = launch.data.clone().filter(|_| !is_usual);
    Ok(Door { program, data })
}

pub fn serve(lit: Lit, launch: &Launch) -> Result<()> {
    speaks_as_the_person(launch);
    let _ = tracing_subscriber::fmt()
        .with_writer(std::io::stderr)
        .try_init();
    let (tells, presses) = unbounded_channel();
    let (shows, rolls) = std::sync::mpsc::channel();
    let mut told = Told {
        door: door_of(launch)?,
        unseen: (!lit.is_seen()).then_some(shows),
    };
    let runtime = tokio::runtime::Builder::new_current_thread()
        .build()
        .context("starting the sign of the menu bar")?;
    thread::Builder::new()
        .name("usta-menu-bar".to_owned())
        .spawn(move || {
            let talked = runtime.block_on(async {
                let (from, to) = (tokio::io::stdin(), tokio::io::stdout());
                talks(from, to, presses, &mut told).await
            });
            if let Err(error) = talked {
                tracing::warn!(%error, "the sign of the menu bar lost the host");
            }
            drop(told);
            goes_out(lit);
        })
        .context("starting the sign of the menu bar")?;
    #[cfg(target_os = "macos")]
    if lit.is_seen() {
        return native::burns(tells);
    }
    unseen::burns(&rolls, tells);
    Ok(())
}
