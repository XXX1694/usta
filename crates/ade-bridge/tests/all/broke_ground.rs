#![cfg(unix)]

use std::fs;

use ade_bridge::broke::Finding;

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
