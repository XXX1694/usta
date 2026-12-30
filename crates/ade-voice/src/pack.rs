use std::path::{Path, PathBuf};

use thiserror::Error;

const ASR: &str = "asr.tzf";
const VAD: &str = "silero_vad.onnx";
const MARK: &str = "ready";

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Pack {
    EnRuUk,
    KkKy,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Asr,
    Vad,
}

#[derive(Debug, Error, PartialEq, Eq)]
pub enum PackFail {
    #[error("the voice pack is not downloaded")]
    Missing,
    #[error("the voice pack is damaged")]
    Damaged,
}

impl Pack {
    pub const ALL: [Pack; 2] = [Pack::EnRuUk, Pack::KkKy];

    pub fn for_code(code: &str) -> Self {
        let short = code.split(['-', '_']).next().unwrap_or(code);
        if short.eq_ignore_ascii_case("kk") || short.eq_ignore_ascii_case("ky") {
            Pack::KkKy
        } else {
            Pack::EnRuUk
        }
    }

    pub fn lang_for(code: &str) -> &'static str {
        let short = code.split(['-', '_']).next().unwrap_or(code);
        if short.eq_ignore_ascii_case("kk") {
            "kk"
        } else if short.eq_ignore_ascii_case("ky") {
            "ky"
        } else if short.eq_ignore_ascii_case("ru") {
            "ru"
        } else if short.eq_ignore_ascii_case("uk") {
            "uk"
        } else {
            "en"
        }
    }

    pub fn id(self) -> &'static str {
        match self {
            Pack::EnRuUk => "en-ru-uk",
            Pack::KkKy => "kk-ky",
        }
    }

    pub fn folder(self, home: &Path) -> PathBuf {
        home.join(self.id())
    }

    pub fn asr(self, home: &Path) -> PathBuf {
        self.folder(home).join(ASR)
    }

    pub fn vad(self, home: &Path) -> PathBuf {
        self.folder(home).join(VAD)
    }

    pub fn mark(self, home: &Path) -> PathBuf {
        self.folder(home).join(MARK)
    }

    pub fn is_ready(self, home: &Path) -> bool {
        self.mark(home).is_file() && self.asr(home).is_file() && self.vad(home).is_file()
    }

    pub fn parts(self) -> [Part; 2] {
        [self.asr_part(), Part::vad()]
    }

    fn asr_part(self) -> Part {
        match self {
            Pack::EnRuUk => Part {
                kind: Kind::Asr,
                remote: "models/en-ru-uk.tzf.gz",
                local: ASR,
                bytes: 33_400_935,
                sha256: "5215d4e6c90b9c119f1267862d83833ba5b6ea9c28c5df4ebefe4265e26f2f53",
            },
            Pack::KkKy => Part {
                kind: Kind::Asr,
                remote: "models/kk-ky.tzf.gz",
                local: ASR,
                bytes: 37_766_858,
                sha256: "9af0bc3bb49824d7c5e02a9f81118b19d5d8984af75479a8ab18e8e0ccc7bd12",
            },
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Part {
    pub kind: Kind,
    pub remote: &'static str,
    pub local: &'static str,
    pub bytes: u64,
    pub sha256: &'static str,
}

impl Part {
    pub fn vad() -> Self {
        Self {
            kind: Kind::Vad,
            remote: "models/silero_vad.onnx.gz",
            local: VAD,
            bytes: 1_936_861,
            sha256: "4f4fd094f7d05a852d037c5c190c91fd2c0b87047f4f788da63ad7322e7fbc13",
        }
    }

    pub fn gz_name(self) -> String {
        format!("{}.gz", self.sha256)
    }
}

pub const TINYASR_GIT: &str = "c2e03f26442ab2e4b9e14c3919a85eede2f86d84";
pub const WEIGHTS_REV: &str = "0b8ad96c026b90e3d47e20fa2b3d7b0c87a68239";
