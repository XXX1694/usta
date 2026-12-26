use std::fs;

use ade_core::{Base, Notice, Project, QueueStep, Store};
use ade_project::Approvals;

use crate::yard::{Yard, a_folder_with_a_shop};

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
