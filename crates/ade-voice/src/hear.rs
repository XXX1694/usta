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

pub struct Hearing {
    samples: Receiver<Vec<f32>>,
    stop: Option<Sender<()>>,
    worker: Option<JoinHandle<()>>,
    kept: Vec<f32>,
}

impl std::fmt::Debug for Hearing {
    fn fmt(&self, to: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        to.debug_struct("hearing")
            .field("kept", &self.kept.len())
            .finish_non_exhaustive()
    }
}

impl Hearing {
    pub fn open() -> Result<Self, HearFail> {
        open_mic()
    }

    pub fn from_pcm(pcm: Vec<f32>) -> Self {
        let (tx, rx) = mpsc::channel();
        let _ = tx.send(pcm);
        Self {
            samples: rx,
            stop: None,
            worker: None,
            kept: Vec::new(),
        }
    }

    pub fn drain(&mut self) -> &[f32] {
        while let Ok(piece) = self.samples.try_recv() {
            self.kept.extend(piece);
        }
        &self.kept
    }

    pub fn take(mut self) -> Vec<f32> {
        self.drain();
        if let Some(stop) = self.stop.take() {
            let _ = stop.send(());
        }
        if let Some(worker) = self.worker.take() {
            let _ = worker.join();
        }
        while let Ok(piece) = self.samples.try_recv() {
            self.kept.extend(piece);
        }
        std::mem::take(&mut self.kept)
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
    let sample_rate = supported.sample_rate();
    let channels = supported.channels() as usize;
    let format = supported.sample_format();
    let stream_config = supported.config();
    let (tx, rx) = mpsc::channel::<Vec<f32>>();
    let (stop_tx, stop_rx) = mpsc::channel::<()>();
    let (ready_tx, ready_rx) = mpsc::channel::<Result<(), HearFail>>();
    let worker = std::thread::Builder::new()
        .name("usta-voice".into())
        .spawn(move || {
            let err_tx = tx.clone();
            let stream = match format {
                cpal::SampleFormat::F32 => device.build_input_stream(
                    stream_config,
                    move |data: &[f32], _| {
                        let _ = tx.send(to_mono(data, channels, sample_rate));
                    },
                    move |_| {
                        let _ = err_tx.send(Vec::new());
                    },
                    None,
                ),
                cpal::SampleFormat::I16 => device.build_input_stream(
                    stream_config,
                    move |data: &[i16], _| {
                        let f: Vec<f32> = data.iter().map(|s| *s as f32 / 32768.0).collect();
                        let _ = tx.send(to_mono(&f, channels, sample_rate));
                    },
                    move |_| {
                        let _ = err_tx.send(Vec::new());
                    },
                    None,
                ),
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
fn to_mono(input: &[f32], channels: usize, sample_rate: u32) -> Vec<f32> {
    let mono: Vec<f32> = if channels <= 1 {
        input.to_vec()
    } else {
        input
            .chunks_exact(channels)
            .map(|frame| frame.iter().sum::<f32>() / channels as f32)
            .collect()
    };
    if sample_rate == crate::say::SAMPLE_RATE {
        return mono;
    }
    resample(&mono, sample_rate, crate::say::SAMPLE_RATE)
}

#[cfg(target_os = "macos")]
fn resample(input: &[f32], from: u32, to: u32) -> Vec<f32> {
    if input.is_empty() || from == 0 {
        return Vec::new();
    }
    let ratio = to as f64 / from as f64;
    let out_len = ((input.len() as f64) * ratio).round().max(1.0) as usize;
    let mut out = Vec::with_capacity(out_len);
    for i in 0..out_len {
        let src = i as f64 / ratio;
        let left = src.floor() as usize;
        let right = (left + 1).min(input.len() - 1);
        let t = (src - left as f64) as f32;
        out.push(input[left] * (1.0 - t) + input[right] * t);
    }
    out
}
