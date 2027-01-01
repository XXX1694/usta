use std::fs;
use std::process::{Command, Output};

use crate::script::script;
use crate::support::release_yard::{Yard, a_yard_with_a_tag};

const NM: &str = r#"cat "$0.$(basename "$4")""#;
const STRIP: &str = r#"[ -s "$(dirname "$0")/../target/bundle/Usta-names.txt.gz" ] || exit 1
echo "$1" >> "$0.asked""#;
const KEPT: &str = "target/bundle/Usta-names.txt.gz";
const KEYS: &str = "  1) 22BB \"Developer ID Application: Somebody (BBBBBBBBBB)\"\n";

fn listing(first: &str) -> String {
    let mut lines = vec![
        "0000000100000000 T __mh_execute_header".to_owned(),
        format!("0000000100001600 t {first}"),
        "0000000100001608 T _main".to_owned(),
    ];
    let more = (0..1200_u64).map(|n| {
        let at = 0x1_0000_2000 + n * 16;
        format!("{at:016x} t ade_core::work::step_{n}")
    });
    lines.extend(more);
    lines.push("0000000100900000 s _anon.0a1b.12".to_owned());
    lines.push("0000000100900040 D _ts_parse_table".to_owned());
    lines.join("\n") + "\n"
}

fn an_app(yard: &Yard, window: &str, host: &str) {
    fs::create_dir_all(yard.path("Usta.app/Contents/MacOS")).unwrap();
    for (program, names) in [("Usta", window), ("usta-host", host)] {
        fs::write(yard.path("Usta.app/Contents/MacOS").join(program), "code").unwrap();
        fs::write(yard.path(&format!("bin/nm.{program}")), names).unwrap();
    }
    script(&yard.path("bin/nm"), NM);
    script(&yard.path("bin/strip"), STRIP);
}

fn unpacked(yard: &Yard, file: &str) -> String {
    let told = Command::new("gzip")
        .arg("-dc")
        .arg(yard.path(file))
        .output();
    String::from_utf8(told.unwrap().stdout).unwrap()
}

fn packed(yard: &Yard, file: &str, text: &str) {
    fs::create_dir_all(yard.path(file).parent().unwrap()).unwrap();
    let plain = yard.path(file).with_extension("");
    fs::write(&plain, text).unwrap();
    let told = Command::new("gzip")
        .arg("-n")
        .arg("-f")
        .arg(&plain)
        .status();
    assert!(told.unwrap().success());
}

fn takes_the_names(yard: &Yard) -> Output {
    let app = yard.path("Usta.app").to_string_lossy().into_owned();
    let kept = yard.path(KEPT).to_string_lossy().into_owned();
    yard.run("release/names.sh", &[&app, &kept])
}

fn said(told: &Output) -> String {
    String::from_utf8_lossy(&told.stderr).into_owned()
}

#[test]
fn the_names_of_the_functions_leave_both_programs_and_stay_in_a_file() {
    let yard = Yard::with(&[]);
    an_app(
        &yard,
        &listing("ade_ui::app::run"),
        &listing("usta_host::main"),
    );
    let told = takes_the_names(&yard);
    assert!(told.status.success(), "{told:?}");
    let kept = unpacked(&yard, KEPT);
    let begins = "== Usta\n0x0 __mh_execute_header\n0x1600 ade_ui::app::run\n0x1608 _main\n";
    assert!(kept.starts_with(begins), "{}", &kept[..200]);
    let host = kept.split_once("== usta-host\n").unwrap().1;
    assert!(host.starts_with("0x0 __mh_execute_header\n0x1600 usta_host::main\n"));
    assert!(kept.contains("\n0x2010 ade_core::work::step_1\n"));
    assert!(!kept.contains("_ts_parse_table") && !kept.contains("_anon."));
    let stripped = fs::read_to_string(yard.path("bin/strip.asked")).unwrap();
    let stripped: Vec<&str> = stripped.lines().collect();
    assert_eq!(stripped.len(), 2, "{stripped:?}");
    assert!(stripped[0].ends_with("Usta.app/Contents/MacOS/Usta"));
    assert!(stripped[1].ends_with("Usta.app/Contents/MacOS/usta-host"));
}

