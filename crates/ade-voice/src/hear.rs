use std::sync::mpsc::{self, Receiver, Sender};
use std::thread::JoinHandle;

use thiserror::Error;

#[derive(Debug, Error, PartialEq, Eq)]
pub enum HearFail {
    #[error("no microphone")]
    NoDevice,
    #[error("the microphone is not allowed")]
    NoPermission,
    #[error("the microphone is not available here")]
    Unavailable,
}

enum Piece {
    Samples(Vec<f32>),
    #[cfg_attr(not(target_os = "macos"), allow(dead_code))]
    Failed,
}

pub struct Hearing {
    samples: Receiver<Piece>,
    stop: Option<Sender<()>>,
    worker: Option<JoinHandle<()>>,
    kept: Vec<f32>,
    failed: bool,
}

impl std::fmt::Debug for Hearing {
    fn fmt(&self, to: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        to.debug_struct("hearing")
            .field("kept", &self.kept.len())
            .field("failed", &self.failed)
            .finish_non_exhaustive()
    }
}

impl Hearing {
    pub fn open() -> Result<Self, HearFail> {
        open_mic()
    }

    pub fn from_pcm(pcm: Vec<f32>) -> Self {
        let (tx, rx) = mpsc::channel();
        let _ = tx.send(Piece::Samples(pcm));
        Self {
            samples: rx,
            stop: None,
            worker: None,
            kept: Vec::new(),
            failed: false,
        }
    }

    pub fn drain(&mut self) -> Result<&[f32], HearFail> {
        self.pull()?;
        Ok(&self.kept)
    }

    pub fn take(mut self) -> Result<Vec<f32>, HearFail> {
        self.pull()?;
        if let Some(stop) = self.stop.take() {
            let _ = stop.send(());
        }
        if let Some(worker) = self.worker.take() {
            let _ = worker.join();
        }
        self.pull()?;
        if self.failed {
            return Err(HearFail::Unavailable);
        }
        Ok(std::mem::take(&mut self.kept))
    }

    fn pull(&mut self) -> Result<(), HearFail> {
        while let Ok(piece) = self.samples.try_recv() {
            match piece {
                Piece::Samples(samples) => self.kept.extend(samples),
                Piece::Failed => self.failed = true,
            }
        }
        if self.failed {
            Err(HearFail::Unavailable)
        } else {
            Ok(())
        }
    }
}

impl Drop for Hearing {
    fn drop(&mut self) {
        if let Some(stop) = self.stop.take() {
            let _ = stop.send(());
        }
        if let Some(worker) = self.worker.take() {
            let _ = worker.join();
        }
    }
}

#[cfg(target_os = "macos")]
fn open_mic() -> Result<Hearing, HearFail> {
    use cpal::traits::{DeviceTrait as _, HostTrait as _, StreamTrait as _};

    let host = cpal::default_host();
    let device = host.default_input_device().ok_or(HearFail::NoDevice)?;
    let supported = device
        .default_input_config()
        .map_err(|_| HearFail::NoPermission)?;
    let sample_rate = supported.sample_rate().0;
    let channels = supported.channels() as usize;
    let format = supported.sample_format();
    let stream_config = supported.config();
    let (tx, rx) = mpsc::channel::<Piece>();
    let (stop_tx, stop_rx) = mpsc::channel::<()>();
    let (ready_tx, ready_rx) = mpsc::channel::<Result<(), HearFail>>();
    let worker = std::thread::Builder::new()
        .name("usta-voice".into())
        .spawn(move || {
            let err_tx = tx.clone();
            let stream = match format {
                cpal::SampleFormat::F32 => {
                    let mut rate = Rate::new(sample_rate, crate::say::SAMPLE_RATE);
                    device.build_input_stream(
                        stream_config,
                        move |data: &[f32], _| {
                            let _ = tx.send(Piece::Samples(to_mono(data, channels, &mut rate)));
                        },
                        move |_| {
                            let _ = err_tx.send(Piece::Failed);
                        },
                        None,
                    )
                }
                cpal::SampleFormat::I16 => {
                    let mut rate = Rate::new(sample_rate, crate::say::SAMPLE_RATE);
                    device.build_input_stream(
                        stream_config,
                        move |data: &[i16], _| {
                            let f: Vec<f32> = data.iter().map(|s| *s as f32 / 32768.0).collect();
                            let _ = tx.send(Piece::Samples(to_mono(&f, channels, &mut rate)));
                        },
                        move |_| {
                            let _ = err_tx.send(Piece::Failed);
                        },
                        None,
                    )
                }
                _ => {
                    let _ = ready_tx.send(Err(HearFail::Unavailable));
                    return;
                }
            };
            let stream = match stream {
                Ok(stream) => stream,
                Err(_) => {
                    let _ = ready_tx.send(Err(HearFail::NoPermission));
                    return;
                }
            };
            if stream.play().is_err() {
                let _ = ready_tx.send(Err(HearFail::Unavailable));
                return;
            }
            let _ = ready_tx.send(Ok(()));
            let _ = stop_rx.recv();
            drop(stream);
        })
        .map_err(|_| HearFail::Unavailable)?;
    match ready_rx.recv() {
        Ok(Ok(())) => Ok(Hearing {
            samples: rx,
            stop: Some(stop_tx),
            worker: Some(worker),
            kept: Vec::new(),
            failed: false,
        }),
        Ok(Err(fail)) => {
            let _ = stop_tx.send(());
            let _ = worker.join();
            Err(fail)
        }
        Err(_) => {
            let _ = stop_tx.send(());
            let _ = worker.join();
            Err(HearFail::Unavailable)
        }
    }
}

