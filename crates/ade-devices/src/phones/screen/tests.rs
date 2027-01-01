use std::fs;
use std::io::{PipeReader, pipe};
use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

use tempfile::TempDir;

use super::keeper::{DARK, NO_ACCESS, NOT_SEEN, STOPPED};
use super::serve::{Access, Camera, Rates, serve};
use super::shot::Shot;
use super::wire::{Asked, Told};
use super::*;
use crate::live::Pace;
use crate::phones::{Lookout, Make, Snag, Way};

const SCREEN: (u32, u32) = (1179, 2556);
const PATIENCE: Duration = Duration::from_secs(60);
const PLAYS: &str = r#"
here="$1"; echo "start $2 $3 $4" >> "$here/log"
while letter=$(dd bs=1 count=1 2>/dev/null); [ -n "$letter" ]; do
  echo "$letter" >> "$here/log"
  case "$letter" in
    a) cat "$here/again" ;;
    f|l) cat "$here/plays" ;;
  esac
done
echo end >> "$here/log"
"#;
const CRASHES: &str = r#"
echo "start" >> "$1/log"; echo "a framework of Apple fell" >&2; exit 134
"#;

fn painted(shade: u8) -> Shot {
    let (width, height) = (SCREEN.0 as usize, SCREEN.1 as usize);
    let mut rows = vec![shade; width * height * 4];
    rows[..4].copy_from_slice(&[10, 20, 30, 0]);
    Shot::of_bgra(&rows, width * 4, SCREEN).unwrap()
}

fn recorded(all: &[Told]) -> Vec<u8> {
    let mut bytes = Vec::new();
    for told in all {
        told.write(&mut bytes).unwrap();
    }
    bytes
}

fn waits(what: &str, done: impl Fn() -> bool) {
    let deadline = Instant::now() + PATIENCE;
    while !done() {
        assert!(Instant::now() < deadline, "timed out waiting for {what}");
        thread::sleep(Duration::from_millis(2));
    }
}

fn an_iphone(way: Way, snag: Option<Snag>) -> Seen {
    Seen {
        make: Make::Iphone,
        serial: "00008120-000A1C2E3F40001E".to_owned(),
        name: "Test phone".to_owned(),
        system: "iPhone 15, iOS 18.2".to_owned(),
        way,
        snag,
    }
}

struct Pretended {
    folder: TempDir,
    iphone: IphoneScreen,
}

impl Pretended {
    fn with(script: &str, plays: &[Told], again: &[Told]) -> Self {
        let folder = tempfile::tempdir().unwrap();
        let put = |name: &str, bytes: &[u8]| -> PathBuf {
            let path = folder.path().join(name);
            fs::write(&path, bytes).unwrap();
            path
        };
        put("plays", &recorded(plays));
        put("again", &recorded(again));
        let script = put("helper", script.as_bytes());
        let here = folder.path().to_string_lossy().into_owned();
        let words = [script.to_str().unwrap(), here.as_str(), SCREEN_FLAG];
        let helper = Program::at("/bin/sh").with(&words);
        let patience = Patience {
            pauses: [Duration::from_millis(1); 3],
            ..Patience::default()
        };
        Self {
            iphone: IphoneScreen::waiting(&an_iphone(Way::Cable, None), helper, patience),
            folder,
        }
    }

    fn log(&self) -> Vec<String> {
        let log = fs::read_to_string(self.folder.path().join("log"));
        let log = log.unwrap_or_default();
        log.lines().map(str::to_owned).collect()
    }

    fn state(&self) -> State {
        self.iphone.live.status().borrow().state.clone()
    }

    fn is_lost(&self, why: &str, retrying: bool) -> bool {
        let why = why.to_owned();
        self.state() == State::Lost { why, retrying }
    }

    fn starts(&self) -> usize {
        let log = self.log();
        log.iter().filter(|line| line.starts_with("start")).count()
    }
}

