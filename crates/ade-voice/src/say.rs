use std::path::Path;

use thiserror::Error;

use crate::pack::Pack;

#[allow(dead_code)]
pub const SAMPLE_RATE: u32 = tinyasr::SAMPLE_RATE;

#[derive(Debug, Error, PartialEq, Eq)]
pub enum SayFail {
    #[error("the voice pack is not downloaded")]
    NoPack,
    #[error("the voice pack could not be loaded")]
    BadPack,
    #[error("recognition failed: {0}")]
    Failed(String),
}

pub fn recognize(home: &Path, pack: Pack, lang: &str, pcm: &[f32]) -> Result<String, SayFail> {
    let asr = std::fs::read(pack.asr(home)).map_err(|_| SayFail::NoPack)?;
    let vad = std::fs::read(pack.vad(home)).map_err(|_| SayFail::NoPack)?;
    let models = tinyasr::Models::load(tinyasr::Files {
        asr: &asr,
        vad: &vad,
    })
    .map_err(|_| SayFail::BadPack)?;
    let mut session = tinyasr::Transcription::new(&models, lang, tinyasr::DEFAULT_BEAM)
        .map_err(SayFail::Failed)?;
    session.push(pcm);
    session.finish();
    let mut words = Vec::new();
    for piece in &mut session {
        words.extend(piece);
    }
    Ok(words_of(&words))
}

pub fn words_of(words: &[tinyasr::Word]) -> String {
    words
        .iter()
        .enumerate()
        .map(|(i, word)| {
            if i > 0 && !word.join {
                format!(" {}", word.text)
            } else {
                word.text.clone()
            }
        })
        .collect()
}
