use std::io::{self, Cursor};
use std::path::PathBuf;

use ade_core::SessionId;
use ade_core::pointed::Pointed;
use ade_words as say;
use gpui_kit::{App, AppContext as _, Task};
use image::imageops::{self, FilterType};
use image::{ImageFormat, RgbImage};

use super::Cockpit;

const ASIDE: &str = "usta-demo";
const LONGEST: u32 = 1568;

fn fitted(shot: RgbImage) -> RgbImage {
    let longest = shot.width().max(shot.height());
    if longest <= LONGEST {
        return shot;
    }
    let side = |side: u32| (side * LONGEST / longest).max(1);
    let (width, height) = (side(shot.width()), side(shot.height()));
    imageops::resize(&shot, width, height, FilterType::Triangle)
}

fn encoded(shot: Option<RgbImage>) -> io::Result<Vec<u8>> {
    let shot = fitted(shot.ok_or_else(|| io::Error::other(say::point::no_picture()))?);
    let mut png = Cursor::new(Vec::new());
    shot.write_to(&mut png, ImageFormat::Png)
        .map_err(io::Error::other)?;
    Ok(png.into_inner())
}

impl Cockpit {
    pub(super) fn home_or_aside(&self) -> PathBuf {
        let aside = || std::env::temp_dir().join(ASIDE);
        self.home().unwrap_or_else(aside)
    }

    pub fn writes_an_element(
        &self,
        session: SessionId,
        element: Pointed,
        shot: impl FnOnce() -> Option<RgbImage> + Send + 'static,
        cx: &App,
    ) -> Option<Task<io::Result<PathBuf>>> {
        let home = self.home_or_aside();
        let root = self.state.session(session)?.project_root.clone();
        Some(cx.background_spawn(async move {
            let picture = encoded(shot())?;
            let values = ade_git::secrets_of(&root);
            element.write(&home, session, &values, &picture)
        }))
    }
}