#[test]
fn recorded_pictures_stand_live_and_a_still_is_kept_in_full_size() {
    let plays = [Told::Seeks, Told::Shot(painted(200))];
    let mut phone = Pretended::with(PLAYS, &plays, &[Told::Shot(painted(90))]);
    assert!(phone.log().is_empty(), "nobody looks yet");
    phone.iphone.live.pace(Pace::Full);
    waits("the picture", || phone.state() == State::Live);
    let first = phone.iphone.live.pictures().borrow().clone().unwrap();
    assert_eq!(first.size, SCREEN);
    assert!(first.small(100).is_some());

    let still = phone.iphone.still().unwrap();
    let still = image::load_from_memory(&still.bytes).unwrap().into_rgb8();
    assert_eq!(still.dimensions(), SCREEN);
    assert_eq!(still.get_pixel(0, 0).0, [30, 20, 10]);
    assert_eq!(still.get_pixel(1178, 2555).0, [90; 3], "it is a fresh one");

    phone.iphone.live.pace(Pace::Paused);
    waits("the capture to rest", || {
        phone.log().last().is_some_and(|line| line == "p")
    });
    phone.iphone.stop().unwrap();
    waits("the helper to go", || {
        phone.log().last().is_some_and(|line| line == "end")
    });
    let log = phone.log();
    assert_eq!(
        log[0],
        "start --iphone-screen 00008120-000A1C2E3F40001E Test phone"
    );
    assert_eq!(phone.starts(), 1, "{log:?}");
}

#[test]
fn a_still_is_taken_while_nobody_looks_and_the_capture_rests_again() {
    let plays = [Told::Shot(painted(7))];
    let mut phone = Pretended::with(PLAYS, &plays, &[]);
    assert!(phone.iphone.still().is_ok());
    waits("the capture to rest", || {
        phone.log().last().is_some_and(|line| line == "p")
    });
}

#[test]
fn a_refused_camera_is_said_and_asked_again_when_somebody_looks_again() {
    let mut phone = Pretended::with(PLAYS, &[Told::Asks, Told::Refused], &[]);
    phone.iphone.live.pace(Pace::Full);
    waits("the refusal", || phone.is_lost(NO_ACCESS, false));
    let still = phone.iphone.still().unwrap_err().to_string();
    assert_eq!(still, NO_ACCESS);
    assert_eq!(phone.starts(), 1, "a refusal is not tried over and over");
    let given = recorded(&[Told::Shot(painted(1))]);
    fs::write(phone.folder.path().join("plays"), given).unwrap();
    phone.iphone.live.pace(Pace::Paused);
    phone.iphone.live.restart();
    phone.iphone.live.pace(Pace::Full);
    waits("the picture", || phone.state() == State::Live);
}

#[test]
fn a_phone_the_mac_does_not_see_says_so_and_comes_back_by_itself() {
    for (told, why) in [(Told::Unseen, NOT_SEEN), (Told::Dark, DARK)] {
        let plays = [Told::Seeks, told, Told::Note("nothing".to_owned())];
        let phone = Pretended::with(PLAYS, &plays, &[Told::Shot(painted(3))]);
        phone.iphone.live.pace(Pace::Full);
        waits("the reason", || phone.is_lost(why, true));
        phone.iphone.asks_again();
        waits("the picture", || phone.state() == State::Live);
        assert_eq!(phone.starts(), 1);
    }
}

#[test]
fn a_helper_that_falls_is_started_three_times_more_and_then_on_a_press() {
    let phone = Pretended::with(CRASHES, &[], &[]);
    phone.iphone.live.pace(Pace::Full);
    waits("the last fall", || phone.is_lost(STOPPED, false));
    assert_eq!(phone.starts(), 4);
    phone.iphone.live.restart();
    waits("the next falls", || {
        phone.starts() == 8 && phone.is_lost(STOPPED, false)
    });
}

