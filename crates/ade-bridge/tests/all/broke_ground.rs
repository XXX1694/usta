#![cfg(unix)]

use std::fs;
use std::os::unix::fs::symlink;

use ade_bridge::broke::Finding;
use ade_core::{Base, Store};
use ade_services::{Bases, Work};

use crate::broke::{Talk, culprit, seek};
use crate::script::script;

#[tokio::test(flavor = "multi_thread")]
async fn a_check_that_only_works_in_the_folder_of_the_project_excuses_no_message() {
    let mut talk = Talk::new();
    talk.turns(11);
    let marks = talk.kept().holds_the_stands().unwrap();
    let after = |turn: usize| marks[turn].points[0].taken_at;
    let folder = talk.folder.path().canonicalize().unwrap();
    let run = format!("test \"$(pwd -P)\" = '{}'", folder.display());
    let mut quest = talk.quest(&run);
    quest.records = vec![(after(10), true), (after(11), false)];
    assert_eq!(seek(quest).await.finding, Finding::FailsApart);
    let nobody_knows = seek(talk.quest(&run)).await.finding;
    assert_eq!(nobody_knows, Finding::Always { since: 0 });
}

#[tokio::test(flavor = "multi_thread")]
async fn a_base_in_a_file_of_the_project_is_not_reached_by_the_old_code() {
    let mut talk = Talk::new();
    let folder = talk.folder.path().canonicalize().unwrap();
    let base = folder.join("dev.sqlite3");
    talk.write(".gitignore", ".env\n*.sqlite3\n");
    talk.write(".env", &format!("DATABASE={}\n", base.display()));
    talk.write("dev.sqlite3", "today\n");
    talk.turns(5);
    let run = "eval \"$(cat .env)\"; echo changed >> \"$DATABASE\"; test ! -e total.txt";
    let heard = seek(talk.quest(run)).await;
    assert_eq!(culprit(&heard).turns[0].message.note, "Message 5");
    assert_eq!(fs::read_to_string(&base).unwrap(), "today\n");
}

#[tokio::test(flavor = "multi_thread")]
async fn a_base_of_a_folder_opened_by_another_name_is_not_reached_either() {
    let mut talk = Talk::new();
    let opened = talk.home.path().join("opened");
    symlink(talk.folder.path(), &opened).unwrap();
    let base = opened.join("dev.sqlite3");
    talk.write(".gitignore", ".env\nlinks/\n*.sqlite3\n");
    talk.write(".env", &format!("BASE={}\n", base.display()));
    talk.write("dev.sqlite3", "today\n");
    let links = talk.folder.path().join("links");
    fs::create_dir(&links).unwrap();
    symlink(&base, links.join("base")).unwrap();
    talk.turns(4);
    let run = "eval \"$(cat .env)\"; echo by the name >> \"$BASE\"; \
               echo by the link >> links/base; test ! -e total.txt";
    let mut quest = talk.quest(run);
    quest.folder = opened;
    let heard = seek(quest).await;
    assert_eq!(culprit(&heard).turns[0].message.note, "Message 4");
    assert_eq!(fs::read_to_string(&base).unwrap(), "today\n");
}

#[tokio::test(flavor = "multi_thread")]
async fn the_person_is_told_which_base_the_check_will_meet() {
    let mut talk = Talk::new();
    talk.write(".gitignore", ".env\n");
    talk.write(
        ".env",
        "DATABASE_URL=postgres://app:x@localhost/harbor_dev\n",
    );
    talk.turns(3);
    let bases = talk.quest("true").survey().unwrap().bases;
    assert_eq!(bases.len(), 1);
    assert_eq!(bases[0].name, "harbor_dev");
}

#[tokio::test(flavor = "multi_thread")]
async fn containers_of_the_copy_have_a_name_of_their_own_and_go_with_it() {
    let mut talk = Talk::new();
    talk.write("compose.yaml", "services: {}\n");
    talk.turns(4);
    let programs = talk.home.path().join("bin");
    fs::create_dir(&programs).unwrap();
    let (told, seen) = (talk.home.path().join("told"), talk.home.path().join("seen"));
    let docker = format!("#!/bin/sh\necho \"$@\" >> '{}'\n", told.display());
    script(&programs.join("docker"), &docker);
    let shell = talk.home.path().join("shell");
    let body = format!(
        "#!/bin/sh\nshift 3\nPATH='{}':\"$PATH\" exec /bin/sh -c \"$1\"\n",
        programs.display()
    );
    script(&shell, &body);
    let run = format!(
        "echo \"$COMPOSE_PROJECT_NAME\" > '{}'; test ! -e total.txt",
        seen.display()
    );
    let mut quest = talk.quest(&run);
    quest.shell = shell.display().to_string();
    let heard = seek(quest).await;
    assert_eq!(culprit(&heard).turns[0].message.note, "Message 4");
    let name = fs::read_to_string(&seen).unwrap();
    let name = name.trim();
    assert!(name.starts_with("usta-apart-"), "{name}");
    let told = fs::read_to_string(&told).unwrap();
    let down = format!("compose -p {name} down --volumes");
    assert!(told.starts_with(&down), "{told}");
    assert!(talk.is_clear());
}

#[tokio::test(flavor = "multi_thread")]
async fn the_own_base_of_a_worktree_is_a_file_that_the_search_does_not_reach() {
    let mut talk = Talk::new();
    let copy = talk.folder.path().canonicalize().unwrap();
    let root = talk.home.path().canonicalize().unwrap().join("harbor");
    fs::create_dir(&root).unwrap();
    let common = root.join("dev.sqlite3");
    Store::open(&common).unwrap();
    fs::write(root.join(".env"), format!("BASE={}\n", common.display())).unwrap();
    talk.write(".gitignore", "*.sqlite3\n");
    let file = Base::File {
        path: "dev.sqlite3".to_owned(),
    };
    let work = Work {
        holder: "one",
        after: None,
        branch: None,
    };
    let given = Bases::of(&root, None, vec![file]).gives(&copy, work);
    assert_eq!(given.troubles, []);
    talk.turns(3);
    let (own, seen) = (copy.join("dev.sqlite3"), talk.home.path().join("seen"));
    let before = [fs::read(&own).unwrap(), fs::read(&common).unwrap()];
    let run = format!(
        "echo \"$BASE\" > '{}'; echo changed >> \"$BASE\"; test ! -e total.txt",
        seen.display()
    );
    let heard = seek(talk.quest(&run)).await;
    assert_eq!(culprit(&heard).turns[0].message.note, "Message 3");
    assert_eq!(
        [fs::read(&own).unwrap(), fs::read(&common).unwrap()],
        before
    );
    let seen = fs::read_to_string(&seen).unwrap();
    assert!(seen.ends_with("/dev.sqlite3\n"), "{seen}");
    let apart = talk.apart().canonicalize().unwrap();
    assert!(seen.starts_with(&apart.display().to_string()), "{seen}");

    let mut record = copy.as_os_str().to_owned();
    record.push(".base.json");
    fs::write(&record, "{ half").unwrap();
    let ran = talk.home.path().join("ran");
    let run = format!("touch '{}'; false", ran.display());
    let heard = seek(talk.quest(&run)).await;
    fs::remove_file(&record).unwrap();
    assert_eq!(heard.finding, Finding::BaseNotKnown);
    assert!(!ran.exists(), "nothing runs on a base nobody knows");
}
