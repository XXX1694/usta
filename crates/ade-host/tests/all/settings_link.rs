use std::fs;
use std::os::unix::fs::{PermissionsExt as _, symlink};

use ade_bridge::{Forwarder, Installer};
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

#[tokio::test(flavor = "multi_thread")]
async fn tasks_in_a_project_the_person_took_usta_out_of_begin_and_write_nothing_there() {
    let (folder, shop) = a_folder_with_a_shop();
    let installer = Installer::new(Forwarder::at(folder.path()));
    installer.install(&shop.root).unwrap();
    installer.goes_out_of(&shop.root).unwrap();
    let exclude = shop.root.join(".git/info/exclude");
    let excluded = fs::read_to_string(&exclude).unwrap_or_default();
    let mut yard = Yard::over(folder, shop).await;

    let asked = [
        (TaskPlace::Main, "Fix the rounding"),
        (TaskPlace::NewCopy, "Fix the sum"),
    ];
    for (place, task) in asked {
        let draft = QueueDraft {
            place,
            ..yard.draft(task)
        };
        let id = yard.adds(draft).await;
        let done = yard.is_in(id, QueueStep::Done).await;
        assert_eq!((done.place, done.reason), (place, None));
    }

    assert!(!yard.shop.root.join(".claude").exists());
    let now = fs::read_to_string(&exclude).unwrap_or_default();
    assert_eq!(now, excluded, "no line came into the repository");
    let pool = yard.shop.root.parent().unwrap().join("worktrees");
    let of_the_shop: Vec<_> = fs::read_dir(&pool).unwrap().flatten().collect();
    let slots = of_the_shop
        .iter()
        .flat_map(|held| fs::read_dir(held.path()).unwrap());
    let copies: Vec<_> = slots
        .flatten()
        .map(|slot| slot.path())
        .filter(|slot| slot.join(".git").is_file())
        .collect();
    assert_eq!(copies.len(), 1, "the second task got a copy of its own");
    for copy in copies {
        assert!(copy.join("result.txt").is_file(), "the agent worked there");
        assert!(!copy.join(".claude").exists(), "{}", copy.display());
    }
}
