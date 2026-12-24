use std::fs;
use std::path::PathBuf;

use ade_files::{Form, Refused, create};

use crate::support::{Room, names, opened, put, run};

struct Disk {
    at: PathBuf,
}

impl Disk {
    fn attached(room: &Room, system: &str, size: &str) -> Self {
        let image = room.elsewhere().join("disk.dmg");
        let at = room.elsewhere().join("disk");
        fs::create_dir(&at).unwrap();
        let made = ["create", "-size", size, "-fs", system, "-volname", "usta"];
        run("/usr/bin/hdiutil", &made, &image);
        let place = at.to_str().unwrap();
        let attached = ["attach", "-nobrowse", "-mountpoint", place];
        run("/usr/bin/hdiutil", &attached, &image);
        Self { at }
    }
}

impl Drop for Disk {
    fn drop(&mut self) {
        run("/usr/bin/hdiutil", &["detach", "-force"], &self.at);
    }
}

#[test]
#[ignore = "attaches disk images, run by hand"]
fn on_disks_of_other_kinds_a_file_is_saved_whole() {
    for system in ["ExFAT", "MS-DOS FAT32", "HFS+", "Case-sensitive APFS"] {
        let room = Room::new();
        let disk = Disk::attached(&room, system, "40m");
        let path = disk.at.join("счёт 1.txt");
        fs::write(&path, "x\r\nё\n").unwrap();
        let there = names(&disk.at);
        let kept = room.kept();
        put(&path, &opened(&path), "y\nё\n", &kept).unwrap();
        assert_eq!(fs::read_to_string(&path).unwrap(), "y\r\nё\n", "{system}");
        assert_eq!(names(&disk.at), there, "{system}");
        assert_eq!(kept.versions(&path).len(), 1, "{system}");
        let new = disk.at.join("new.txt");
        create(&new, "one\n", &Form::default(), None).unwrap();
        let again = create(&new, "two\n", &Form::default(), None);
        assert!(matches!(again, Err(Refused::Changed(_))), "{system}");
        assert_eq!(fs::read_to_string(&new).unwrap(), "one\n", "{system}");
        println!("{system}: saved, nothing beside the file, the old text is kept");
    }
}

#[test]
#[ignore = "attaches disk images, run by hand"]
fn on_a_full_disk_the_old_text_stays() {
    for system in ["Case-sensitive APFS", "ExFAT"] {
        let room = Room::new();
        let disk = Disk::attached(&room, system, "20m");
        let path = disk.at.join("total.txt");
        fs::write(&path, "short\n").unwrap();
        let before = opened(&path);
        let rest = "z".repeat(40 * 1024 * 1024);
        let there = names(&disk.at);
        let refused = put(&path, &before, &rest, &room.kept()).unwrap_err();
        assert!(matches!(refused, Refused::NoSpace), "{system}: {refused:?}");
        assert_eq!(fs::read_to_string(&path).unwrap(), "short\n", "{system}");
        assert_eq!(names(&disk.at), there, "{system}");
        println!("{system}: no space is told, the old text stands");
    }
}
