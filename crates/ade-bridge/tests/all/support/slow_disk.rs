use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

pub struct SlowDisk {
    pub transcript: PathBuf,
    spare: PathBuf,
}

impl SlowDisk {
    pub fn at(folder: &Path) -> Self {
        let transcript = folder.join("transcript.jsonl");
        let made = Command::new("/usr/bin/mkfifo").arg(&transcript).status();
        assert!(made.unwrap().success());
        let spare = folder.join("spare");
        fs::hard_link(&transcript, &spare).unwrap();
        Self { transcript, spare }
    }

    pub fn answers_again(&self) {
        let usual = self.spare.with_extension("usual");
        fs::write(&usual, "").unwrap();
        fs::rename(&usual, &self.transcript).unwrap();
        fs::OpenOptions::new()
            .read(true)
            .write(true)
            .open(&self.spare)
            .unwrap();
    }
}

impl Drop for SlowDisk {
    fn drop(&mut self) {
        self.answers_again();
    }
}
