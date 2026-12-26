use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::thread;
use std::time::Duration;

const KNOCKS: usize = 100;
const PAUSE: Duration = Duration::from_millis(10);

pub struct SlowDisk {
    pub transcript: PathBuf,
    spare: PathBuf,
}

impl SlowDisk {
    pub fn at(folder: &Path) -> Self {
        Self::of(folder.join("transcript.jsonl"))
    }

    pub fn of(transcript: PathBuf) -> Self {
        let made = Command::new("/usr/bin/mkfifo").arg(&transcript).status();
        assert!(made.unwrap().success());
        let spare = transcript.with_file_name("spare");
        fs::hard_link(&transcript, &spare).unwrap();
        Self { transcript, spare }
    }

    pub fn answers_again(&self) {
        let usual = self.spare.with_extension("usual");
        fs::write(&usual, "").unwrap();
        fs::rename(&usual, &self.transcript).unwrap();
        let spare = self.spare.clone();
        thread::spawn(move || wakes_who_reads(&spare));
    }
}

fn wakes_who_reads(pipe: &Path) {
    for _ in 0..KNOCKS {
        let knocks = fs::OpenOptions::new().read(true).write(true).open(pipe);
        thread::sleep(PAUSE);
        drop(knocks);
        thread::sleep(PAUSE);
    }
}

impl Drop for SlowDisk {
    fn drop(&mut self) {
        self.answers_again();
    }
}