#[test]
fn programs_without_names_keep_the_file_of_before_and_are_not_touched() {
    let yard = Yard::with(&[]);
    let bare = "0000000100000000 T __mh_execute_header\n";
    an_app(&yard, &listing("ade_ui::app::run"), bare);
    packed(&yard, KEPT, "== Usta\n0x0 of the build before\n");
    let told = takes_the_names(&yard);
    assert!(!told.status.success(), "{told:?}");
    let why = said(&told);
    assert!(why.contains("usta-host holds 1 of them"), "{why}");
    assert!(unpacked(&yard, KEPT).contains("of the build before"));
    assert!(!yard.path("bin/strip.asked").exists());

    let moved = listing("ade_ui::app::run").replacen("T __mh_execute_header", "T _other", 1);
    an_app(&yard, &moved, &listing("usta_host::main"));
    let told = takes_the_names(&yard);
    assert!(!told.status.success(), "{told:?}");
    let why = said(&told);
    assert!(why.contains("the start of Usta was not found"), "{why}");
    assert!(!yard.path("bin/strip.asked").exists());
}

#[test]
fn an_offset_of_a_journal_gets_its_function_back() {
    let yard = Yard::with(&[]);
    let names = "== Usta\n0x0 __mh_execute_header\n0x1600 ade_ui::app::run\n0x1640 <ade_ui::quit::Quit as core::fmt::Debug>::fmt\n== usta-host\n0x0 __mh_execute_header\n0x900 usta_host::main\n";
    packed(&yard, "names.txt.gz", names);
    let asks = |from: &str, program: &str, offsets: &[&str]| {
        let mut words = vec![from, program];
        words.extend(offsets);
        yard.run("release/named.sh", &words)
    };
    let file = yard.path("names.txt.gz").to_string_lossy().into_owned();
    let told = asks(&file, "Usta", &["0x1604", "1640", "0x1641", "0x0"]);
    assert!(told.status.success(), "{told:?}");
    let answers = String::from_utf8(told.stdout).unwrap();
    let answers: Vec<&str> = answers.lines().collect();
    assert_eq!(
        answers,
        [
            "0x1604 ade_ui::app::run + 0x4",
            "0x1640 ade_ui::app::run + 0x40",
            "0x1641 <ade_ui::quit::Quit as core::fmt::Debug>::fmt + 0x1",
            "0x0 before the first function",
        ]
    );
    let told = asks(&file, "usta-host", &["0x1604"]);
    assert_eq!(
        String::from_utf8_lossy(&told.stdout),
        "0x1604 usta_host::main + 0xd04\n"
    );
    assert!(said(&asks(&file, "Other", &["0x1604"])).contains("no names of Other"));
    assert!(said(&asks(&file, "Usta", &["main"])).contains("main is no offset"));
    assert!(!asks(&file, "Usta", &[]).status.success());

    let refused = asks("v0.5.0-beta.28", "Usta", &["0x1604"]);
    assert!(said(&refused).contains("the release v0.5.0-beta.28 holds no Usta-names.txt.gz"));
    fs::copy(&file, yard.path("bin/gh.names")).unwrap();
    let told = asks("v0.5.0-beta.28", "Usta", &["0x1604"]);
    assert_eq!(
        String::from_utf8_lossy(&told.stdout),
        "0x1604 ade_ui::app::run + 0x4\n"
    );
    let asked = yard.asked_of_github();
    assert!(asked.contains("release download v0.5.0-beta.28 --pattern Usta-names.txt.gz"));
}

#[test]
fn a_file_that_the_program_holds_twice_stops_the_image() {
    let yard = Yard::with(&[]);
    let picture: Vec<u8> = (0..40_000_u32)
        .flat_map(|n| n.wrapping_mul(2_654_435_761).to_le_bytes())
        .collect();
    fs::create_dir_all(yard.path("crates/ade-devices/assets/harbor")).unwrap();
    fs::write(
        yard.path("crates/ade-devices/assets/harbor/trips.png"),
        &picture,
    )
    .unwrap();
    fs::write(yard.path("crates/ade-devices/assets/small.svg"), "small").unwrap();
    let looks = |held: usize| {
        let program = [
            b"code".to_vec(),
            picture.repeat(held),
            b"small small".to_vec(),
        ]
        .concat();
        fs::write(yard.path("Usta"), program).unwrap();
        let (program, crates) = (yard.path("Usta"), yard.path("crates"));
        let told = Command::new("python3")
            .arg(yard.path("scripts/release/once.py"))
            .args([program, crates])
            .output();
        told.unwrap()
    };
    assert!(looks(0).status.success());
    assert!(looks(1).status.success());
    let told = looks(2);
    assert!(!told.status.success(), "{told:?}");
    let why = said(&told);
    assert!(
        why.contains("ade-devices/assets/harbor/trips.png stands 2 times in Usta"),
        "{why}"
    );
    assert!(why.contains("hold it in a static"), "{why}");
}

