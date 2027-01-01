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
}
