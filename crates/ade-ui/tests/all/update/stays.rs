use std::fs;
use std::path::Path;

use ade_ui::release::PROVES_ITSELF;
use tempfile::TempDir;

use super::*;

struct Installed {
    folder: TempDir,
    program: PathBuf,
    room: PathBuf,
}

fn installed(build: u32) -> Installed {
    let folder = tempfile::tempdir().unwrap();
    let contents = folder.path().join("Apps/Usta.app/Contents");
    let program = contents.join("MacOS/Usta");
    fs::create_dir_all(contents.join("MacOS")).unwrap();
    fs::write(&program, "").unwrap();
    let info = format!(
        "<key>CFBundleIdentifier</key><string>dev.usta.app</string>\
         <key>CFBundleShortVersionString</key><string>0.3.0</string>\
         <key>CFBundleVersion</key><string>{build}</string>"
    );
    fs::write(contents.join("Info.plist"), info).unwrap();
    let room = folder.path().join("update");
    fs::create_dir(&room).unwrap();
    Installed {
        folder,
        program,
        room,
    }
}

impl Installed {
    fn is_put_in_place(&self, tag: &str) {
        fs::write(self.room.join("replaced"), tag).unwrap();
        fs::create_dir_all(self.beside()).unwrap();
    }

    fn beside(&self) -> PathBuf {
        self.folder.path().join("Apps/.Usta.app.update")
    }

    fn has_stayed(&self) -> bool {
        self.room.join("arrived").exists()
    }

    fn opens(&self, cx: &mut VisualTestContext) {
        let (program, room) = (self.program.clone(), self.room.clone());
        cx.update(|_, cx| release::begins(program, room, cx))
            .detach();
        cx.run_until_parked();
    }
}

fn some_time(cx: &mut VisualTestContext) {
    cx.executor().advance_clock(PROVES_ITSELF);
    cx.run_until_parked();
}

#[gpui_kit::test]
fn a_new_version_has_stayed_when_it_has_lived_with_its_history(cx: &mut TestAppContext) {
    let (_shell, cx) = open(cx, None);
    let usta = installed(41);
    usta.is_put_in_place("0.3.0-beta.41");
    usta.opens(cx);
    some_time(cx);
    assert!(!usta.has_stayed(), "the history is not open yet");
    assert!(usta.beside().exists());

    cx.update(|_, cx| release::has_its_history(cx));
    cx.run_until_parked();
    assert!(!usta.has_stayed(), "a first picture can still go wrong");
    some_time(cx);
    assert!(usta.has_stayed(), "also when the history opened late");
    assert!(!usta.beside().exists(), "the old one goes then");
}

#[gpui_kit::test]
fn a_new_version_that_is_closed_like_any_other_has_stayed_too(cx: &mut TestAppContext) {
    let usta = installed(41);
    usta.is_put_in_place("0.3.0-beta.41");
    let (program, room) = (usta.program.clone(), usta.room.clone());
    cx.update(|cx| release::begins(program, room, cx)).detach();
    cx.run_until_parked();
    assert!(!usta.has_stayed());
    cx.quit();
    assert!(usta.has_stayed(), "nobody brings the old one back then");
}

#[gpui_kit::test]
fn another_version_proves_nothing_for_the_new_one(cx: &mut TestAppContext) {
    let (_shell, cx) = open(cx, None);
    let usta = installed(31);
    usta.is_put_in_place("0.3.0-beta.41");
    let kept = fs::File::open(usta.beside()).unwrap();
    kept.try_lock_shared().unwrap();
    cx.update(|_, cx| release::has_its_history(cx));
    let arrival = ade_release::Arrival::of(&usta.program, &usta.room).unwrap();
    assert!(!arrival.is_new() && !arrival.stays() && !arrival.tidies());
    assert!(usta.beside().exists() && !usta.has_stayed());
}

fn comes_back_with(words: &str, room: &Path, cx: &mut VisualTestContext) -> (String, String) {
    fs::write(room.join("came-back"), words).unwrap();
    let program = std::env::current_exe().unwrap();
    let room = room.to_owned();
    cx.update(|_, cx| release::begins(program, room, cx))
        .detach();
    cx.run_until_parked();
    says(cx)
}

#[gpui_kit::test]
fn the_old_version_says_why_it_is_back(cx: &mut TestAppContext) {
    let (_shell, cx) = at_home(cx);
    let _stand = Stand::with(Way::Itself, cx);
    let room = tempfile::tempdir().unwrap();
    for (words, line, act) in [
        ("", "Did not start", "Retry"),
        ("no rights\n/Applications", "Can’t write here", "Show"),
        (
            "forbidden by macOS\n/Applications",
            "macOS said no",
            "Allow",
        ),
        ("wrong signature\n", "Wrong signature", "Retry"),
        ("another version\n", "Did not work", "Retry"),
    ] {
        let told = comes_back_with(words, room.path(), cx);
        assert_eq!(told, said(&format!("Usta 0.3, {line}"), line), "{words}");
        click(ids::BAR_VERSION, cx);
        assert_eq!(label(ids::QUESTION_ANSWER, cx), act, "{words}");
        click(ids::QUESTION_CANCEL, cx);
    }
}