#[cfg(not(target_os = "macos"))]
fn open_mic() -> Result<Hearing, HearFail> {
    Err(HearFail::Unavailable)
}

#[cfg(target_os = "macos")]
struct Rate {
    step: f64,
    phase: f64,
    prev: Option<f32>,
}

#[cfg(target_os = "macos")]
impl Rate {
    fn new(from: u32, to: u32) -> Self {
        Self {
            step: if to == 0 {
                1.0
            } else {
                from as f64 / to as f64
            },
            phase: 0.0,
            prev: None,
        }
    }

    fn push(&mut self, input: &[f32]) -> Vec<f32> {
        if input.is_empty() {
            return Vec::new();
        }
        if (self.step - 1.0).abs() < f64::EPSILON {
            self.prev = input.last().copied();
            self.phase = 0.0;
            return input.to_vec();
        }
        let mut out = Vec::new();
        let mut at = self.phase;
        while at < input.len() as f64 {
            let left = at.floor() as isize;
            let frac = (at - left as f64) as f32;
            let a = if left < 0 {
                self.prev.unwrap_or(input[0])
            } else {
                input[left as usize]
            };
            let right = (left + 1).max(0) as usize;
            let b = input[right.min(input.len() - 1)];
            out.push(a * (1.0 - frac) + b * frac);
            at += self.step;
        }
        self.prev = input.last().copied();
        self.phase = at - input.len() as f64;
        out
    }
}

#[cfg(target_os = "macos")]
fn to_mono(input: &[f32], channels: usize, rate: &mut Rate) -> Vec<f32> {
    let mono: Vec<f32> = if channels <= 1 {
        input.to_vec()
    } else {
        input
            .chunks_exact(channels)
            .map(|frame| frame.iter().sum::<f32>() / channels as f32)
            .collect()
    };
    rate.push(&mono)
}

#[cfg(all(test, target_os = "macos"))]
mod rate_tests {
    use super::Rate;

    #[test]
    fn resampling_keeps_phase_across_buffers() {
        let mut rate = Rate::new(48_000, 16_000);
        let first = rate.push(&[0.0, 0.5, 1.0, 0.5, 0.0, -0.5]);
        let second = rate.push(&[-1.0, -0.5, 0.0, 0.5, 1.0, 0.5]);
        assert!(!first.is_empty());
        assert!(!second.is_empty());
        let mut once = Rate::new(48_000, 16_000);
        let whole = once.push(&[
            0.0, 0.5, 1.0, 0.5, 0.0, -0.5, -1.0, -0.5, 0.0, 0.5, 1.0, 0.5,
        ]);
        let joined: Vec<f32> = first.into_iter().chain(second).collect();
        assert_eq!(joined.len(), whole.len());
        for (got, want) in joined.iter().zip(whole.iter()) {
            assert!((got - want).abs() < 1e-5, "{got} vs {want}");
        }
    }
}
