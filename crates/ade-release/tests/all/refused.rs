use std::fs::{self, File};
use std::os::unix::fs::{PermissionsExt as _, symlink};
use std::process::Command;
use std::thread;
use std::time::{Duration, Instant};

use ade_release::{Fault, Signer, examine};

use crate::yard::{App, Yard, image_of, image_with, offer, put_app, runs};

fn stands(yard: &Yard) {
    assert_eq!(yard.build(), 30);
    assert_eq!(yard.beside(), ["Usta.app"], "nothing is left beside");
    assert!(!yard.room.join("disk").exists(), "the image is put away");
    assert!(Signer::nobody().has_signed(&yard.place), "it is whole");
}

#[test]
fn what_nobody_of_usta_has_signed_is_refused() {
    let yard = Yard::new();
    let bytes = image_with(&App::default());
    let refused = yard.staged(&bytes, 31, &Signer::usta());
    assert_eq!(refused, Err(Fault::WrongSignature));
    stands(&yard);
    assert!(!Signer::usta().has_signed(&yard.place));
}

#[test]
fn a_trial_asks_for_its_own_team() {
    let yard = Yard::new();
    let refused = yard.staged(
        &image_with(&App::default()),
        31,
        &Signer::on_trial(Some("T")),
    );
    assert_eq!(refused, Err(Fault::WrongSignature), "nobody has signed it");
    assert_eq!(Signer::on_trial(None), Signer::nobody());
    stands(&yard);
}

#[test]
fn an_app_with_another_name_or_changed_inside_is_refused() {
    let yard = Yard::new();
    let other = image_with(&App {
        identity: "dev.other.app",
        ..App::default()
    });
    let refused = yard.staged(&other, 31, &Signer::nobody());
    assert_eq!(refused, Err(Fault::WrongSignature));

    let folder = tempfile::tempdir().unwrap();
    let source = folder.path().join("source");
    put_app(&source.join("Usta.app"), &App::default());
    fs::write(source.join("Usta.app/Contents/Resources/noise"), "other").unwrap();
    fs::write(source.join("weight"), vec![7; 40]).unwrap();
    let mut changed = image_of(&source);
    changed.resize(changed.len().max(1_100_000), 0);
    let refused = yard.staged(&changed, 31, &Signer::nobody());
    assert!(refused.is_err());
    stands(&yard);
}

#[test]
fn a_refused_app_goes_though_a_program_of_usta_still_has_its_lock() {
    let yard = Yard::new();
    let beside = yard.place.with_file_name(".Usta.app.update");
    let neighbour = thread::spawn(move || {
        let until = Instant::now() + Duration::from_secs(60);
        while Instant::now() < until {
            if let Some(folder) = File::open(&beside).ok()
                && folder.try_lock_shared().is_ok()
            {
                return Some(folder);
            }
            thread::sleep(Duration::from_millis(1));
        }
        None
    });
    let bytes = image_with(&App {
        build: 29,
        ..App::default()
    });
    let refused = yard.staged(&bytes, 31, &Signer::nobody());
    assert_eq!(refused, Err(Fault::AnotherVersion));
    let held = neighbour.join().unwrap();
    assert!(held.is_some(), "the neighbour had the lock in time");
    stands(&yard);
}

#[test]
fn an_older_the_same_or_another_version_than_promised_is_refused() {
    let yard = Yard::new();
    for (inside, promised) in [(29, 29), (30, 30), (32, 31)] {
        let bytes = image_with(&App {
            build: inside,
            ..App::default()
        });
        let refused = yard.staged(&bytes, promised, &Signer::nobody());
        assert_eq!(
            refused,
            Err(Fault::AnotherVersion),
            "{inside} as {promised}"
        );
    }
    stands(&yard);
}

#[test]
fn a_version_for_a_newer_macos_says_so() {
    let yard = Yard::new();
    let bytes = image_with(&App {
        least_macos: "99.1",
        ..App::default()
    });
    let refused = yard.staged(&bytes, 31, &Signer::nobody());
    let needs = "99.1".to_owned();
    assert_eq!(refused, Err(Fault::OldMacos { needs }));
    stands(&yard);
}

#[test]
fn a_link_in_the_place_of_the_app_is_not_followed() {
    let yard = Yard::new();
    let folder = tempfile::tempdir().unwrap();
    let source = folder.path().join("source");
    put_app(&source.join("hidden/Usta.app"), &App::default());
    symlink("hidden/Usta.app", source.join("Usta.app")).unwrap();
    let refused = yard.staged(&image_of(&source), 31, &Signer::nobody());
    assert_eq!(refused, Err(Fault::AnotherVersion));
    stands(&yard);
}

