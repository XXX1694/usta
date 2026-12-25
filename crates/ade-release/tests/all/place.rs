use std::fs;
use std::os::unix::fs::{PermissionsExt as _, symlink};

use ade_release::{Elsewhere, Fault, Place};

use crate::yard::{App, Yard, image_of, put_app, runs};

#[test]
fn a_place_is_the_app_itself_also_behind_a_link() {
    let yard = Yard::new();
    let program = yard.place.join("Contents/MacOS/Usta");
    assert_eq!(Place::of(&program).unwrap().bundle(), yard.place);
    let link = yard.folder.path().join("Link.app");
    symlink(&yard.place, &link).unwrap();
    let through = Place::of(&link.join("Contents/MacOS/Usta")).unwrap();
    assert_eq!(through.bundle(), yard.place, "the link stays a link");
}

#[test]
fn a_program_that_is_no_app_has_no_place() {
    let own = std::env::current_exe().unwrap();
    assert_eq!(Place::of(&own), Err(Fault::Elsewhere(Elsewhere::NoApp)));
    let gone = own.with_file_name("gone");
    assert_eq!(Place::of(&gone), Err(Fault::Elsewhere(Elsewhere::NoApp)));
}

#[test]
fn an_app_macos_has_moved_away_is_not_replaced() {
    let folder = tempfile::tempdir().unwrap();
    let moved = folder.path().join("AppTranslocation/0A/d/Usta.app");
    put_app(&moved, &App::default());
    let found = Place::of(&moved.join("Contents/MacOS/Usta"));
    assert_eq!(found, Err(Fault::Elsewhere(Elsewhere::Moved)));
}

#[test]
fn an_app_in_its_image_is_not_replaced() {
    let folder = tempfile::tempdir().unwrap();
    let source = folder.path().join("source");
    put_app(&source.join("Usta.app"), &App::default());
    image_of(&source);
    let (image, disk) = (source.with_extension("dmg"), folder.path().join("disk"));
    fs::create_dir(&disk).unwrap();
    let with = ["attach", "-quiet", "-nobrowse", "-readonly", "-mountpoint"];
    runs("/usr/bin/hdiutil", &with, &[&disk, &image]);
    let found = Place::of(&disk.join("Usta.app/Contents/MacOS/Usta"));
    runs(
        "/usr/bin/hdiutil",
        &["detach", "-quiet", "-force"],
        &[&disk],
    );
    assert_eq!(found, Err(Fault::Elsewhere(Elsewhere::Image)));
}

#[test]
fn a_folder_or_an_app_nobody_may_change_is_named() {
    let yard = Yard::new();
    let folder = yard.place.parent().unwrap().to_owned();
    for closed in [&folder, &yard.place] {
        fs::set_permissions(closed, fs::Permissions::from_mode(0o555)).unwrap();
        let found = Place::at(&yard.place);
        fs::set_permissions(closed, fs::Permissions::from_mode(0o755)).unwrap();
        let folder = folder.clone();
        assert_eq!(found, Err(Fault::NoRights { folder }));
    }
}
