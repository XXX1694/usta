use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use tempfile::TempDir;

use crate::script::script;

const PNG: &[u8] = b"\x89PNG\r\n\x1a\n";
const SAYS_ITS_SCENES: &str = r#"case "$1 ${2:-}" in "--scene ")
  echo 'usta: `--scene` needs one of: home, chat, saves, asks, permission, preview' >&2
  exit 1 ;;
esac"#;
const DRAWS: &str = r#"env > "$0.saw"
echo "$*" > "$0.asked"
{ cat "$USTA_SCRIPT"; echo "--"; } >> "$0.scripts"
sed -n 's/^screenshot //p' "$USTA_SCRIPT" | while read -r to; do
  printf '\211PNG\r\n\032\n' > "$to"
done
echo '{"ok":true}'"#;
const HAS_NO_DRIVER: &str = r#"echo "usta: GPUI_KIT_DRIVER asks for a run without a window, but this build has no driver and would open a real one" >&2
exit 1"#;
const HANGS: &str = r#"echo "$$" > "$0.pid"
echo "$TMPDIR" > "$0.room"
echo "still opening the harbour"
exec sleep 600"#;
const FORGETS_THE_PICTURE: &str = r#"echo '{"ok":true}'"#;
const STUMBLES: &str = r#"echo '{"ok":true}'
echo '{"ok":false,"error":"no element matches id:nowhere","line":"click id:nowhere"}'
exit 1"#;
const BUILDS_IT: &str = "cargo build -p ade-ui --features driver";
const PLAYED_AND_FELL: i32 = 1;
const NOT_PLAYED: i32 = 2;

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

struct Stage {
    room: TempDir,
}

impl Stage {
    fn whose_usta(does: &str) -> Self {
        let room = tempfile::tempdir().unwrap();
        script(
            &room.path().join("ade-ui"),
            &format!("{SAYS_ITS_SCENES}\n{does}"),
        );
        Self { room }
    }

    fn beside(&self, ending: &str) -> PathBuf {
        self.room.path().join(format!("ade-ui.{ending}"))
    }

    fn read(&self, ending: &str) -> String {
        fs::read_to_string(self.beside(ending)).unwrap_or_default()
    }

    fn picture(&self, name: &str) -> PathBuf {
        self.room.path().join("out").join(name)
    }

    fn plays(&self, asked: &[&str]) -> Output {
        Command::new(root().join("scripts/play.sh"))
            .args(asked)
            .arg("--program")
            .arg(self.room.path().join("ade-ui"))
            .arg("--out")
            .arg(self.room.path().join("out"))
            .env("USTA_SESSION", "of the person")
            .output()
            .unwrap()
    }

    fn saw(&self) -> BTreeMap<String, String> {
        let saw = self.read("saw");
        let pairs = saw.lines().filter_map(|line| line.split_once('='));
        pairs
            .map(|(name, value)| (name.to_owned(), value.to_owned()))
            .collect()
    }

    fn scripts(&self) -> Vec<Vec<String>> {
        let all = self.read("scripts");
        let each = all.split("--\n").filter(|script| !script.is_empty());
        each.map(|script| script.lines().map(str::to_owned).collect())
            .collect()
    }
}

fn said(told: &Output) -> String {
    String::from_utf8_lossy(&told.stderr).into_owned()
}

fn answered(told: &Output) -> Vec<PathBuf> {
    assert!(told.status.success(), "{}", said(told));
    let paths = String::from_utf8_lossy(&told.stdout).into_owned();
    paths.lines().map(PathBuf::from).collect()
}

fn refused(told: &Output, code: i32, words: &[&str]) {
    assert_eq!(told.status.code(), Some(code), "{}", said(told));
    assert!(told.stdout.is_empty(), "{told:?}");
    for word in words {
        assert!(said(told).contains(word), "{word} in {}", said(told));
    }
}

