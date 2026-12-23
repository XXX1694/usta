use std::sync::Arc;
use std::thread;
use std::time::{Duration, Instant};

use ade_devices::live::{
    Act, Key, Live, Modifiers, Phase, Picture, Pixels, Place, Press, Roll, Touch, Wheel,
};

const EVERY: usize = 8;
const BEAT: Duration = Duration::from_micros(16_667);
const QUIET: Duration = Duration::from_millis(250);
const GLANCE: Duration = Duration::from_micros(200);

pub struct Eye {
    live: Live,
    number: u64,
    look: u64,
}

pub struct Seen {
    pub at: Instant,
    pub taken: Instant,
    pub picture: Arc<Picture>,
}

fn look_of(picture: &Picture) -> u64 {
    let Pixels::Rgba { memory, stride } = &picture.pixels else {
        panic!("not a mapped picture");
    };
    let mut look = 0xcbf2_9ce4_8422_2325_u64;
    for row in memory.bytes().chunks_exact(*stride).step_by(EVERY) {
        for pixel in row.as_chunks::<4>().0.iter().step_by(EVERY) {
            look = (look ^ u64::from(u32::from_le_bytes(*pixel))).wrapping_mul(0x0100_0000_01b3);
        }
    }
    look
}

impl Eye {
    pub fn on(live: &Live) -> Self {
        Self {
            live: live.clone(),
            number: 0,
            look: 0,
        }
    }

    pub fn new_look(&mut self, patience: Duration) -> Option<Seen> {
        let pictures = self.live.pictures();
        let deadline = Instant::now() + patience;
        while Instant::now() < deadline {
            let newest = pictures.borrow().clone();
            if let Some(picture) = newest.filter(|picture| picture.number != self.number) {
                let at = Instant::now();
                self.number = picture.number;
                let look = look_of(&picture);
                if look != self.look {
                    self.look = look;
                    let taken = picture.taken;
                    return Some(Seen { at, taken, picture });
                }
            }
            thread::sleep(GLANCE);
        }
        None
    }

    pub fn rest(&mut self) {
        while self.new_look(QUIET).is_some() {}
    }
}

pub fn finger(live: &Live, phase: Phase, y: f32) {
    let touch = Touch::one(phase, Place::new(0.5, y));
    live.hand().send(Act::Touch(touch));
}

pub fn swaying(live: &Live, lasting: Duration) -> thread::JoinHandle<()> {
    let live = live.clone();
    thread::spawn(move || {
        let begun = Instant::now();
        let (mut y, mut step) = (0.7, -0.0056);
        finger(&live, Phase::Down, y);
        let mut due = begun;
        while begun.elapsed() < lasting {
            due += BEAT;
            thread::sleep(due.saturating_duration_since(Instant::now()));
            if !(0.35..=0.7).contains(&(y + step)) {
                step = -step;
            }
            y += step;
            finger(&live, Phase::Move, y);
        }
        finger(&live, Phase::Up, y);
    })
}

pub fn spread(times: &[Duration]) -> String {
    let mut sorted: Vec<f64> = times.iter().map(|time| time.as_secs_f64() * 1e3).collect();
    sorted.sort_by(f64::total_cmp);
    let at = |share: f64| sorted[((sorted.len() - 1) as f64 * share).round() as usize];
    let (median, p95, most) = (at(0.5), at(0.95), at(1.0));
    format!("{median:.1} / {p95:.1} / {most:.1} ms (n {})", sorted.len())
}

pub fn load() -> f64 {
    let mut averages = [0.0; 3];
    unsafe { libc::getloadavg(averages.as_mut_ptr(), 3) };
    averages[0]
}

pub fn notch(live: &Live, by: f32) {
    live.hand().send(Act::Wheel(Wheel {
        at: Place::MIDDLE,
        by: (0.0, by),
        roll: Roll::Notch,
    }));
    thread::sleep(Duration::from_secs(2));
}

pub fn chord(live: &Live, letter: char) {
    let with = Modifiers {
        command: true,
        ..Modifiers::default()
    };
    let key = Key::Letter(letter);
    live.hand().send(Act::Press(Press { key, with }));
}

pub fn type_like_a_person(live: &Live, text: &str) {
    for letter in text.chars() {
        live.hand().send(Act::Text(letter.to_string()));
        thread::sleep(Duration::from_millis(60));
    }
}