#[test]
fn an_iphone_is_only_looked_at() {
    let mut phone = Pretended::with(PLAYS, &[], &[]).iphone;
    assert!(phone.is_only_shown());
    assert!(phone.tree().is_err() && phone.open("https://example.com").is_err());
    assert!(phone.tap(&Target::Point { x: 1, y: 1 }).is_err());
    assert!(phone.key(Key::Home).is_err());
    let agents = phone.screenshot().unwrap_err().to_string();
    assert!(agents.contains("Only the person"), "{agents}");
}

#[test]
fn over_wifi_and_with_a_snag_the_reason_is_told_before_anything_starts() {
    let lookout = Lookout::default().screened_by(Program::at("/usr/bin/false"));
    let why = |phone: &Seen| {
        let screen = lookout.screen_of(phone);
        screen.map(drop).map_err(|error| error.to_string())
    };
    assert_eq!(why(&an_iphone(Way::Cable, None)), Ok(()));
    assert_eq!(why(&an_iphone(Way::Cable, Some(Snag::Unlock))), Ok(()));
    let wifi = why(&an_iphone(Way::Wifi, None)).unwrap_err();
    assert!(wifi.contains("only over a cable"), "{wifi}");
    let trust = why(&an_iphone(Way::Cable, Some(Snag::Trust))).unwrap_err();
    assert_eq!(trust, Snag::Trust.told());
    let nobody = Lookout::default().screen_of(&an_iphone(Way::Cable, None));
    assert!(nobody.is_err());
}

#[derive(Clone)]
struct Pretence {
    access: Arc<Mutex<Access>>,
    is_there: Arc<Mutex<bool>>,
    shade: Arc<Mutex<Option<u8>>>,
    looks: Arc<AtomicUsize>,
    rests: Arc<AtomicUsize>,
}

impl Camera for Pretence {
    fn access(&mut self) -> Access {
        *self.access.lock().unwrap()
    }

    fn finds(&mut self) -> bool {
        *self.is_there.lock().unwrap()
    }

    fn sees(&self) -> String {
        "nothing".to_owned()
    }

    fn starts(&mut self) -> Result<(), String> {
        Ok(())
    }

    fn is_here(&self) -> bool {
        *self.is_there.lock().unwrap()
    }

    fn newest(&mut self) -> Option<Shot> {
        let shade = *self.shade.lock().unwrap();
        self.looks.fetch_add(1, Ordering::SeqCst);
        let shade = shade?;
        Some(Shot::of_bgra(&[shade; 16], 8, (2, 2)).unwrap())
    }

    fn rests(&mut self) {
        self.rests.fetch_add(1, Ordering::SeqCst);
    }
}

struct Served {
    camera: Pretence,
    ask: Option<Sender<Asked>>,
    said: PipeReader,
}

impl Served {
    fn by(access: Access, is_there: bool, shade: Option<u8>, full: Duration) -> Self {
        let camera = Pretence {
            access: Arc::new(Mutex::new(access)),
            is_there: Arc::new(Mutex::new(is_there)),
            shade: Arc::new(Mutex::new(shade)),
            looks: Arc::default(),
            rests: Arc::default(),
        };
        let rates = Rates {
            full,
            low: full,
            looks: Duration::from_millis(1),
            patience: Duration::ZERO,
        };
        let (ask, asked) = channel();
        let (said, out) = pipe().unwrap();
        let mut own = camera.clone();
        thread::spawn(move || serve(&mut own, &asked, out, rates));
        ask.send(Asked::Pace(Pace::Full)).unwrap();
        Self {
            camera,
            ask: Some(ask),
            said,
        }
    }

    fn asks(&self, asked: Asked) {
        self.ask.as_ref().unwrap().send(asked).unwrap();
    }

    fn next(&mut self) -> Option<Told> {
        Told::read(&mut self.said).ok()
    }