#[test]
fn a_published_file_that_macos_does_not_open_is_not_called_damaged() {
    let yard = Yard::new();
    let refused = yard.staged(&vec![7; 2_000_000], 31, &Signer::nobody());
    assert_eq!(refused, Err(Fault::Tool { tool: "hdiutil" }));
    stands(&yard);
}

#[test]
fn without_rights_the_folder_is_named() {
    let yard = Yard::new();
    let folder = yard.place.parent().unwrap().to_owned();
    let bytes = image_with(&App::default());
    fs::set_permissions(&folder, fs::Permissions::from_mode(0o555)).unwrap();
    let refused = yard.staged(&bytes, 31, &Signer::nobody());
    fs::set_permissions(&folder, fs::Permissions::from_mode(0o755)).unwrap();
    assert_eq!(refused, Err(Fault::NoRights { folder }));
    stands(&yard);
}

#[test]
fn without_room_it_says_how_much_is_needed() {
    let yard = Yard::new();
    let disk = yard.folder.path().join("small");
    let image = yard.folder.path().join("small.dmg");
    fs::create_dir(&disk).unwrap();
    let with = [
        "create", "-quiet", "-size", "20m", "-fs", "HFS+", "-volname", "small",
    ];
    runs("/usr/bin/hdiutil", &with, &[&image]);
    let with = ["attach", "-quiet", "-nobrowse", "-mountpoint"];
    runs("/usr/bin/hdiutil", &with, &[&disk, &image]);
    let bytes = image_with(&App::default());
    let room = disk.join("update");
    let refused = Yard {
        room: room.clone(),
        ..Yard::new()
    }
    .staged(&bytes, 31, &Signer::nobody());
    runs(
        "/usr/bin/hdiutil",
        &["detach", "-quiet", "-force"],
        &[&disk],
    );
    let Err(Fault::NoRoom { needs, folder }) = refused else {
        panic!("{refused:?}");
    };
    assert!(needs > 64 * 1024 * 1024 && folder == room, "{needs}");
}

#[test]
fn an_image_nobody_of_usta_has_signed_is_not_even_opened() {
    let yard = Yard::new();
    let folder = tempfile::tempdir().unwrap();
    let source = folder.path().join("source");
    put_app(&source.join("Usta.app"), &App::default());
    fs::write(source.join("Install Usta"), "#!/bin/sh\n").unwrap();
    let bytes = image_of(&source);
    let signer = Signer::on_trial(Some("T"));
    let refused = yard.staged(&bytes, 31, &signer);
    assert_eq!(refused, Err(Fault::WrongSignature));
    stands(&yard);
    let image = source.with_extension("dmg");
    let refused = examine(&image, &offer(&bytes, 31), &signer, &yard.room);
    assert_eq!(refused, Err(Fault::WrongSignature), "by hand as well");
}

#[test]
fn an_image_for_installing_by_hand_is_known_to_come_from_the_internet() {
    let yard = Yard::new();
    let folder = tempfile::tempdir().unwrap();
    let source = folder.path().join("source");
    put_app(&source.join("Usta.app"), &App::default());
    let bytes = image_of(&source);
    let image = source.with_extension("dmg");
    fs::create_dir_all(&yard.room).unwrap();
    examine(&image, &offer(&bytes, 31), &Signer::nobody(), &yard.room).unwrap();
    let note = Command::new("/usr/bin/xattr")
        .args(["-p", "com.apple.quarantine"])
        .arg(&image)
        .output()
        .unwrap();
    let note = String::from_utf8(note.stdout).unwrap();
    assert!(
        note.starts_with("0081;") && note.contains(";Usta;"),
        "{note}"
    );
    assert!(!yard.room.join("disk").exists());
}

#[test]
fn a_folder_of_somebody_else_in_the_place_of_the_copy_stops_the_update() {
    let yard = Yard::new();
    let beside = yard.place.with_file_name(".Usta.app.update");
    let kept = beside.join("kept");
    fs::create_dir_all(&kept).unwrap();
    fs::write(kept.join("words"), "theirs").unwrap();
    fs::set_permissions(&kept, fs::Permissions::from_mode(0o555)).unwrap();
    let refused = yard.staged(&image_with(&App::default()), 31, &Signer::nobody());
    fs::set_permissions(&kept, fs::Permissions::from_mode(0o755)).unwrap();
    let folder = yard.place.parent().unwrap().to_owned();
    assert_eq!(refused, Err(Fault::Taken { folder }));
    assert_eq!(yard.build(), 30);
}
