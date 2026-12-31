use std::fs;
use std::path::Path;
use std::process::{Command, Output};

use crate::script::script;
use crate::support::release_yard::{Yard, a_yard_with_a_tag, checked, walked};

const KEYS: &str = r#"  1) 11AA "Apple Development: Somebody (AAAAAAAAAA)"
  2) 22BB "Developer ID Application: Somebody (BBBBBBBBBB)"
     2 valid identities found
"#;

#[test]
fn a_release_from_this_mac_is_signed_and_told_to_apple_when_both_are_there() {
    let yard = a_yard_with_a_tag();
    checked(&yard, "passed");
    walked(&yard);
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
fn every_release_says_in_a_few_words_what_it_is_good_for() {
    let headlines = include_str!("../../../../scripts/release/headlines.txt");
    for tongue in ["en", "ru", "kk"] {
        let begins = format!("{}|{tongue}|", env!("CARGO_PKG_VERSION"));
        let words = headlines
            .lines()
            .find_map(|line| line.strip_prefix(&begins));
        let words = words.unwrap_or_else(|| panic!("no headline begins with {begins}"));
        assert!((1..=24).contains(&words.chars().count()), "{words}");
    }
}

#[test]
fn the_page_of_a_release_says_what_macos_will_say() {
    let yard = Yard::with(&[]);
    fs::write(yard.path("Usta.dmg"), "an image").unwrap();
    let image = yard.path("Usta.dmg").to_string_lossy().into_owned();
    let says = |yard: &Yard| {
        let told = yard.run("release/notes.sh", &[&image, "9.9.9"]);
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

fn whats_new(yard: &Yard, version: &str) -> String {
    let told = yard.run("release/whats-new.sh", &[version]);
    assert!(told.status.success(), "{told:?}");
    String::from_utf8(told.stdout).unwrap()
}

fn points(page: &str) -> Vec<&str> {
    page.lines().filter(|line| line.starts_with("- ")).collect()
}

#[test]
fn the_page_of_a_release_begins_with_what_a_person_gets() {
    let yard = Yard::with(&[]);
    let many: String = (1..=9).map(|n| format!("- Thing {n}.\n")).collect();
    let journal = format!(
        "# Changelog\n\n## 9.9.9-beta, today\n\nA small release.\n\n### Added\n\n- A door.\n\n\
         ### Fixed\n\n- A window.\n\n### Known limits\n\n- No roof.\n\n\
         ## 9.9.8-beta, before\n\n{many}\n### Added\n\n- A detail.\n"
    );
    fs::write(yard.path("CHANGELOG.md"), journal).unwrap();
    let headlines = "9.9.9|en|A house\n9.9.9|ru|Дом\n9.9.8|en|Things\n";
    fs::write(yard.path("scripts/release/headlines.txt"), headlines).unwrap();
    fs::write(yard.path("bin/xcrun.ticket"), "").unwrap();
    let told = yard.run("release/notes.sh", &["Usta.dmg", "9.9.9"]);
    let page = String::from_utf8(told.stdout).unwrap();
    let begins = "<!-- usta en: A house -->\n<!-- usta ru: Дом -->\n\
                  ## A house · Дом\n\nA small release.\n\n- A door.\n- A window.\n\n";
    assert!(page.starts_with(begins), "{page}");
    assert!(page.find("- A window.") < page.find("Download `Usta.dmg`"));
    let page = whats_new(&yard, "9.9.8");
    assert_eq!(points(&page).len(), 7, "{page}");
    assert!(!page.contains("A detail") && !page.contains("A small release"));
    assert_eq!(whats_new(&yard, "9.9"), "");
}

#[test]
fn the_journal_of_this_version_gives_three_to_seven_lines_without_inner_names() {
    let yard = Yard::with(&[]);
    let journal = include_str!("../../../../CHANGELOG.md");
    fs::write(yard.path("CHANGELOG.md"), journal).unwrap();
    let page = whats_new(&yard, env!("CARGO_PKG_VERSION"));
    let points = points(&page);
    assert!((3..=7).contains(&points.len()), "{page}");
    for point in points {
        for inner in ["ade-", "::", ".rs", ".sh", "Б-"] {
            assert!(!point.contains(inner), "{inner} in {point}");
        }
    }
}

#[test]
fn what_github_built_and_checked_is_signed_here_and_goes_out() {
    let yard = a_yard_with_a_tag();
    let refuses = |why: &str| {
        let told = yard.run("release/finish.sh", &["v0.5.0-beta.28"]);
        assert!(!told.status.success(), "{told:?}");
        let refused = String::from_utf8_lossy(&told.stderr).into_owned();
        assert!(refused.contains(why), "{refused}");
        assert!(!yard.asked_of_github().contains("release create"));
    };
    let github = |name: &str, says: &str| {
        fs::write(yard.path(&format!("bin/gh.{name}")), says).unwrap();
    };
    refuses("GitHub has not built an image for it");
    github("made", "22\n");
    refuses("GitHub has no green check of ");
    github("parts", "lint success\ncrates failure\nwindow success\n");
    refuses("GitHub has no green check of ");
    github("parts", "lint success\ncrates success\n");
    refuses("GitHub has no green check of ");
    github(
        "parts",
        "lint success\ncrates success\nwindow success\nquick failure\n",
    );
    refuses("GitHub has no green check of ");
    github("parts", "lint success\ncrates success\nwindow success\n");
    refuses("nobody walked ");
    github("walk", "failure\n");
    refuses("nobody walked ");
    github("walk", "success\n");
    refuses("the image of GitHub is not there yet (it is being built)");
    github("walk", "");
    github("parts", "");
    github("green", "11\n");
    refuses("GitHub has no green check of ");
    github("passed", "crates window\n");
    refuses("GitHub has no green check of ");
    github("passed", "crates lint window\n");
    refuses("nobody walked ");
    github("walked", "33\n");
    refuses("the image of GitHub is not there yet (it is being built)");
    github("ended", "failure\n");
    refuses("the image of GitHub is not there yet (failure)");
    github("ended", "success\n");
    refuses("this Mac has no Developer ID");
    fs::write(yard.path("bin/security.keys"), KEYS).unwrap();

    let told = yard.run("release/finish.sh", &["v0.5.0-beta.28"]);
    assert!(told.status.success(), "{told:?}");
    let image = fs::read_to_string(yard.path("target/bundle/Usta.dmg")).unwrap();
    assert_eq!(
        image,
        "wrapped what GitHub built, signed 22BB\n0.5.0 (28)\n"
    );
    let asked = yard.asked_of_github();
    assert!(asked.contains("run download 22 --name Usta"), "{asked}");
    let made = asked
        .lines()
        .find(|line| line.starts_with("release create v0.5.0-beta.28 "))
        .unwrap_or(asked.lines().last().unwrap());
    assert!(made.starts_with("release create v0.5.0-beta.28 "), "{made}");
}

#[test]
fn a_part_of_the_check_has_a_report_of_its_own() {
    let yard = Yard::with(&[]);
    let from = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../scripts/check.sh");
    fs::copy(from, yard.path("scripts/check.sh")).unwrap();
    yard.with_check_lint_stands();
    yard.git(&["add", "-A"]);
    yard.commit("the real check");
    let cargo = r#"echo "$*" >> "$0.asked"
echo "test a::sharp_one ... ok"
echo "test result: ok. 3 passed; 0 failed; 0 ignored""#;
    script(&yard.path("bin/cargo"), cargo);
    let mut ran = Vec::new();
    for part in ["lint", "crates"] {
        fs::remove_file(yard.path("bin/cargo.asked")).ok();
        let told = yard.run("check.sh", &[part]);
        assert!(told.status.success(), "{told:?}");
        ran.push(fs::read_to_string(yard.path("bin/cargo.asked")).unwrap());
        let reports = fs::read_dir(yard.path("target/check")).unwrap();
        let mut names = reports.map(|entry| entry.unwrap().file_name().into_string().unwrap());
        assert!(names.any(|name| name.ends_with(&format!("-{part}.txt"))));
    }
    assert!(ran[0].contains("fmt --all") && !ran[0].contains("test "));
    assert!(ran[1].contains("test --workspace --exclude ade-ui") && !ran[1].contains("clippy"));
    assert!(!yard.run("check.sh", &["everything"]).status.success());
}
