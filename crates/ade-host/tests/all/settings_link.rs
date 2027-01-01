use std::fs;
use std::os::unix::fs::{PermissionsExt as _, symlink};

use ade_core::{QueueDraft, QueueReason, QueueStep, TaskPlace};

use crate::yard::{Yard, a_folder_with_a_shop};

const THEIRS: &str = "{ \"model\": \"opus\" }";
const OF_AN_OLDER_USTA: &str = r#"{"hooks":{"Stop":[{"hooks":[{"type":"command","command":"'/earlier/bin/usta-hook' ask Stop"}]}]}}"#;

#[tokio::test(flavor = "multi_thread")]
async fn a_task_begins_in_a_folder_whose_settings_are_a_link_and_the_link_stays() {
    let (folder, shop) = a_folder_with_a_shop();
    let (kept, link) = (
        shop.root.join("conf/local.json"),
        shop.root.join(".claude/settings.local.json"),
    );
    for file in [&kept, &link] {
        fs::create_dir_all(file.parent().unwrap()).unwrap();
    }
    fs::write(&kept, THEIRS).unwrap();
    symlink("../conf/local.json", &link).unwrap();
    let mut yard = Yard::over(folder, shop).await;
    let draft = QueueDraft {
        place: TaskPlace::Main,
        ..yard.draft("Fix the rounding")
    };

    let id = yard.adds(draft).await;

    let done = yard.is_in(id, QueueStep::Done).await;
    assert_eq!((done.place, done.reason), (TaskPlace::Main, None));
    assert!(yard.shop.root.join("result.txt").exists());
    assert!(
        fs::symlink_metadata(&link)
            .unwrap()
            .file_type()
            .is_symlink()
    );
    assert_eq!(fs::read_to_string(&kept).unwrap(), THEIRS);
}

#[tokio::test(flavor = "multi_thread")]
async fn a_task_begins_beside_settings_that_may_only_be_read_and_they_stay() {
    let (folder, shop) = a_folder_with_a_shop();
    let file = shop.root.join(".claude/settings.local.json");
    fs::create_dir_all(file.parent().unwrap()).unwrap();
    fs::write(&file, THEIRS).unwrap();
    fs::set_permissions(&file, fs::Permissions::from_mode(0o444)).unwrap();
    let mut yard = Yard::over(folder, shop).await;
    let draft = QueueDraft {
        place: TaskPlace::Main,
        ..yard.draft("Fix the rounding")
    };

    let id = yard.adds(draft).await;

    let done = yard.is_in(id, QueueStep::Done).await;
    assert_eq!((done.place, done.reason), (TaskPlace::Main, None));
    assert_eq!(fs::read_to_string(&file).unwrap(), THEIRS);
    let kept = fs::metadata(&file).unwrap().permissions();
    assert_eq!(kept.mode() & 0o777, 0o444);
}

#[tokio::test(flavor = "multi_thread")]
async fn lines_of_an_older_usta_behind_a_link_still_keep_a_task_from_beginning() {
    let (folder, shop) = a_folder_with_a_shop();
    let (kept, link) = (
        shop.root.join("conf/local.json"),
        shop.root.join(".claude/settings.local.json"),
    );
    for file in [&kept, &link] {
        fs::create_dir_all(file.parent().unwrap()).unwrap();
    }
    fs::write(&kept, OF_AN_OLDER_USTA).unwrap();
    symlink("../conf/local.json", &link).unwrap();
    let mut yard = Yard::over(folder, shop).await;
    let draft = QueueDraft {
        place: TaskPlace::Main,
        ..yard.draft("Fix the rounding")
    };

    let id = yard.adds(draft).await;

    let failed = yard.is_in(id, QueueStep::Failed).await;
    let Some(QueueReason::Hooks(why)) = &failed.reason else {
        panic!("{failed:?}");
    };
    assert!(why.contains("lines of an older Usta"), "{why}");
    assert!(why.contains("put a file in the place of the link"), "{why}");
    assert_eq!(yard.read("started"), "", "no agent began");
    assert_eq!(fs::read_to_string(&kept).unwrap(), OF_AN_OLDER_USTA);
}
