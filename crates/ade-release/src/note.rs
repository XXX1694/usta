use std::fs;
use std::io;
use std::path::Path;

use crate::fetch::forget;

pub(crate) fn notes(room: &Path, name: &str, words: &str) -> io::Result<()> {
    let file = room.join(name);
    also_when_the_disk_is_full(room, || fs::write(&file, words))
}

fn also_when_the_disk_is_full(room: &Path, writes: impl Fn() -> io::Result<()>) -> io::Result<()> {
    writes().or_else(|_| {
        forget(room);
        writes()
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_note_takes_the_room_of_an_image_that_did_its_work() {
        let room = tempfile::tempdir().unwrap();
        let image = room.path().join("ab.dmg");
        fs::write(&image, "whole").unwrap();
        let file = room.path().join("replaced");
        let on_a_full_disk = || match image.exists() {
            true => Err(io::ErrorKind::StorageFull.into()),
            false => fs::write(&file, "0.6.0-beta.31"),
        };
        also_when_the_disk_is_full(room.path(), on_a_full_disk).unwrap();
        assert_eq!(fs::read_to_string(&file).unwrap(), "0.6.0-beta.31");

        fs::write(&image, "whole").unwrap();
        notes(room.path(), "came-back", "").unwrap();
        assert!(image.exists(), "with room for both nothing goes");
    }

    #[cfg(target_os = "macos")]
    mod on_a_full_disk {
        use std::fs::{self, File};
        use std::io::Write as _;
        use std::path::{Path, PathBuf};
        use std::process::Command;

        use crate::arrival::marked_as_new;
        use crate::back::{Back, came_back};
        use crate::fault::Fault;
        use crate::version::Release;

        const HDIUTIL: &str = "/usr/bin/hdiutil";
        const PIECES: [usize; 3] = [64 * 1024, 512, 1];

        struct SmallDisk {
            _folder: tempfile::TempDir,
            at: PathBuf,
        }

        fn runs(with: &[&str], paths: &[&Path]) {
            let done = Command::new(HDIUTIL).args(with).args(paths).output();
            let done = done.unwrap();
            let said = String::from_utf8_lossy(&done.stderr);
            assert!(done.status.success(), "hdiutil {with:?}: {said}");
        }

        impl SmallDisk {
            fn attached() -> Self {
                let folder = tempfile::tempdir().unwrap();
                let (image, at) = (folder.path().join("small.dmg"), folder.path().join("disk"));
                fs::create_dir(&at).unwrap();
                let made = ["create", "-quiet", "-size", "4m", "-fs", "HFS+", "-volname"];
                runs(&[&made[..], &["small"]].concat(), &[&image]);
                let with = ["attach", "-quiet", "-nobrowse", "-mountpoint"];
                runs(&with, &[&at, &image]);
                Self {
                    _folder: folder,
                    at,
                }
            }
        }

        impl Drop for SmallDisk {
            fn drop(&mut self) {
                let with = ["detach", "-quiet", "-force"];
                let _ = Command::new(HDIUTIL).args(with).arg(&self.at).status();
            }
        }

        fn fills_the_disk(image: &Path) {
            let mut whole = File::create(image).unwrap();
            for piece in PIECES {
                let bytes = vec![7; piece];
                while whole
                    .write_all(&bytes)
                    .and_then(|()| whole.sync_data())
                    .is_ok()
                {}
            }
        }

        fn has_no_room(room: &Path) -> bool {
            let probe = room.join("probe");
            let refused = fs::write(&probe, "0.6.0-beta.31").is_err();
            let _ = fs::remove_file(&probe);
            refused
        }

        #[test]
        fn a_mark_and_a_reason_take_the_room_of_the_image_that_filled_the_disk() {
            let disk = SmallDisk::attached();
            let room = disk.at.join("update");
            fs::create_dir(&room).unwrap();
            let image = room.join("ab.dmg");
            let release = Release::tagged("v0.6.0-beta.31").unwrap();

            fills_the_disk(&image);
            assert!(has_no_room(&room), "not a byte is free");
            let exchanged = marked_as_new(&room, &release, || Ok(7));
            assert_eq!(
                exchanged,
                Ok(7),
                "the exchange is not refused for a full disk"
            );
            let mark = fs::read_to_string(room.join("replaced")).unwrap();
            assert_eq!(mark, release.tag());
            assert!(!image.exists(), "the image had done its work");

            fills_the_disk(&image);
            assert!(has_no_room(&room), "full again");
            let reason = Back::Refused(Fault::WrongSignature);
            reason.tells(&room);
            assert_eq!(came_back(&room), Some(reason));
            assert!(!image.exists(), "a reason needs room as well");
        }
    }
}
