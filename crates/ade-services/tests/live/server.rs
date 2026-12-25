use std::fs;
use std::path::Path;
use std::process::{Child, Command, Stdio};
use std::time::Duration;

use ade_core::given;
use ade_core::veil::Values;
use ade_services::{Log, Pipe, Servers};
use tempfile::TempDir;

use crate::{asks, until};

const IMAGE: &str = "usta-test-ssh";
const NAME: &str = "usta-shop";
const FOLLOWED: Duration = Duration::from_secs(90);
const BEAT: Duration = Duration::from_millis(100);
const SHELL: &str = "/bin/sh";

struct Server;

impl Server {
    fn begun(key: &Path) -> Self {
        let from = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/live/server");
        asks(
            "docker",
            &["build", "-q", "-t", IMAGE, &from.to_string_lossy()],
        );
        let key = format!("{}:/key.pub:ro", key.display());
        let words = [
            "run",
            "-d",
            "--rm",
            "--label",
            "usta-test=1",
            "--name",
            IMAGE,
            "-p",
            "127.0.0.1:48022:22",
            "-v",
            &key,
            IMAGE,
        ];
        asks("docker", &words);
        Self
    }

    fn ends() {
        let _ = Command::new("docker").args(["rm", "-f", IMAGE]).output();
    }
}

impl Drop for Server {
    fn drop(&mut self) {
        Self::ends();
    }
}

fn begins(line: &str) -> Child {
    let mut shell = Command::new(SHELL);
    let shell = shell.args(["-c", line]).stdin(Stdio::null());
    shell.stdout(Stdio::null()).spawn().unwrap()
}

#[test]
#[ignore = "it needs a Docker of its own: push a branch live/<name>"]
fn the_log_of_a_real_server_is_followed_and_its_errors_are_counted() {
    let room = TempDir::new().unwrap();
    let key = room.path().join("key");
    let place = key.to_string_lossy();
    asks(
        "ssh-keygen",
        &["-q", "-t", "ed25519", "-N", "", "-f", &place],
    );
    let _server = Server::begun(&room.path().join("key.pub"));
    let config = room.path().join("config");
    let known = room.path().join("known_hosts");
    let told = format!(
        "Host {NAME}\n  HostName 127.0.0.1\n  Port 48022\n  User deploy\n  IdentityFile {place}\n  \
         IdentitiesOnly yes\n  UserKnownHostsFile {}\n  StrictHostKeyChecking accept-new\n",
        known.display()
    );
    fs::write(&config, told).unwrap();
    let servers = Servers::written_in(&config, room.path(), |_| None);
    assert_eq!(servers.servers[0].name, NAME);
    assert_eq!(servers.servers[0].place(), "deploy@127.0.0.1:48022");
    assert!(!known.exists(), "the list starts no ssh");

    let on_it = format!("ssh -F '{}' {NAME}", config.display());
    until("the server to let in", || {
        let mut shell = Command::new(SHELL);
        let shell = shell.args(["-c", &format!("{on_it} true")]);
        shell.output().unwrap().status.success()
    });
    let pipe = Pipe::made_in(&room.path().join("pipes")).unwrap();
    let line = pipe.line(
        SHELL,
        &format!("{on_it} tail -n +1 -F /var/log/shop/app.log"),
    );
    let log = Log::of_a_terminal(pipe, BEAT, || {}).unwrap();
    let mut terminal = begins(&line);
    std::thread::sleep(FOLLOWED);
    let page = log.page();
    for group in &page.groups {
        println!("x{} {}", group.count, group.title);
    }
    let count = |sign: &str| {
        let lines = page.lines.iter().filter(|line| line.text.contains(sign));
        u64::try_from(lines.count()).unwrap()
    };
    let of = |sign: &str| {
        let mut groups = page.groups.iter();
        groups.find(|group| group.title.contains(sign)).unwrap()
    };
    assert_eq!(page.groups.len(), 2);
    assert_eq!(of("payment").count, count("ERROR payment"));
    assert_eq!(of("ValueError").count, count("ValueError:"));
    assert!(of("payment").count > 10);
    assert_eq!(of("ValueError").example.len(), 3);
    assert!(!of("payment").title.contains("USTALEAK"));
    let example = of("payment").example.join("\n");
    let given = given::log(&example, &Values::default());
    assert!(!given.text.contains("USTALEAK"), "{}", given.text);

    let touched = "docker exec usta-test-ssh ls /var/log/shop";
    assert_eq!(
        asks(SHELL, &["-c", touched]),
        "app.log",
        "nothing was touched"
    );
    Server::ends();
    until("the end of the connection", || log.page().is_over);
    assert!(terminal.wait().is_ok());
}