#[test]
fn the_remote_answers_with_the_picture_and_leaves_no_room_behind() {
    let stage = Stage::whose_usta(DRAWS);
    let made = answered(&stage.plays(&["scene", "home"]));
    assert_eq!(made.len(), 1);
    assert!(made[0].ends_with("out/en/black/home-1440x900.png"));
    assert_eq!(fs::read(&made[0]).unwrap(), PNG);
    assert_eq!(stage.read("asked").trim(), "--demo --scene home");
    let picture = format!("screenshot {}", made[0].display());
    let opened = ["wait 2500", "wait 6000", "wait 3000"];
    let whole = [
        opened.as_slice(),
        &["move 1 1", "wait 1300", &picture, "quit"],
    ]
    .concat();
    assert_eq!(stage.scripts(), [whole]);

    let saw = stage.saw();
    assert!(saw["GPUI_KIT_DRIVER"].starts_with("socket:/"), "{saw:?}");
    assert_eq!(saw["GPUI_KIT_DRIVER_SIZE"], "1440x900");
    assert_eq!(saw["USTA_NOT_COUNTED"], "1");
    assert_eq!(saw.get("USTA_SESSION"), None, "the stage heard the person");
    let room = Path::new(&saw["TMPDIR"]).parent().unwrap().to_owned();
    assert!(room.to_string_lossy().contains("/tmp/usta-play-"));
    assert!(Path::new(&saw["HOME"]).starts_with(&room), "{saw:?}");
    assert!(!room.exists(), "{} is left behind", room.display());
}

#[test]
fn orders_after_a_scene_are_played_before_the_picture_in_the_size_and_tongue_asked_for() {
    let stage = Stage::whose_usta(DRAWS);
    let asked = ["scene", "chat", "key cmd-,", "wait 900"];
    let dressed = ["--size", "1000x700", "--tongue", "ru", "--look", "light"];
    let made =
        answered(&stage.plays(&[asked.as_slice(), &dressed, &["--set", "USTA_CROWD=4"]].concat()));
    assert!(made[0].ends_with("out/ru/light/chat-1000x700.png"));
    assert_eq!(stage.scripts()[0][3..5], ["key cmd-,", "wait 900"]);
    let saw = stage.saw();
    let heard = |name: &str| saw.get(name).map(String::as_str);
    assert_eq!(heard("GPUI_KIT_DRIVER_SIZE"), Some("1000x700"));
    assert_eq!(heard("USTA_TONGUE"), Some("ru"));
    assert_eq!(heard("USTA_LOOK"), Some("light"));
    assert_eq!(heard("USTA_MOTION"), Some("reduced"));
    assert_eq!(heard("USTA_CROWD"), Some("4"));
    assert_eq!(heard("USTA_TIPS"), None);
}

#[test]
fn a_file_of_orders_brings_its_own_stage_with_it() {
    let stage = Stage::whose_usta(DRAWS);
    let steps = stage.room.path().join("crowded.txt");
    let text = "# only 1440x900-en\n# scene chat\n# env USTA_CROWD=7\n# tips\n# points\n\
                move 92 260\nscreenshot @OUT@-near.png\n";
    fs::write(&steps, text).unwrap();
    let made = answered(&stage.plays(&["steps", steps.to_str().unwrap()]));
    let picture = made[1].to_str().unwrap();
    assert!(picture.ends_with("out/en/black/crowded-1440x900.png"));
    assert_eq!(made.len(), 2, "the picture the orders took is not told");
    assert!(made[0].ends_with("crowded-1440x900-near.png"));
    let near = format!("screenshot {}", picture.replace(".png", "-near.png"));
    let whole = ["move 92 260", &near, "wait 1300"];
    assert_eq!(stage.scripts()[0][3..6], whole);
    assert_eq!(stage.saw()["USTA_CROWD"], "7");
    assert_eq!(stage.saw()["USTA_TIPS"], "1");

    fs::write(&steps, "key cmd-k\n").unwrap();
    let nowhere = stage.plays(&["steps", steps.to_str().unwrap()]);
    refused(&nowhere, NOT_PLAYED, &["# scene <name>", "--scene <name>"]);
    answered(&stage.plays(&["steps", steps.to_str().unwrap(), "--scene", "home"]));
    assert_eq!(stage.read("asked").trim(), "--demo --scene home");
}

#[test]
fn a_scene_that_was_started_before_is_started_twice_in_one_room() {
    let stage = Stage::whose_usta(DRAWS);
    let steps = root().join("scripts/shots/saves-restart-home.txt");
    answered(&stage.plays(&["steps", steps.to_str().unwrap()]));
    let scripts = stage.scripts();
    assert_eq!(scripts.len(), 2);
    assert_eq!(scripts[0].first().unwrap(), "wait 2500");
    assert_eq!(scripts[0].last().unwrap(), "quit");
    assert!(
        !scripts[0]
            .iter()
            .any(|order| order.starts_with("screenshot"))
    );
    assert!(
        scripts[1]
            .iter()
            .any(|order| order.starts_with("screenshot"))
    );
}

