use std::fs;
use std::process::{Command, Output};

use crate::support::release_yard::{Yard, a_yard_with_a_tag, checked};

const KEYS: &str = r#"  1) 11AA "Apple Development: Somebody (AAAAAAAAAA)"
  2) 22BB "Developer ID Application: Somebody (BBBBBBBBBB)"
     2 valid identities found
"#;

#[test]
fn a_release_from_this_mac_is_signed_and_told_to_apple_when_both_are_there() {
    let yard = a_yard_with_a_tag();
    checked(&yard, "passed");
    fs::write(yard.path("bin/security.keys"), KEYS).unwrap();
    let identity = |yard: &Yard| {
        let told = yard.run("release/identity.sh", &[]);
        String::from_utf8(told.stdout).unwrap()
    };
    assert_eq!(identity(&yard), "USTA_SIGN=22BB\nUSTA_NOTARY=\n");
    fs::write(yard.path("bin/xcrun.profile"), "").unwrap();
    assert_eq!(identity(&yard), "USTA_SIGN=22BB\nUSTA_NOTARY=usta-notary\n");
    let told = yard.run("publish.sh", &["v0.5.0-beta.28"]);
    assert!(told.status.success(), "{told:?}");
    let image = fs::read_to_string(yard.path("target/bundle/Usta.dmg")).unwrap();
    assert!(image.starts_with("build 28, signed 22BB, told usta-notary\n"));
    fs::remove_file(yard.path("bin/security.keys")).unwrap();
    assert_eq!(identity(&yard), "USTA_SIGN=-\nUSTA_NOTARY=\n");
}

fn signs(yard: &Yard, what: &str, identity: &str, notary: &str) -> (Output, String) {
    fs::remove_file(yard.path("bin/codesign.asked")).ok();
    let mut sh = Command::new("/bin/sh");
    let sh = sh.arg(yard.path("scripts/release/sign.sh"));
    let path = format!("{}:/usr/bin:/bin", yard.path("bin").display());
    let sh = sh.arg(yard.path(what)).env("PATH", path);
    let sh = sh.env("USTA_SIGN", identity).env("USTA_NOTARY", notary);
    let sh = sh.env("USTA_STAPLE_PAUSE", "0");
    let told = sh.output().unwrap();
    let asked = fs::read_to_string(yard.path("bin/codesign.asked")).unwrap_or_default();
    (told, asked)
}

#[test]
fn what_apple_refuses_stops_the_image_and_says_why() {
    let yard = Yard::with(&[]);
    fs::create_dir_all(yard.path("Usta.app")).unwrap();
    let (_, asked) = signs(&yard, "Usta.app", "-", "");
    assert!(asked.starts_with("codesign --force --sign - "), "{asked}");
    assert_eq!(asked.lines().count(), 1);
    assert_eq!(signs(&yard, "Usta.dmg", "-", "").1, "");

    let (told, asked) = signs(&yard, "Usta.app", "22BB", "");
    assert!(told.status.success(), "{told:?}");
    for word in [
        "--options runtime",
        "--timestamp",
        "entitlements.plist",
        "--sign 22BB",
    ] {
        assert!(asked.contains(word), "{word} in {asked}");
    }
    assert!(!asked.contains("notarytool"));

    fs::write(
        yard.path("bin/xcrun.verdict"),
        "  id: 77\n  status: Accepted\n",
    )
    .unwrap();
    let (told, asked) = signs(&yard, "Usta.app", "22BB", "usta-notary");
    assert!(told.status.success(), "{told:?}");
    assert!(asked.contains("notarytool submit"));
    assert!(
        asked
            .lines()
            .last()
            .unwrap()
            .starts_with("xcrun stapler staple")
    );

    fs::write(
        yard.path("bin/xcrun.verdict"),
        "  id: 77\n  status: Invalid\n",
    )
    .unwrap();
    let (told, asked) = signs(&yard, "Usta.app", "22BB", "usta-notary");
    assert!(!told.status.success());
    let said = String::from_utf8_lossy(&told.stderr).into_owned();
    assert!(said.contains("the log of 77"), "{said}");
    assert!(said.contains("Apple did not notarize Usta.app"), "{said}");
    assert!(!asked.contains("stapler"));
}

#[test]
fn the_host_in_the_app_is_signed_under_its_own_name_and_not_told_to_apple() {
    let yard = Yard::with(&[]);
    fs::create_dir_all(yard.path("Usta.app/Contents/MacOS")).unwrap();
    let host = "Usta.app/Contents/MacOS/usta-host";
    let (told, asked) = signs(&yard, host, "-", "");
    assert!(told.status.success(), "{told:?}");
    let begins = "codesign --force --identifier usta-host --sign - ";
    assert!(asked.starts_with(begins), "{asked}");
    let (told, asked) = signs(&yard, host, "22BB", "usta-notary");
    assert!(told.status.success(), "{told:?}");
    for word in ["--options runtime", "--identifier usta-host", "--sign 22BB"] {
        assert!(asked.contains(word), "{word} in {asked}");
    }
    assert!(
        !asked.contains("entitlements"),
        "it needs no rights: {asked}"
    );
    assert!(!asked.contains("notarytool"), "the app is told with it");
}

#[test]
fn a_ticket_that_does_not_come_at_once_is_asked_for_again() {
    let yard = Yard::with(&[]);
    fs::create_dir_all(yard.path("Usta.app")).unwrap();
    fs::write(yard.path("bin/xcrun.verdict"), "status: Accepted\n").unwrap();
    let staples = |busy: &str| {
        fs::write(yard.path("bin/xcrun.busy"), busy).unwrap();
        let (told, asked) = signs(&yard, "Usta.app", "22BB", "usta-notary");
        (told, asked.matches("stapler staple").count())
    };
    let (told, asked) = staples("2");
    assert!(told.status.success(), "{told:?}");
    assert_eq!(asked, 3);
    let (told, asked) = staples("99");
    assert!(!told.status.success());
    assert_eq!(asked, 6);
    let said = String::from_utf8_lossy(&told.stderr).into_owned();
    assert!(said.contains("the ticket of Apple for Usta.app did not come"));
}

#[test]
fn the_page_of_a_release_says_what_macos_will_say() {
    let yard = Yard::with(&[]);
    fs::write(yard.path("Usta.dmg"), "an image").unwrap();
    let image = yard.path("Usta.dmg").to_string_lossy().into_owned();
    let says = |yard: &Yard| {
        let told = yard.run("release/notes.sh", &[&image]);
        String::from_utf8(told.stdout).unwrap()
    };
    fs::write(yard.path("bin/codesign.team"), "TeamIdentifier=not set\n").unwrap();
    let unsigned = says(&yard);
    assert!(unsigned.contains("It is not signed") && unsigned.contains("Open Anyway"));
    fs::write(
        yard.path("bin/codesign.team"),
        "TeamIdentifier=BBBBBBBBBB\n",
    )
    .unwrap();
    let signed = says(&yard);
    assert!(signed.contains("Apple has not checked") && signed.contains("Open Anyway"));
    fs::write(yard.path("bin/xcrun.ticket"), "").unwrap();
    let checked = says(&yard);
    assert!(checked.contains("checked by Apple") && !checked.contains("Open Anyway"));
}
