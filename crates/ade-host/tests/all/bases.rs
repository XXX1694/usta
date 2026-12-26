use std::fs;
use std::path::Path;

use ade_core::{Base, Notice, Project, QueueReason, QueueStep, QueueTaskId, Store};
use ade_project::Approvals;

use crate::yard::{Yard, a_folder_with_a_shop, outfit};

const FILE: &str = "dev.sqlite3";

fn far_base() -> Base {
    Base::Server {
        engine: ade_core::Engine::Postgres,
        service: "db".to_owned(),
        name: "harbor_dev".to_owned(),
        variables: vec!["DATABASE_URL".to_owned()],
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn a_task_works_on_a_base_of_its_own() {
    let (folder, shop) = a_folder_with_a_shop();
    let common = shop.root.join(FILE);
    let base = Store::open(&common).unwrap();
    base.upsert_project(&Project::new("aral", "/work/aral"))
        .unwrap();
    drop(base);
    fs::write(shop.root.join(".gitignore"), "*.sqlite3\n.env\n").unwrap();
    let address = format!("DATABASE_URL=sqlite:///{}\n", common.display());
    fs::write(shop.root.join(".env"), &address).unwrap();
    let bases = [Base::File {
        path: FILE.to_owned(),
    }];
    let approvals = Approvals::at(folder.path());
    approvals.approve_bases(shop.id, &bases).unwrap();

    let mut yard = Yard::over(folder, shop).await;
    let id = yard.adds(yard.draft("one tells its base")).await;
    let done = yard.is_in(id, QueueStep::Done).await;
    let store = Store::open(&yard.at("usta.db")).unwrap();
    let session = store.session(done.session_id.unwrap()).unwrap().unwrap();
    let own = session.project_root.join(FILE);
    assert_eq!(yard.read("base"), format!("sqlite:///{}\n", own.display()));
    let ships = Store::open(&own).unwrap().projects().unwrap();
    assert_eq!(ships.len(), 1, "with the data of the common one");
}

#[tokio::test(flavor = "multi_thread")]
async fn a_task_whose_base_was_not_made_never_sees_the_common_one() {
    let (folder, shop) = a_folder_with_a_shop();
    let common = "postgres://app@localhost:5999/harbor_dev";
    fs::write(shop.root.join(".gitignore"), ".env\n").unwrap();
    fs::write(shop.root.join(".env"), format!("DATABASE_URL={common}\n")).unwrap();
    let approvals = Approvals::at(folder.path());
    approvals.approve_bases(shop.id, &[far_base()]).unwrap();

    let mut yard = Yard::over(folder, shop).await;
    let id = yard.adds(yard.draft("one tells its base")).await;
    yard.is_in(id, QueueStep::Done).await;
    let told = yard.read("base");
    assert!(told.starts_with(&format!("{common}_copy_")), "{told}");
    says_in_the_morning_that_it_had_none(&yard, id).await;
}

async fn says_in_the_morning_that_it_had_none(yard: &Yard, id: QueueTaskId) {
    let store = Store::open(&yard.at("usta.db")).unwrap();
    let begun = std::time::Instant::now();
    loop {
        let mornings = store.mornings().unwrap();
        let mut own = mornings.iter().filter(|morning| morning.task == id);
        if own.any(|morning| morning.notices.contains(&Notice::NoOwnBase)) {
            break;
        }
        assert!(begun.elapsed() < crate::window::PATIENCE, "{mornings:#?}");
        tokio::time::sleep(std::time::Duration::from_millis(50)).await;
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn a_base_that_came_along_with_the_private_files_becomes_its_own() {
    let (folder, shop) = a_folder_with_a_shop();
    let common = Store::open(&shop.root.join(FILE)).unwrap();
    common
        .upsert_project(&Project::new("aral", "/work/aral"))
        .unwrap();
    drop(common);
    fs::write(shop.root.join(".gitignore"), "*.sqlite3\n").unwrap();
    fs::write(shop.root.join(".worktreeinclude"), "*.sqlite3\n").unwrap();
    let approvals = Approvals::at(folder.path());
    let file = Base::File {
        path: FILE.to_owned(),
    };
    approvals.approve_bases(shop.id, &[file]).unwrap();

    let mut yard = Yard::over(folder, shop).await;
    let id = yard.adds(yard.draft("plain work")).await;
    let done = yard.is_in(id, QueueStep::Done).await;
    let store = Store::open(&yard.at("usta.db")).unwrap();
    let session = store.session(done.session_id.unwrap()).unwrap().unwrap();
    let copy = session.project_root;
    let brought = fs::read_to_string(copy.with_extension("brought.json")).unwrap();
    assert!(brought.contains(FILE), "{brought}");
    let record = fs::read_to_string(copy.with_extension("base.json")).unwrap();
    assert!(record.contains("\"is_made\": true"), "{record}");
}

async fn begins_anew_in_the_middle(
    mut yard: Yard,
    meanwhile: impl FnOnce(&Path),
) -> (Yard, QueueTaskId) {
    let id = yard.adds(yard.draft("one holds")).await;
    let working = yard.is_in(id, QueueStep::Working).await;
    let store = Store::open(&yard.at("usta.db")).unwrap();
    let session = store.session(working.session_id.unwrap()).unwrap().unwrap();
    drop(store);
    let shop = yard.shop.clone();
    drop(yard.window);
    let folder = yard.house.stops().await;
    meanwhile(&session.project_root.with_extension("base.json"));
    fs::write(folder.path().join("let-go"), "").unwrap();
    let mut yard = Yard::over(folder, shop).await;
    yard.is_in(id, QueueStep::Done).await;
    (yard, id)
}

#[tokio::test(flavor = "multi_thread")]
async fn after_a_restart_an_unreadable_record_never_leads_to_the_common_base() {
    let (folder, shop) = a_folder_with_a_shop();
    let common = "postgres://app@localhost:5999/harbor_dev";
    fs::write(shop.root.join(".gitignore"), ".env\n").unwrap();
    fs::write(shop.root.join(".env"), format!("DATABASE_URL={common}\n")).unwrap();
    let approvals = Approvals::at(folder.path());
    approvals.approve_bases(shop.id, &[far_base()]).unwrap();

    let yard = Yard::over(folder, shop).await;
    let is_torn = |record: &Path| {
        assert!(record.exists(), "{}", record.display());
        fs::write(record, "{ half").unwrap();
    };
    let (yard, id) = begins_anew_in_the_middle(yard, is_torn).await;
    let told = yard.read("base");
    assert!(told.contains(".invalid/"), "{told}");
    assert!(!told.contains("localhost"), "{told}");
    says_in_the_morning_that_it_had_none(&yard, id).await;
}

#[tokio::test(flavor = "multi_thread")]
async fn after_a_restart_an_unreadable_list_never_leads_to_the_common_base() {
    let (folder, shop) = a_folder_with_a_shop();
    let common = "postgres://app@localhost:5999/harbor_dev";
    fs::write(shop.root.join(".gitignore"), ".env\n").unwrap();
    fs::write(shop.root.join(".env"), format!("DATABASE_URL={common}\n")).unwrap();
    let approvals = Approvals::at(folder.path());
    approvals.approve_bases(shop.id, &[far_base()]).unwrap();
    let list = folder
        .path()
        .join("bases")
        .join(format!("{}.toml", shop.id));
    fs::write(&list, "[[bases]]\nkind = \"of a newer Usta\"\n").unwrap();

    let yard = Yard::over(folder, shop).await;
    let has_none = |record: &Path| assert!(!record.exists(), "{}", record.display());
    let (yard, id) = begins_anew_in_the_middle(yard, has_none).await;
    let told = yard.read("base");
    assert!(told.contains(".invalid/"), "{told}");
    assert!(!told.contains("localhost"), "{told}");
    says_in_the_morning_that_it_had_none(&yard, id).await;
}

#[tokio::test(flavor = "multi_thread")]
async fn a_task_whose_base_cannot_be_written_down_does_not_begin() {
    let (folder, shop) = a_folder_with_a_shop();
    drop(Store::open(&shop.root.join(FILE)).unwrap());
    fs::write(shop.root.join(".gitignore"), "*.sqlite3\n").unwrap();
    let file = Base::File {
        path: FILE.to_owned(),
    };
    let approvals = Approvals::at(folder.path());
    approvals.approve_bases(shop.id, &[file]).unwrap();
    let worktrees = outfit(folder.path()).worktrees;
    let pool = ade_git::Pool::new(&shop.root, &worktrees, 1).unwrap();
    fs::create_dir(pool.home().join("slot-1.base.json")).unwrap();

    let mut yard = Yard::over(folder, shop).await;
    let id = yard.adds(yard.draft("one tells its base")).await;
    let failed = yard.is_in(id, QueueStep::Failed).await;
    let reason = failed.reason;
    assert!(matches!(reason, Some(QueueReason::Copy(_))), "{reason:?}");
    assert_eq!(yard.read("started"), "", "no agent began");
}

#[tokio::test(flavor = "multi_thread")]
async fn a_task_does_not_see_the_common_base_when_the_list_cannot_be_read() {
    let (folder, shop) = a_folder_with_a_shop();
    let common = "postgres://app@localhost:5999/harbor_dev";
    fs::write(shop.root.join(".gitignore"), ".env\n").unwrap();
    fs::write(shop.root.join(".env"), format!("DATABASE_URL={common}\n")).unwrap();
    let approvals = Approvals::at(folder.path());
    approvals.approve_bases(shop.id, &[far_base()]).unwrap();
    let list = folder
        .path()
        .join("bases")
        .join(format!("{}.toml", shop.id));
    fs::write(&list, "[[bases]]\nkind = \"of a newer Usta\"\n").unwrap();
    assert!(approvals.load_bases(shop.id).is_err());

    let mut yard = Yard::over(folder, shop).await;
    let id = yard.adds(yard.draft("one tells its base")).await;
    yard.is_in(id, QueueStep::Done).await;
    let told = yard.read("base");
    assert!(told.contains(".invalid/"), "{told}");
}
