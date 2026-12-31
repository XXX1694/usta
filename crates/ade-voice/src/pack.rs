use std::fs;
use std::path::{Path, PathBuf};

const ASR: &str = "asr.tzf";
const VAD: &str = "silero_vad.onnx";
const EAR: &str = "tinylid.bin";
const MARK: &str = "ready";

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Pack {
    EnRuUk,
    KkKy,
    Ear,
}

impl Pack {
    pub const ALL: [Pack; 3] = [Pack::EnRuUk, Pack::KkKy, Pack::Ear];

    pub fn id(self) -> &'static str {
        match self {
            Pack::EnRuUk => "en-ru-uk",
            Pack::KkKy => "kk-ky",
            Pack::Ear => "ear",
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

    pub fn ear(home: &Path) -> PathBuf {
        Pack::Ear.folder(home).join(EAR)
    }

    pub fn mark(self, home: &Path) -> PathBuf {
        self.folder(home).join(MARK)
    }

    pub fn is_ready(self, home: &Path) -> bool {
        let folder = self.folder(home);
        let mut parts = self.parts().into_iter();
        self.mark(home).is_file() && parts.all(|part| folder.join(part.local).is_file())
    }

    pub fn leaves(self, home: &Path) {
        fs::remove_file(self.mark(home)).ok();
        fs::remove_dir_all(self.folder(home)).ok();
    }

    pub fn bytes(self) -> u64 {
        self.parts().iter().map(|part| part.bytes).sum()
    }

    pub fn parts(self) -> Vec<Part> {
        match self {
            Pack::EnRuUk => vec![EN_RU_UK, SILERO],
            Pack::KkKy => vec![KK_KY, SILERO],
            Pack::Ear => vec![TINYLID],
        }
    }
}

const EN_RU_UK: Part = Part {
    remote: "models/en-ru-uk.tzf.gz",
    local: ASR,
    bytes: 33_400_935,
    sha256: "5215d4e6c90b9c119f1267862d83833ba5b6ea9c28c5df4ebefe4265e26f2f53",
};

const KK_KY: Part = Part {
    remote: "models/kk-ky.tzf.gz",
    local: ASR,
    bytes: 37_766_858,
    sha256: "9af0bc3bb49824d7c5e02a9f81118b19d5d8984af75479a8ab18e8e0ccc7bd12",
};

const SILERO: Part = Part {
    remote: "models/silero_vad.onnx.gz",
    local: VAD,
    bytes: 1_936_861,
    sha256: "4f4fd094f7d05a852d037c5c190c91fd2c0b87047f4f788da63ad7322e7fbc13",
};

const TINYLID: Part = Part {
    remote: "models/tinylid.bin.gz",
    local: EAR,
    bytes: 3_877_996,
    sha256: "40237963d6012b31ac8a62a3efe887f0a1a1a07ed6dd99bf0b3e48b739029876",
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Part {
    pub remote: &'static str,
    pub local: &'static str,
    pub bytes: u64,
    pub sha256: &'static str,
}

impl Part {
    pub fn gz_name(self) -> String {
        format!("{}.gz", self.sha256)
    }
}

pub const TINYASR_GIT: &str = "c2e03f26442ab2e4b9e14c3919a85eede2f86d84";
pub const WEIGHTS_REV: &str = "0b8ad96c026b90e3d47e20fa2b3d7b0c87a68239";
