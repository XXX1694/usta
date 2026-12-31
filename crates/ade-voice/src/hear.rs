use std::sync::mpsc::{self, Receiver, RecvTimeoutError, Sender};
use std::thread::JoinHandle;
use std::time::Duration;

use thiserror::Error;

#[derive(Clone, Copy, Debug, Error, PartialEq, Eq)]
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
}

#[derive(Debug, PartialEq)]
pub enum Sound {
    Came(Vec<f32>),
    Quiet,
    Over,
}

pub struct Mouth(Sender<Piece>);

impl Mouth {
    pub fn says(&self, sound: &[f32]) {
        self.0.send(Piece::Samples(sound.to_vec())).ok();
    }
}

impl std::fmt::Debug for Hearing {
    fn fmt(&self, to: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        to.debug_struct("hearing")
            .field("is_live", &self.worker.is_some())
            .finish_non_exhaustive()
    }
}

impl Hearing {
    pub fn open() -> Result<Self, HearFail> {
        open_mic()
    }

    pub fn of_a_mouth() -> (Mouth, Self) {
        let (mouth, samples) = mpsc::channel();
        let hearing = Self {
            samples,
            stop: None,
            worker: None,
        };
        (Mouth(mouth), hearing)
    }

    pub fn waits(&self, at_most: Duration) -> Result<Sound, HearFail> {
        let mut sound = match self.samples.recv_timeout(at_most) {
            Ok(Piece::Samples(samples)) => samples,
            Ok(Piece::Failed) => return Err(HearFail::NoDevice),
            Err(RecvTimeoutError::Timeout) => return Ok(Sound::Quiet),
            Err(RecvTimeoutError::Disconnected) => return Ok(Sound::Over),
        };
        while let Ok(piece) = self.samples.try_recv() {
            match piece {
                Piece::Samples(more) => sound.extend(more),
                Piece::Failed => return Err(HearFail::NoDevice),
            }
        }
        Ok(Sound::Came(sound))
    }

    pub fn closes(&mut self) {
        if let Some(stop) = self.stop.take() {
            stop.send(()).ok();
        }
        if let Some(worker) = self.worker.take() {
            worker.join().ok();
        }
    }
}

impl Drop for Hearing {
    fn drop(&mut self) {
        self.closes();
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
    let sample_rate = supported.sample_rate();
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
                    let mut rate = crate::rate::Rate::new(sample_rate, tinyasr::SAMPLE_RATE);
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
                    let mut rate = crate::rate::Rate::new(sample_rate, tinyasr::SAMPLE_RATE);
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
fn to_mono(input: &[f32], channels: usize, rate: &mut crate::rate::Rate) -> Vec<f32> {
    let mono: Vec<f32> = if channels <= 1 {
        input.to_vec()
    } else {
        input
            .chunks_exact(channels)
            .map(|frame| frame.iter().sum::<f32>() / channels as f32)
            .collect()
    };
    rate.takes(&mono)
}