#[test]
fn an_unknown_scene_tongue_or_look_is_refused_with_the_ones_there_are() {
    let stage = Stage::whose_usta(DRAWS);
    let scene = stage.plays(&["scene", "hom"]);
    refused(
        &scene,
        NOT_PLAYED,
        &["no scene 'hom'. Known: home, chat, ", ", minute"],
    );
    let tongue = stage.plays(&["scene", "home", "--tongue", "kz"]);
    refused(&tongue, NOT_PLAYED, &["no tongue 'kz'. Known: en, kk, ru"]);
    let look = stage.plays(&["scene", "home", "--look", "pink"]);
    refused(
        &look,
        NOT_PLAYED,
        &["no look 'pink'. Known: black, ", "light"],
    );
    let word = stage.plays(&["scene", "home", "--set", "HOME=/somewhere"]);
    refused(&word, NOT_PLAYED, &["USTA_NAME=value"]);
    assert!(!stage.beside("saw").exists(), "something was played");
}

#[test]
fn without_a_program_or_with_one_that_has_no_driver_the_remote_says_how_to_build_it() {
    let none = Command::new(root().join("scripts/play.sh"))
        .args(["scene", "home", "--program", "/nowhere/ade-ui"])
        .output()
        .unwrap();
    refused(
        &none,
        NOT_PLAYED,
        &["no program at /nowhere/ade-ui", BUILDS_IT],
    );

    let stage = Stage::whose_usta(HAS_NO_DRIVER);
    let told = stage.plays(&["scene", "home"]);
    refused(&told, NOT_PLAYED, &["has no driver", BUILDS_IT]);
    assert!(!stage.picture("en/black/home-1440x900.log").exists());
}

#[test]
fn the_remote_listens_for_the_words_usta_really_says() {
    let source = |file: &str| fs::read_to_string(root().join("crates/ade-ui/src").join(file));
    let door = source("offscreen/mod.rs").unwrap();
    assert!(
        door.contains("but this build has no driver"),
        "a refusal in new words"
    );
    assert!(HAS_NO_DRIVER.contains("but this build has no driver"));
    let launch = source("launch.rs").unwrap();
    assert!(
        launch.contains("`--scene` needs one of: {}"),
        "the scenes in new words"
    );
    assert!(SAYS_ITS_SCENES.contains("`--scene` needs one of: "));
}

#[test]
fn a_play_that_hangs_is_stopped_and_its_last_words_are_kept() {
    let stage = Stage::whose_usta(HANGS);
    let told = stage.plays(&["scene", "home", "--patience", "1"]);
    let kept = stage.picture("en/black/home-1440x900.log");
    let words = [
        "did not answer in 1 s",
        "still opening the harbour",
        "--patience",
    ];
    refused(&told, PLAYED_AND_FELL, &words);
    assert!(said(&told).contains(kept.to_str().unwrap()));
    assert_eq!(
        fs::read_to_string(&kept).unwrap(),
        "still opening the harbour\n"
    );
    let lives = Command::new("kill")
        .args(["-0", stage.read("pid").trim()])
        .output()
        .unwrap();
    assert!(!lives.status.success(), "the program still runs");
    let room = stage.read("room");
    let room = Path::new(room.trim()).parent().unwrap();
    assert!(!room.exists(), "{} is left behind", room.display());
}

#[test]
fn a_play_without_its_picture_says_so_and_an_older_picture_does_not_pass_for_it() {
    let stage = Stage::whose_usta(FORGETS_THE_PICTURE);
    let picture = stage.picture("en/black/home-1440x900.png");
    fs::create_dir_all(picture.parent().unwrap()).unwrap();
    fs::write(&picture, PNG).unwrap();
    let told = stage.plays(&["scene", "home"]);
    refused(
        &told,
        PLAYED_AND_FELL,
        &["left no picture at", "home-1440x900.png"],
    );
    assert!(!picture.exists(), "the picture of an earlier run stayed");
    assert!(
        picture.with_extension("log").exists(),
        "what it said is lost"
    );
}

