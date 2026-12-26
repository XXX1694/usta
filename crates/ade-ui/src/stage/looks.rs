use std::path::PathBuf;
use std::sync::Arc;

use ade_board::{
    LaneIs, LaneState, Look, Pair, Rect, RunIs, RunState, Stands, StepIs, StepState, changed,
};
use ade_core::{Scene, SessionId};
use ade_devices::{DemoPhone, Device};
use gpui_kit::{App, AppContext as _, Entity};
use image::{Rgb, RgbImage};

use crate::cockpit::{Cockpit, Comparison};

const STEP: &str = "Check: The last currency comes first";
const NEXT: &str = "Check: The amount is in tenge";
const RESTLESS: &str = "The screen never came to rest";
const SCENARIO: &str = "Choose a currency";
const DARK: u8 = 90;
const PAGE: (u32, u32) = (1280, 800);
const CHOSEN: Rect = Rect {
    left: 60,
    top: 795,
    right: 1146,
    bottom: 987,
};
const TITLE: Rect = Rect {
    left: 63,
    top: 420,
    right: 342,
    bottom: 480,
};
const BLUE: [u8; 3] = [32, 92, 226];

fn inked(mut picture: RgbImage, rect: Rect, ink: [u8; 3]) -> RgbImage {
    for y in rect.top..rect.bottom.min(picture.height()) {
        for x in rect.left..rect.right.min(picture.width()) {
            let pixel = picture.get_pixel_mut(x, y);
            if pixel.0.iter().all(|part| *part < DARK) {
                *pixel = Rgb(ink);
            }
        }
    }
    picture
}

fn page(button: [u8; 3]) -> RgbImage {
    RgbImage::from_fn(PAGE.0, PAGE.1, |x, y| {
        Rgb(match (x, y) {
            (48..220, 24..40) => [40, 40, 44],
            (_, 0..64) => [244, 244, 246],
            (160..620, 160..204) => [28, 28, 32],
            (160..720, 232..244 | 256..268 | 280..292) => [176, 176, 182],
            (160..340, 336..384) => button,
            (780..1120, 160..480) => [228, 232, 240],
            _ => [255, 255, 255],
        })
    })
}

struct Folder(PathBuf);

impl Folder {
    fn new() -> Option<Self> {
        let name = format!("usta-demo-looks-{}", std::process::id());
        let folder = std::env::temp_dir().join(name);
        std::fs::create_dir_all(&folder).ok()?;
        Some(Self(folder))
    }

    fn keeps(&self, name: &str, picture: &RgbImage) -> Option<Look> {
        let file = self.0.join(name);
        picture.save(&file).ok()?;
        Some(Look {
            file,
            size: picture.dimensions(),
            ..Look::default()
        })
    }

    fn pair(&self, lane: usize, before: &RgbImage, after: &RgbImage) -> Option<Pair> {
        let one = self.keeps(&format!("{lane}-before.png"), before)?;
        let other = self.keeps(&format!("{lane}-after.png"), after)?;
        Some(Pair {
            lane,
            step: 0,
            before: Some(one),
            after: other,
            stands: Stands::Changed(changed(before, after, &[])),
        })
    }
}

fn passed(no_look: Option<&str>) -> StepState {
    StepState {
        is: StepIs::Passed,
        no_look: no_look.map(str::to_owned),
        ..StepState::default()
    }
}

fn lane(name: &str, platform: &str, no_look: Option<&str>) -> LaneState {
    LaneState {
        name: name.to_owned(),
        platform: platform.to_owned(),
        state: LaneIs::Passed,
        steps: [None, no_look].map(passed).to_vec(),
        ..LaneState::default()
    }
}

fn comparison() -> Option<Comparison> {
    let mut phone = DemoPhone::default();
    phone.swipe((40, 400), (320, 410)).ok()?;
    let frame = phone.screenshot().ok()?;
    let phone = image::load_from_memory(&frame.bytes).ok()?.into_rgb8();
    let after = inked(inked(phone.clone(), CHOSEN, BLUE), TITLE, BLUE);
    let folder = Folder::new()?;
    let pairs = vec![
        folder.pair(0, &phone, &after)?,
        folder.pair(1, &phone, &inked(phone.clone(), CHOSEN, BLUE))?,
        folder.pair(2, &page([28, 28, 32]), &page(BLUE))?,
    ];
    let run = RunState {
        id: "demo-looks".to_owned(),
        scenario: SCENARIO.to_owned(),
        is: RunIs::Passed,
        steps: [STEP, NEXT].map(str::to_owned).to_vec(),
        lanes: vec![
            lane("iPhone 17 Pro", "ios", None),
            lane("Pixel 9 Pro", "android", Some(RESTLESS)),
            lane("Web page", "web", None),
        ],
        ..RunState::default()
    };
    Some(Comparison::new(Arc::new(run), pairs))
}

pub(super) fn set(scene: Scene, shown: Option<SessionId>, cockpit: &Entity<Cockpit>, cx: &mut App) {
    let Some(session) = shown.filter(|_| scene == Scene::Looks) else {
        return;
    };
    let made = cx.background_spawn(async move { comparison() });
    let cockpit = cockpit.downgrade();
    cx.spawn(async move |cx| {
        if let Some(comparison) = made.await {
            cockpit
                .update(cx, |cockpit, cx| {
                    cockpit.shows_the_looks(session, comparison, cx);
                })
                .ok();
        }
    })
    .detach();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_looks_of_the_demo_differ_where_they_were_changed() {
        let places = |comparison: &Comparison| -> Vec<usize> {
            let judged = comparison.judged.iter();
            judged
                .map(|judged| match &judged.pair.stands {
                    Stands::Changed(places) => places.len(),
                    _ => 0,
                })
                .collect()
        };
        let found = comparison().map(|it| places(&it)).unwrap_or_default();
        assert_eq!(found.len(), 3);
        assert!(
            found[0] > found[1] && found[1] > 0,
            "the title too: {found:?}"
        );
        assert_eq!(found[2], 1, "one button of the page");
    }
}
