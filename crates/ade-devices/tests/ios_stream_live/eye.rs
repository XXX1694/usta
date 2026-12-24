use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::thread;
use std::time::{Duration, Instant};

use ade_devices::live::{Live, Picture, Pixels, State};
use objc2_io_surface::{IOSurfaceLockOptions, IOSurfaceRef};

const LOOK: Duration = Duration::from_micros(200);
const STEP: usize = 8;

#[derive(Default)]
struct Seen {
    sum: u64,
    shown: usize,
    fresh: Vec<Instant>,
    last: Option<Arc<Picture>>,
}

pub struct Eye {
    live: Live,
    seen: Arc<Mutex<Seen>>,
}

impl Eye {
    pub fn on(live: &Live) -> Self {
        let seen = Arc::new(Mutex::new(Seen::default()));
        let (noting, mut pictures) = (Arc::clone(&seen), live.pictures());
        thread::spawn(move || {
            while let Ok(changed) = pictures.has_changed() {
                if !changed {
                    thread::sleep(LOOK);
                    continue;
                }
                let picture = pictures.borrow_and_update().clone();
                let now = Instant::now();
                let sum = picture.as_deref().map_or(0, sum_of);
                let mut seen = locked(&noting);
                seen.shown += 1;
                if sum != seen.sum {
                    seen.sum = sum;
                    seen.fresh.push(now);
                }
                seen.last = picture;
            }
        });
        Self {
            live: live.clone(),
            seen,
        }
    }

    pub fn forget(&self) {
        let mut seen = locked(&self.seen);
        seen.fresh.clear();
        seen.shown = 0;
    }

    pub fn fresh(&self) -> Vec<Instant> {
        locked(&self.seen).fresh.clone()
    }

    pub fn shown(&self) -> usize {
        locked(&self.seen).shown
    }

    pub fn picture(&self) -> Arc<Picture> {
        locked(&self.seen).last.clone().expect("a picture")
    }

    pub fn state(&self) -> State {
        self.live.status().borrow().state.clone()
    }

    pub fn quiet(&self) {
        let deadline = Instant::now() + Duration::from_secs(3);
        while Instant::now() < deadline {
            let last = locked(&self.seen).fresh.last().copied();
            if last.is_none_or(|last| last.elapsed() > Duration::from_millis(250)) {
                return;
            }
            thread::sleep(Duration::from_millis(5));
        }
    }

    pub fn wait(&self, what: &str, seconds: u64, done: impl Fn(&Self) -> bool) -> Duration {
        let begun = Instant::now();
        while !done(self) {
            assert!(
                begun.elapsed() < Duration::from_secs(seconds),
                "timed out waiting for {what}: {:?}",
                self.state()
            );
            thread::sleep(Duration::from_millis(1));
        }
        println!("--- {what}: {} ms", begun.elapsed().as_millis());
        begun.elapsed()
    }

    pub fn save(&self, name: &str) {
        let Some(folder) = std::env::var_os("USTA_PICTURES") else {
            return;
        };
        let picture = self.picture();
        let Pixels::Bgra(surface) = &picture.pixels else {
            return;
        };
        let (width, height) = picture.size;
        let mut pixels = Vec::with_capacity((width * height * 4) as usize);
        read(&surface.0, |row| {
            for pixel in row[..width as usize * 4].as_chunks::<4>().0 {
                pixels.extend([pixel[2], pixel[1], pixel[0], 255]);
            }
        });
        let picture = image::RgbaImage::from_raw(width, height, pixels).expect("whole rows");
        let file = std::path::Path::new(&folder).join(format!("{name}.png"));
        image::imageops::thumbnail(&picture, width / 3, height / 3)
            .save(file)
            .expect("a saved picture");
    }
}

fn locked(seen: &Mutex<Seen>) -> MutexGuard<'_, Seen> {
    seen.lock().unwrap_or_else(PoisonError::into_inner)
}

fn sum_of(picture: &Picture) -> u64 {
    let mut sum = 1_469_598_103_934_665_603_u64;
    let mut add = |bytes: &[u8]| {
        for pixel in bytes.as_chunks::<4>().0.iter().step_by(STEP) {
            sum = (sum ^ u64::from(u32::from_le_bytes(*pixel))).wrapping_mul(1_099_511_628_211);
        }
    };
    match &picture.pixels {
        Pixels::Bgra(surface) => {
            let mut row_number = 0;
            read(&surface.0, |row| {
                if row_number % STEP == 0 {
                    add(row);
                }
                row_number += 1;
            });
        }
        Pixels::Encoded(frame) => add(&frame.bytes),
        Pixels::Rgba { memory, .. } => add(memory.bytes()),
    }
    sum
}

fn read(surface: &IOSurfaceRef, mut each_row: impl FnMut(&[u8])) {
    unsafe {
        surface.lock(IOSurfaceLockOptions::ReadOnly, std::ptr::null_mut());
        let bytes = std::slice::from_raw_parts(
            surface.base_address().as_ptr().cast::<u8>(),
            surface.bytes_per_row() * surface.height(),
        );
        bytes
            .chunks_exact(surface.bytes_per_row())
            .for_each(&mut each_row);
        surface.unlock(IOSurfaceLockOptions::ReadOnly, std::ptr::null_mut());
    }
}

pub fn told(what: &str, mut values: Vec<f64>) -> (f64, f64) {
    assert!(!values.is_empty(), "nothing was measured: {what}");
    values.sort_by(f64::total_cmp);
    let at = |share: f64| values[((values.len() as f64 * share) as usize).min(values.len() - 1)];
    let (median, late) = (at(0.5), at(0.95));
    println!(
        "=== {what}: n {} median {median:.1} p95 {late:.1} max {:.1}",
        values.len(),
        at(1.0)
    );
    (median, late)
}