#[test]
fn an_order_that_fails_is_named_with_what_the_window_answered() {
    let stage = Stage::whose_usta(STUMBLES);
    let told = stage.plays(&["scene", "home", "click id:nowhere"]);
    let words = ["the order `click id:nowhere` failed: no element matches id:nowhere"];
    refused(&told, PLAYED_AND_FELL, &words);
    let kept = fs::read_to_string(stage.picture("en/black/home-1440x900.log")).unwrap();
    assert_eq!(kept.lines().count(), 2, "{kept}");
}

#[test]
fn a_feature_is_played_by_its_name_or_number_and_one_without_a_picture_says_why() {
    let stage = Stage::whose_usta(DRAWS);
    let map = root().join(".claude/skills/verify-usta/references/features");
    let list = fs::read_to_string(map.join("README.md")).unwrap();
    let names = list.lines().filter_map(|line| line.strip_prefix("- ["));
    let names: Vec<_> = names.filter_map(|line| line.split(']').next()).collect();
    let number = (names.iter().position(|name| *name == "home").unwrap() + 1).to_string();
    for asked in ["home", &number] {
        let made = answered(&stage.plays(&["feature", asked]));
        assert!(
            made[0].ends_with("out/en/black/home-1440x900.png"),
            "{asked}"
        );
    }
    let voice = fs::read_to_string(map.join("voice.md")).unwrap();
    let why = voice
        .lines()
        .find_map(|line| line.strip_prefix("No picture: "));
    let told = stage.plays(&["feature", "voice"]);
    refused(&told, NOT_PLAYED, &["has no picture: ", why.unwrap()]);
    let told = stage.plays(&["feature", "hearth"]);
    refused(
        &told,
        NOT_PLAYED,
        &["no feature 'hearth'. Known: first-start, demo, "],
    );
}

#[test]
fn a_feature_of_the_code_plays_in_a_project_and_a_home_made_for_it() {
    let stage = Stage::whose_usta(DRAWS);
    answered(&stage.plays(&["feature", "editor"]));
    let saw = stage.saw();
    let room = Path::new(&saw["TMPDIR"]).parent().unwrap().to_owned();
    let place = room.join("place");
    let store = place.join("usta.db");
    assert_eq!(
        stage.read("asked").trim(),
        format!("--data {}", store.display())
    );
    assert_eq!(Path::new(&saw["HOME"]), place.join("home"));
    assert_eq!(Path::new(&saw["USTA_DRIVER_FOLDER"]), place.join("shop"));
    assert_eq!(
        saw["USTA_HOST"], "0",
        "a real project would reach for the host"
    );
    let own = place.join("home/.local/bin");
    assert!(saw["PATH"].starts_with(own.to_str().unwrap()), "{saw:?}");
    let into_the_project = ["wait 2500", "wait 6000", "click id:home-start", "wait 3000"];
    assert_eq!(stage.scripts()[0][..4], into_the_project);
    assert!(!room.exists(), "{} is left behind", room.display());
}

#[test]
fn the_whole_table_of_pictures_is_taken_through_the_remote() {
    let takes = |stage: &Stage| {
        Command::new("/bin/sh")
            .arg(root().join("scripts/shots.sh"))
            .arg(stage.room.path().join("ade-ui"))
            .arg(stage.room.path().join("out"))
            .env("PLAY", "scripts/shots/asks.txt scripts/shots/tip-*.txt")
            .env("TONGUES", "en ru")
            .output()
            .unwrap()
    };
    let stage = Stage::whose_usta(DRAWS);
    let told = takes(&stage);
    let listed = String::from_utf8_lossy(&told.stdout).into_owned();
    assert!(told.status.success(), "{listed}{}", said(&told));
    let tips = fs::read_dir(root().join("scripts/shots")).unwrap();
    let tips = tips.filter(|file| {
        let name = file.as_ref().unwrap().file_name();
        name.to_string_lossy().starts_with("tip-")
    });
    assert_eq!(listed.lines().count(), (1 + tips.count()) * 2, "{listed}");
    assert!(
        listed.starts_with("ok en/black/asks-1440x900.png\n"),
        "{listed}"
    );
    assert!(stage.picture("ru/black/asks-1440x900.png").exists());

    let stage = Stage::whose_usta(FORGETS_THE_PICTURE);
    let told = takes(&stage);
    let listed = String::from_utf8_lossy(&told.stdout).into_owned();
    assert_eq!(told.status.code(), Some(1), "{listed}");
    assert!(
        listed.starts_with("none en/black/asks-1440x900.png\n"),
        "{listed}"
    );
}
