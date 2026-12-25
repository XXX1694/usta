use std::fs;
use std::path::{Path, PathBuf};

use ade_core::disk;

use crate::bundle::is_a_folder;
use crate::fault::Fault;
use crate::proof::Signer;
use crate::tool;

const HDIUTIL: &str = "/usr/bin/hdiutil";
const TOOL: &str = "hdiutil";
const APP: &str = "Usta.app";
const DISK: &str = "disk";

pub(crate) struct Image {
    disk: PathBuf,
}

impl Image {
    pub(crate) fn open(file: &Path, room: &Path, signer: &Signer) -> Result<Self, Fault> {
        signer.proves_the_image(file)?;
        let disk = room.join(DISK);
        put_away(&disk);
        disk::create_own_folder(&disk).map_err(|_| Fault::NoRights {
            folder: room.to_owned(),
        })?;
        let with = [
            "attach",
            "-quiet",
            "-nobrowse",
            "-noautoopen",
            "-readonly",
            "-mountpoint",
        ];
        let opened = tool::succeeds(TOOL, HDIUTIL, &with, &[&disk, file]);
        let image = Self { disk };
        opened?;
        Ok(image)
    }

    pub(crate) fn app(&self) -> Result<PathBuf, Fault> {
        let app = self.disk.join(APP);
        match is_a_folder(&app) {
            true => Ok(app),
            false => Err(Fault::AnotherVersion),
        }
    }
}

impl Drop for Image {
    fn drop(&mut self) {
        put_away(&self.disk);
    }
}

fn put_away(disk: &Path) {
    if !disk.exists() {
        return;
    }
    for with in [&["detach", "-quiet"][..], &["detach", "-quiet", "-force"]] {
        if fs::remove_dir(disk).is_ok() {
            return;
        }
        tool::succeeds(TOOL, HDIUTIL, with, &[disk]).ok();
    }
    fs::remove_dir(disk).ok();
}