fn sent(yard: &Yard) -> Vec<String> {
    let asked = yard.asked_of_github();
    let acts = asked.lines().filter(|line| {
        ["release create", "release edit", "release upload v"]
            .iter()
            .any(|act| line.starts_with(act))
    });
    let named = |line: &str| match line.contains("Usta-names.txt.gz") {
        true => "names".to_owned(),
        false => line.split(' ').nth(1).unwrap_or_default().to_owned(),
    };
    acts.map(named).collect()
}

#[test]
fn the_names_go_out_with_a_new_release_and_never_undo_it() {
    let yard = Yard::with(&[]);
    fs::write(yard.path("Usta.dmg"), "an image").unwrap();
    fs::write(yard.path("notes.md"), "how to install it").unwrap();
    packed(&yard, "Usta-names.txt.gz", "== Usta\n");
    let image = yard.path("Usta.dmg").to_string_lossy().into_owned();
    yard.git(&["tag", "--no-sign", "v0.5.0-beta.28"]);
    let upload = |draft: Option<&str>| {
        fs::remove_file(yard.path("bin/gh.asked")).ok();
        fs::remove_file(yard.path("bin/gh.draft")).ok();
        if let Some(draft) = draft {
            fs::write(yard.path("bin/gh.draft"), draft).unwrap();
        }
        let told = yard.run("release/upload.sh", &["v0.5.0-beta.28", &image]);
        assert!(told.status.success(), "{told:?}");
        (sent(&yard), said(&told))
    };
    assert_eq!(upload(None).0, ["create", "names"]);
    assert_eq!(upload(Some("true")).0, ["upload", "edit", "names"]);
    assert!(upload(Some("false")).0.is_empty());
    fs::write(yard.path("bin/gh.no-names"), "").unwrap();
    let (acts, why) = upload(None);
    assert_eq!(acts, ["create", "names"]);
    assert!(why.contains("the names of the functions of v0.5.0-beta.28 were not uploaded"));
    fs::remove_file(yard.path("Usta-names.txt.gz")).unwrap();
    assert_eq!(upload(None).0, ["create"]);
}

#[test]
fn what_github_built_brings_the_names_of_its_functions_along() {
    let yard = a_yard_with_a_tag();
    for (name, says) in [
        ("made", "22\n"),
        ("green", "11\n"),
        ("passed", "crates lint window\n"),
        ("walked", "33\n"),
        ("ended", "success\n"),
    ] {
        fs::write(yard.path(&format!("bin/gh.{name}")), says).unwrap();
    }
    fs::write(yard.path("bin/security.keys"), KEYS).unwrap();
    let finish = || {
        fs::remove_file(yard.path("bin/gh.asked")).ok();
        let told = yard.run("release/finish.sh", &["v0.5.0-beta.28"]);
        assert!(told.status.success(), "{told:?}");
        said(&told)
    };
    packed(&yard, KEPT, "== Usta\n0x0 of a build before\n");
    let why = finish();
    assert!(
        why.contains("the run 22 holds no names of the functions"),
        "{why}"
    );
    assert_eq!(sent(&yard), ["create"]);
    assert!(!yard.path(KEPT).exists(), "the names of another build went");

    packed(&yard, "bin/gh.names.gz", "== Usta\n0x0 of this run\n");
    fs::rename(yard.path("bin/gh.names.gz"), yard.path("bin/gh.names")).unwrap();
    finish();
    assert!(unpacked(&yard, KEPT).contains("of this run"));
    assert!(
        yard.asked_of_github()
            .contains("run download 22 --name Usta-names")
    );
    assert_eq!(sent(&yard), ["create", "names"]);
}
