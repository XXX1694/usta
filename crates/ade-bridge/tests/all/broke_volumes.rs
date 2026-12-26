#![cfg(unix)]

use std::fs;
use std::path::{Path, PathBuf};

use ade_core::Program;
use ade_services::Docker;

use crate::broke::{Talk, culprit, seek};
use crate::script::script;

const COMPOSE: &str = "services: {}\nvolumes:\n  pgdata:\n    name: harbor_pgdata\n  cache: {}\n";
const ANSWERS: &str = "case \"$1 $2\" in\n\
    'ps --all') printf 'c1\\nc2\\n' ;;\n\
    'volume ls') echo \"${5##*=}_cache\" ;;\n\
    esac";
const CONFIG: &str = r#"{"name":"usta-apart","services":{},"volumes":{
"pgdata":{"name":"harbor_pgdata"},"ledger":{"name":"ledger","external":true},
"cache":{"name":"usta-apart_cache"}}}"#;
const REMOVES: [&str; 6] = [
    "--volumes",
    "docker rm",
    "down -v",
    "system prune",
    "volume prune",
    "volume rm",
];
const READ_COMMANDS: [&str; 2] = ["ade-core/src/guard/", "ade-core/src/wish/"];

struct Stand {
    docker: PathBuf,
    told: PathBuf,
    shell: PathBuf,
}

impl Stand {
    fn answers(talk: &Talk, does: &str) -> Self {
        let home = talk.home.path();
        let programs = home.join("bin");
        let stand = Self {
            docker: programs.join("docker"),
            told: home.join("told"),
            shell: home.join("shell"),
        };
        let docker = format!("echo \"$*\" >> '{}'\n{does}", stand.told.display());
        script(&stand.docker, &docker);
        let shell = format!(
            "export PATH='{}':\"$PATH\" VOLUME=harbor_pgdata\nshift 3\nexec /bin/sh -c \"$1\"",
            programs.display()
        );
        script(&stand.shell, &shell);
        stand
    }

    fn told(&self) -> String {
        fs::read_to_string(&self.told).unwrap_or_default()
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn containers_of_the_copy_have_a_name_of_their_own_and_go_with_it() {
    let mut talk = Talk::new();
    talk.write("compose.yaml", COMPOSE);
    talk.turns(4);
    let stand = Stand::answers(&talk, ANSWERS);
    let seen = talk.home.path().join("seen");
    let run = format!(
        "echo \"$COMPOSE_PROJECT_NAME\" > '{}'; test ! -e total.txt",
        seen.display()
    );
    let mut quest = talk.quest(&run);
    quest.shell = stand.shell.display().to_string();
    let heard = seek(quest).await;
    assert_eq!(culprit(&heard).turns[0].message.note, "Message 4");
    let name = fs::read_to_string(&seen).unwrap();
    let name = name.trim();
    assert!(name.starts_with("usta-apart-"), "{name}");
    let own = format!("--quiet --filter label=com.docker.compose.project={name}");
    let wanted = [
        format!("ps --all {own}"),
        "stop -t 5 c1 c2".to_owned(),
        "rm --force --volumes c1 c2".to_owned(),
        format!("compose -p {name} down --remove-orphans --rmi local --timeout 5"),
        format!("volume ls {own}"),
        format!("volume rm {name}_cache"),
    ];
    let told = stand.told();
    assert_eq!(told.lines().collect::<Vec<_>>(), wanted);
    assert!(talk.is_clear());
}

#[tokio::test(flavor = "multi_thread")]
async fn a_copy_that_left_nothing_in_docker_has_nothing_removed_by_name() {
    let mut talk = Talk::new();
    talk.write("compose.yaml", COMPOSE);
    talk.turns(2);
    let stand = Stand::answers(&talk, "");
    let mut quest = talk.quest("test ! -e total.txt");
    quest.shell = stand.shell.display().to_string();
    seek(quest).await;
    let told = stand.told();
    let verbs = told.lines().map(|line| line.split(" --").next().unwrap());
    let verbs: Vec<&str> = verbs.collect();
    assert_eq!(verbs.len(), 3, "{told}");
    assert_eq!((verbs[0], verbs[2]), ("ps", "volume ls"));
    assert!(verbs[1].ends_with(" down"), "{told}");
    assert!(!told.contains("harbor_pgdata"), "{told}");
}

#[tokio::test(flavor = "multi_thread")]
async fn a_copy_is_cleared_also_when_only_the_project_has_a_compose_file_now() {
    let mut talk = Talk::new();
    talk.turns(3);
    talk.write("compose.yaml", COMPOSE);
    let stand = Stand::answers(&talk, ANSWERS);
    let mut quest = talk.quest("test ! -e total.txt");
    quest.shell = stand.shell.display().to_string();
    seek(quest).await;
    assert!(stand.told().contains("_cache\n"), "{}", stand.told());
}

#[tokio::test(flavor = "multi_thread")]
async fn the_person_is_told_which_volumes_the_copy_would_share_with_the_project() {
    let mut talk = Talk::new();
    talk.write(".gitignore", ".env\n");
    talk.write(".env", "DATABASE_URL=postgres://app:x@localhost/dev\n");
    talk.write("compose.yaml", COMPOSE);
    talk.turns(3);
    let names = |docker: &str| {
        let stand = Stand::answers(&talk, docker);
        let mut quest = talk.quest("true");
        quest.shell = stand.shell.display().to_string();
        let quest = quest.beside(Some(Docker::at(Program::at(&stand.docker))));
        let bases = quest.survey().unwrap().bases;
        assert!(bases.iter().all(|met| met.is_here));
        bases
            .into_iter()
            .map(|met| met.name)
            .collect::<Vec<String>>()
    };
    let tells = format!("cat <<'END'\n{CONFIG}\nEND");
    assert_eq!(names(&tells), ["dev", "harbor_pgdata", "ledger"]);
    let of_the_terminal = "[ -n \"$VOLUME\" ] || { echo 'set VOLUME' >&2; exit 1; }\n\
                           echo '{\"volumes\":{\"pgdata\":{\"name\":\"'$VOLUME'\"}}}'";
    assert_eq!(names(of_the_terminal), ["dev", "harbor_pgdata"]);
    assert_eq!(names("exit 1"), ["dev"]);
}

fn removers(folder: &Path, found: &mut Vec<PathBuf>) {
    for entry in fs::read_dir(folder).into_iter().flatten() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            removers(&path, found);
        } else if fs::read_to_string(&path)
            .is_ok_and(|text| REMOVES.iter().any(|word| text.contains(word)))
        {
            found.push(path);
        }
    }
}

#[test]
fn nothing_else_in_usta_removes_containers_and_volumes() {
    let crates = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
    let mut found = Vec::new();
    for one in fs::read_dir(crates).unwrap() {
        removers(&one.unwrap().path().join("src"), &mut found);
    }
    let names = found.iter().map(|path| path.strip_prefix(crates).unwrap());
    let names = names.map(|name| name.display().to_string());
    let names = names.filter(|name| !READ_COMMANDS.iter().any(|own| name.starts_with(own)));
    let names: Vec<String> = names.collect();
    assert_eq!(names, ["ade-bridge/src/broke/ground/clears.sh"]);
}