    fn shade(&mut self) -> u8 {
        match self.next() {
            Some(Told::Shot(shot)) => shot.bytes()[0],
            other => panic!("no picture but {other:?}"),
        }
    }
}

const SOON: Duration = Duration::from_millis(1);
const NEVER: Duration = Duration::from_secs(3600);

#[test]
fn only_a_new_picture_is_sent_and_an_old_one_when_it_is_asked_for() {
    let mut served = Served::by(Access::Allowed, true, Some(5), SOON);
    assert!(matches!(served.next(), Some(Told::Seeks)));
    assert_eq!(served.shade(), 5);
    let looks = served.camera.looks.load(Ordering::SeqCst);
    waits("more looks", || {
        served.camera.looks.load(Ordering::SeqCst) > looks + 5
    });
    *served.camera.shade.lock().unwrap() = Some(6);
    assert_eq!(served.shade(), 6, "the same one was not sent twice");
    *served.camera.shade.lock().unwrap() = None;
    served.asks(Asked::Again);
    assert_eq!(served.shade(), 6);
}

#[test]
fn pictures_come_no_faster_than_the_pace_allows() {
    let mut served = Served::by(Access::Allowed, true, Some(5), NEVER);
    assert!(matches!(served.next(), Some(Told::Seeks)));
    assert_eq!(served.shade(), 5);
    let looks = served.camera.looks.load(Ordering::SeqCst);
    *served.camera.shade.lock().unwrap() = Some(6);
    served.asks(Asked::Again);
    assert_eq!(served.shade(), 6);
    assert_eq!(served.camera.looks.load(Ordering::SeqCst), looks + 1);
}

#[test]
fn a_capture_nobody_looks_at_rests_and_begins_anew() {
    let mut served = Served::by(Access::Allowed, true, Some(5), SOON);
    assert!(matches!(served.next(), Some(Told::Seeks)));
    assert_eq!(served.shade(), 5);
    served.asks(Asked::Pace(Pace::Paused));
    waits("the rest", || {
        served.camera.rests.load(Ordering::SeqCst) == 1
    });
    let looks = served.camera.looks.load(Ordering::SeqCst);
    served.asks(Asked::Again);
    served.asks(Asked::Pace(Pace::Low));
    assert!(matches!(served.next(), Some(Told::Seeks)));
    assert_eq!(served.shade(), 5, "the first one after a rest always comes");
    assert!(served.camera.looks.load(Ordering::SeqCst) > looks);
    served.ask = None;
    assert!(served.next().is_none(), "it ends with the window");
    assert_eq!(served.camera.rests.load(Ordering::SeqCst), 2);
}

#[test]
fn the_door_is_asked_once_and_a_no_ends_it() {
    let mut served = Served::by(Access::Asks, true, Some(5), SOON);
    assert!(matches!(served.next(), Some(Told::Asks)));
    *served.camera.access.lock().unwrap() = Access::Refused;
    assert!(matches!(served.next(), Some(Told::Refused)));
    assert!(served.next().is_none());
}

#[test]
fn a_phone_that_is_not_there_or_goes_is_said_once_and_found_again() {
    let mut served = Served::by(Access::Allowed, false, None, SOON);
    assert!(matches!(served.next(), Some(Told::Seeks)));
    assert!(matches!(served.next(), Some(Told::Note(_))));
    assert!(matches!(served.next(), Some(Told::Unseen)));
    *served.camera.is_there.lock().unwrap() = true;
    assert!(
        matches!(served.next(), Some(Told::Dark)),
        "it sends nothing"
    );
    *served.camera.shade.lock().unwrap() = Some(8);
    assert_eq!(served.shade(), 8);
    *served.camera.is_there.lock().unwrap() = false;
    assert!(matches!(served.next(), Some(Told::Unseen)));
    *served.camera.is_there.lock().unwrap() = true;
    assert_eq!(served.shade(), 8);
}
