use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

use ade_release::{Errand, Fault, Offer, Staged};
use ade_ui::prefs;
use ade_ui::release::{self, Brought, Hands, Heard, Way};
use gpui_kit::VisualTestContext;

use super::passes;

const DIGEST: &str = "sha256:825030a129e7a9dd119bfe159d6128631464470fbd1fe85cc5263579fc4f006a";

pub type Result = std::result::Result<Brought, Fault>;

pub struct Stand {
    pub answer: Arc<Mutex<Heard>>,
    pub brings: Arc<Mutex<Result>>,
    pub offers: Arc<Mutex<Vec<String>>>,
    pub begun: Arc<AtomicUsize>,
    pub left: Arc<AtomicUsize>,
    pub swept: Arc<AtomicUsize>,
    pub is_free: Arc<AtomicBool>,
}

pub fn answer(tag: &str) -> Heard {
    let asset = serde_json::json!({ "name": "Usta.dmg", "size": 31_293_975, "digest": DIGEST });
    let body = "## What's Changed\n* A log one can read by @dev in https://example.com/22\n";
    let answer = serde_json::json!({ "tag_name": tag, "assets": [asset], "body": body });
    Heard::Answer(answer.to_string())
}

pub fn staged(tag: &str) -> Staged {
    let Heard::Answer(answer) = answer(tag) else {
        unreachable!()
    };
    Staged {
        bundle: PathBuf::from("/work/.Usta.app.update"),
        place: PathBuf::from("/work/Usta.app"),
        release: Offer::from_answer(&answer).unwrap().release,
        code_hash: "00".to_owned(),
    }
}

impl Stand {
    pub fn with(way: Way, cx: &mut VisualTestContext) -> Self {
        cx.update(|_, cx| prefs::change(cx, |prefs| prefs.updates_itself = false));
        Self::by_itself(way, cx)
    }

    pub fn by_itself(way: Way, cx: &mut VisualTestContext) -> Self {
        let stand = Self::begins(way, cx);
        cx.run_until_parked();
        passes(2, cx);
        stand
    }

    pub fn begins(way: Way, cx: &mut VisualTestContext) -> Self {
        let ready = Ok(Brought::Staged(staged("v0.3.0-beta.41")));
        let stand = Self {
            answer: Arc::new(Mutex::new(answer("v0.3.0-beta.41"))),
            brings: Arc::new(Mutex::new(ready)),
            offers: Arc::default(),
            begun: Arc::default(),
            left: Arc::default(),
            swept: Arc::default(),
            is_free: Arc::new(AtomicBool::new(true)),
        };
        let (heard, brings) = (Arc::clone(&stand.answer), Arc::clone(&stand.brings));
        let (offers, begun) = (Arc::clone(&stand.offers), Arc::clone(&stand.begun));
        let (left, swept) = (Arc::clone(&stand.left), Arc::clone(&stand.swept));
        let is_free = Arc::clone(&stand.is_free);
        let hands = Hands {
            finds: Arc::new(move || way),
            brings: Arc::new(move |offer, _, going| {
                going.may_load()?;
                offers.lock().unwrap().push(offer.tag.clone());
                brings.lock().unwrap().clone()
            }),
            begins: Arc::new(move |_, errand| {
                let count = if errand == Errand::Leaves {
                    &left
                } else {
                    &begun
                };
                count.fetch_add(1, Ordering::SeqCst);
                Ok(())
            }),
            may_load: Arc::new(move || is_free.load(Ordering::SeqCst)),
            forgets: Arc::new(move || {
                swept.fetch_add(1, Ordering::SeqCst);
            }),
            room: Some(PathBuf::from("/work/update")),
        };
        let door: release::Door = Arc::new(move || heard.lock().unwrap().clone());
        cx.update(|_, cx| release::watch("0.2.0", Some("31"), door, hands, cx));
        stand
    }

    pub fn brings(&self, brings: Result) {
        *self.brings.lock().unwrap() = brings;
    }

    pub fn answers(&self, heard: Heard) {
        *self.answer.lock().unwrap() = heard;
    }

    pub fn begun(&self) -> usize {
        self.begun.load(Ordering::SeqCst)
    }

    pub fn left(&self) -> usize {
        self.left.load(Ordering::SeqCst)
    }

    pub fn offered(&self) -> Vec<String> {
        self.offers.lock().unwrap().clone()
    }
}
