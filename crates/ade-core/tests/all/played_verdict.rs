use std::fs;
use std::process::{Command, Output};

use crate::played::{
    DRAWS, FORGETS_THE_PICTURE, PLAYED_AND_FELL, PNG, Stage, answered, refused, root, said,
};

const DRAWS_AND_STUMBLES: &str = r#"sed -n 's/^screenshot //p' "$USTA_SCRIPT" | while read -r to; do
  printf '\211PNG\r\n\032\n' > "$to"
done
echo '{"ok":false,"error":"no element matches id:nowhere","line":"click id:nowhere"}'
exit 1"#;
const DRAWS_AND_ENDS_BADLY: &str = r#"sed -n 's/^screenshot //p' "$USTA_SCRIPT" | while read -r to; do
  printf '\211PNG\r\n\032\n' > "$to"
done
echo '{"ok":true}'
echo "the harbour froze over"
exit 3"#;
const ANSWERS_IN_COLOUR: &str = r#"printf '\033[33m WARN\033[0m a font is missing\n'
echo '{"ok":true,"found":[{"id":"home-start","label":"Начать"}]}'
echo '{"ok":true,"windows":[{"title":"Usta","width":1440,"height":900}]}'"#;

fn takes(stage: &Stage) -> Output {
    Command::new("/bin/sh")
        .arg(root().join("scripts/shots.sh"))
        .arg(stage.room.path().join("ade-ui"))
        .arg(stage.room.path().join("out"))
        .env("PLAY", "scripts/shots/asks.txt scripts/shots/tip-*.txt")
        .env("TONGUES", "en ru")
        .output()
        .unwrap()
}

fn table_of(told: &Output) -> String {
    String::from_utf8_lossy(&told.stdout).into_owned()
}

#[test]
fn the_whole_table_of_pictures_is_taken_through_the_remote() {
    let stage = Stage::whose_usta(DRAWS);
    let told = takes(&stage);
    let listed = table_of(&told);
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
    let listed = table_of(&told);
    assert_eq!(told.status.code(), Some(1), "{listed}");
    assert!(
        listed.starts_with("none en/black/asks-1440x900.png\n"),
        "{listed}"
    );
}

#[test]
fn the_table_counts_a_play_that_fell_though_its_picture_was_drawn() {
    let stage = Stage::whose_usta(DRAWS_AND_STUMBLES);
    let told = takes(&stage);
    let listed = table_of(&told);
    assert_eq!(told.status.code(), Some(1), "{listed}");
    assert!(
        listed.starts_with("none en/black/asks-1440x900.png\n"),
        "{listed}"
    );
    assert!(!listed.contains("ok "), "{listed}");
    assert!(!stage.picture("en/black/asks-1440x900.png").exists());

    let of_an_earlier_day = stage.picture("en/black/asks-1440x900.png");
    fs::write(&of_an_earlier_day, PNG).unwrap();
    fs::remove_file(stage.room.path().join("ade-ui")).unwrap();
    let told = takes(&stage);
    let listed = table_of(&told);
    assert_eq!(told.status.code(), Some(1), "{listed}");
    assert!(
        !listed.contains("ok "),
        "a picture nobody took today passed: {listed}"
    );
}

#[test]
fn the_picture_of_a_play_that_fell_is_kept_under_a_name_that_says_so() {
    let stage = Stage::whose_usta(DRAWS_AND_STUMBLES);
    let told = stage.plays(&["scene", "home", "click id:nowhere"]);
    let kept = stage.picture("en/black/home-1440x900.fell.png");
    let words = [
        "the order `click id:nowhere` failed",
        "What the window showed at the end: ",
        kept.to_str().unwrap(),
    ];
    refused(&told, PLAYED_AND_FELL, &words);
    assert_eq!(fs::read(&kept).unwrap(), PNG);
    assert!(!stage.picture("en/black/home-1440x900.png").exists());
    let first = said(&told);
    let first = first.lines().next().unwrap();
    assert!(first.ends_with("home-1440x900.log"), "{first}");

    stage.now_does(DRAWS);
    answered(&stage.plays(&["scene", "home"]));
    assert!(!kept.exists(), "the picture of an earlier fall stayed");
}

#[test]
fn a_program_that_ends_badly_without_a_failed_order_is_a_play_that_fell() {
    let stage = Stage::whose_usta(DRAWS_AND_ENDS_BADLY);
    let told = stage.plays(&["scene", "home"]);
    let words = ["Usta ended with 3", "the harbour froze over"];
    refused(&told, PLAYED_AND_FELL, &words);
    assert!(!stage.picture("en/black/home-1440x900.png").exists());
    assert!(stage.picture("en/black/home-1440x900.fell.png").exists());
}

#[test]
fn what_every_order_answered_stays_beside_the_picture_of_a_play_that_went_well() {
    let stage = Stage::whose_usta(&format!("{ANSWERS_IN_COLOUR}\n{DRAWS}"));
    let made = answered(&stage.plays(&["scene", "home", "find id:home-start", "windows"]));
    assert_eq!(made.len(), 1, "the log is told as if the orders wrote it");
    assert!(made[0].ends_with("out/en/black/home-1440x900.png"));
    let kept = fs::read_to_string(stage.picture("en/black/home-1440x900.log")).unwrap();
    let said: Vec<_> = kept.lines().collect();
    assert_eq!(said[0], " WARN a font is missing", "{kept}");
    assert!(said[1].contains(r#""label":"Начать""#), "{kept}");
    assert!(said[2].contains(r#""windows""#), "{kept}");
}
