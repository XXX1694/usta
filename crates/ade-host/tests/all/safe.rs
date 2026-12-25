use std::io::Read as _;
use std::os::unix::fs::{PermissionsExt, symlink};
use std::os::unix::net::UnixStream as Knock;
use std::path::Path;
use std::process::{Command, Stdio};
use std::time::Duration;

use ade_core::{TerminalId, WindowId};
use ade_host::wire::{Hello, PROTOCOL, Protocol, Refusal, Spawn, ToHost, ToWindow, Welcome};
use ade_host::{Frame, Place, Stopped, reach, stop};
use tokio::io::AsyncWriteExt as _;
use tokio::net::UnixStream;

use crate::ends::{lives, process_in};
use crate::window::{PATIENCE, Room, Window, program, shell};

const DOOR: &str = "USTA_TEST_KNOCKS_AT";
const VICTIM: &str = "USTA_TEST_TYPES_INTO";
const KNOCKS: &str = "safe::a_program_of_an_agent_does_not_speak_for_the_person";

async fn says(stream: &mut UnixStream, said: ToHost) {
    let frame = said.frame().unwrap().bytes().unwrap();
    let _ = stream.write_all(&frame).await;
}

async fn hears(stream: &mut UnixStream) -> Option<ToWindow> {
    let frame = tokio::time::timeout(PATIENCE, Frame::read(stream)).await;
    ToWindow::read(&frame.unwrap().ok()??).unwrap()
}

fn hello(major: u16) -> ToHost {
    ToHost::Hello(Hello {
        protocol: Protocol { major, ..PROTOCOL },
        build: "test".to_owned(),
        window: WindowId::new(),
    })
}

fn is_welcome(said: Option<ToWindow>) -> Option<Welcome> {
    match said {
        Some(ToWindow::Welcome(welcome)) => Some(welcome),
        _ => None,
    }
}

async fn knocks(door: &str, victim: TerminalId) {
    let mut stream = UnixStream::connect(door).await.unwrap();
    says(&mut stream, hello(PROTOCOL.major)).await;
    let first = hears(&mut stream).await;
    says(&mut stream, ToHost::Attach(victim)).await;
    says(&mut stream, ToHost::Input(victim, b"yes\r".to_vec())).await;
    match first {
        Some(ToWindow::Refused(Refusal { why, .. })) => println!("\nREFUSED {why}."),
        other => println!("\nLET IN {other:?}."),
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn a_program_of_an_agent_does_not_speak_for_the_person() {
    let told = |name: &str| std::env::var(name).ok();
    if let Some((door, victim)) = told(DOOR).zip(told(VICTIM)) {
        return knocks(&door, victim.parse().unwrap()).await;
    }
    let room = Room::new();
    let mut window = Window::opens(&room).await;
    let mut asks = window
        .runs("printf 'Allow rm? '; read x; echo \"ANSWER=$x\"")
        .await;
    window.until(&mut asks, "Allow rm?").await;
    let test = std::env::current_exe().unwrap();
    let knock = format!(
        "{DOOR}='{}' {VICTIM}='{}' '{}' --exact --nocapture {KNOCKS}",
        room.place.socket.display(),
        asks.shown.terminal,
        test.display()
    );
    for how in [
        format!("{knock}; sleep 60"),
        format!("(trap '' HUP; sleep 0.3; {knock}) & sleep 0.1; exec sleep 60"),
        format!(
            "/bin/sh -c '(sleep 0.3; eval \"$0\") &' \"{}\"; sleep 60",
            knock.replace('"', "\\\"")
        ),
    ] {
        let mut intruder = window.runs(&how).await;
        window
            .until(&mut intruder, "a program that an agent runs.")
            .await;
        assert!(!intruder.text().contains("LET IN"), "{}", intruder.text());
    }
    let mut stream = UnixStream::connect(&room.place.socket).await.unwrap();
    says(&mut stream, hello(PROTOCOL.major)).await;
    assert!(
        is_welcome(hears(&mut stream).await).is_some(),
        "the person may"
    );
    says(
        &mut stream,
        ToHost::Input(asks.shown.terminal, b"no\r".to_vec()),
    )
    .await;
    window.until(&mut asks, "ANSWER=").await;
    assert!(asks.text().contains("ANSWER=no"), "{}", asks.text());
}

#[tokio::test]
async fn nothing_is_done_before_hello_and_silence_is_let_go() {
    let room = Room::new();
    let mut window = Window::opens(&room).await;
    let spawn = Spawn::of(TerminalId::new(), None, &shell("echo NO HELLO"));
    let mut rude = UnixStream::connect(&room.place.socket).await.unwrap();
    says(&mut rude, ToHost::Spawn(spawn)).await;
    let refused = hears(&mut rude).await;
    assert!(matches!(refused, Some(ToWindow::Refused(_))), "{refused:?}");
    assert_eq!(hears(&mut rude).await, None, "and shown out");
    let promised = [0, 0, 255, 255, 5];
    let mut silent = UnixStream::connect(&room.place.socket).await.unwrap();
    silent.write_all(&promised).await.unwrap();
    let refused = hears(&mut silent).await;
    assert!(matches!(refused, Some(ToWindow::Refused(_))), "{refused:?}");
    assert_eq!(hears(&mut silent).await, None);
    assert!(Window::opens(&room).await.welcome.terminals.is_empty());
    window.runs("echo fine").await;
}

#[tokio::test]
async fn a_window_of_another_age_may_do_only_what_never_changes() {
    let room = Room::new();
    let mut window = Window::opens(&room).await;
    let mut screen = window.runs("read x; echo got $x").await;
    let terminal = screen.shown.terminal;
    let mut older = UnixStream::connect(&room.place.socket).await.unwrap();
    says(&mut older, hello(PROTOCOL.major + 1)).await;
    assert!(is_welcome(hears(&mut older).await).is_some());
    let spawn = Spawn::of(TerminalId::new(), None, &shell("echo no"));
    for said in [ToHost::Spawn(spawn), ToHost::Publish(1, b"{}".to_vec())] {
        says(&mut older, said).await;
        let Some(ToWindow::Refused(refusal)) = hears(&mut older).await else {
            panic!("it is not taken");
        };
        assert!(refusal.why.contains("another protocol"), "{}", refusal.why);
    }
    says(&mut older, ToHost::Input(terminal, b"old\r".to_vec())).await;
    window.until(&mut screen, "got old").await;
}

fn a_second_start(room: &Room) -> Option<u8> {
    let mut second = Command::new(program())
        .args(["run", "--data"])
        .arg(room.folder.path())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    let mut ready = [0];
    let read = second.stdout.take().unwrap().read_exact(&mut ready);
    second.wait().unwrap();
    read.ok().map(|()| ready[0])
}

#[tokio::test(flavor = "multi_thread")]
async fn a_host_whose_files_vanish_stays_the_only_one_and_is_found_again() {
    let room = Room::new();
    let mut window = Window::opens(&room).await;
    let process = process_in(&mut window, "sleep 600").await;
    let host = window.welcome.pid;
    let lock = room.place.folder.join("host.lock");
    let gone: [&[&Path]; 3] = [
        &[&lock],
        &[&room.place.socket],
        &[&lock, &room.place.socket],
    ];
    for files in gone {
        for file in files {
            std::fs::remove_file(file).unwrap();
        }
        let again = room.folder.path().to_owned();
        let place = Place::of(&again);
        let found = reach(&place, program()).await.unwrap();
        let found = Window::greets(found).await;
        assert_eq!(found.welcome.pid, host, "{files:?}");
        assert_eq!(found.welcome.terminals.len(), 1);
        assert_eq!(a_second_start(&room), Some(b'+'));
        let is_back = async {
            while !files.iter().all(|file| file.exists()) {
                tokio::time::sleep(Duration::from_millis(50)).await;
            }
        };
        tokio::time::timeout(PATIENCE, is_back).await.unwrap();
    }
    assert_eq!(stop(&room.place).await.unwrap(), Stopped::Agents(1));
    assert!(!lives(&process));
}

#[tokio::test]
async fn a_link_in_the_place_of_a_file_or_a_folder_is_not_followed() {
    let others = tempfile::tempdir().unwrap();
    let notes = others.path().join("notes.txt");
    std::fs::write(&notes, "dear diary").unwrap();
    std::fs::set_permissions(others.path(), PermissionsExt::from_mode(0o755)).unwrap();
    let mode = |path: &Path| path.metadata().unwrap().permissions().mode() & 0o777;

    for name in ["host.lock", "host.log"] {
        let room = Room::new();
        std::fs::create_dir(&room.place.folder).unwrap();
        symlink(&notes, room.place.folder.join(name)).unwrap();
        assert!(reach(&room.place, program()).await.is_err(), "{name}");
        assert_eq!(std::fs::read_to_string(&notes).unwrap(), "dear diary");
    }
    let room = Room::new();
    symlink(others.path(), &room.place.folder).unwrap();
    assert!(reach(&room.place, program()).await.is_err());
    assert_eq!(mode(others.path()), 0o755);
}

fn a_variable_of_this_window() -> String {
    const CHANGED_BY_A_SHELL: [&str; 6] = ["PWD", "OLDPWD", "SHLVL", "_", "COLUMNS", "LINES"];
    let handed_over = ["HOME", "LANG", "LOGNAME", "PATH", "SHELL", "TMPDIR", "USER"];
    let is_usable = |name: &str| {
        let is_plain = |it: char| it.is_ascii_uppercase() || it == '_';
        name.chars().all(is_plain)
            && !name.starts_with("LC_")
            && !name.starts_with("RUST_")
            && !CHANGED_BY_A_SHELL.contains(&name)
            && !handed_over.contains(&name)
    };
    let all = ade_terminal::environment().into_iter();
    let mut names = all.map(|(name, _)| name).filter(|name| is_usable(name));
    names.next().expect("a variable of its own")
}

#[tokio::test]
async fn a_program_gets_the_environment_of_its_window_and_nothing_older() {
    let room = Room::new();
    let mut window = Window::opens(&room).await;
    let own = a_variable_of_this_window();
    let counts = format!("echo \"own $(env | grep -c '^{own}='), given $AGENT_KEY.\"; read x");
    let mut screen = window.runs(&counts).await;
    window.until(&mut screen, "own 1, given .").await;
    let mut spawn = Spawn::of(TerminalId::new(), None, &shell(&counts));
    spawn.env = vec![("AGENT_KEY".to_owned(), "k".to_owned())];
    let terminal = spawn.terminal;
    window.says(ToHost::Spawn(spawn)).await;
    let mut screen = window.shown(terminal).await;
    window.until(&mut screen, "own 0, given k.").await;
}

#[tokio::test]
async fn the_host_notes_down_whom_it_turned_away() {
    let room = Room::new();
    let journal = room.folder.path().join("notes");
    let place = room.place.clone().noting_in(&journal);
    let window = Window::greets(reach(&place, program()).await.unwrap()).await;
    drop(Knock::connect(&place.socket).unwrap());
    let mut rude = UnixStream::connect(&place.socket).await.unwrap();
    says(&mut rude, ToHost::Publish(1, b"{".to_vec())).await;
    while hears(&mut rude).await.is_some() {}
    let mut unread = window;
    unread.says(ToHost::Publish(1, b"{".to_vec())).await;
    let written = async {
        loop {
            let told = std::fs::read_to_string(journal.join("usta.log")).unwrap_or_default();
            if told.contains("The host of Usta") && told.contains("cannot read") {
                return;
            }
            tokio::time::sleep(Duration::from_millis(50)).await;
        }
    };
    tokio::time::timeout(PATIENCE, written).await.unwrap();
}

#[tokio::test]
async fn stopping_ends_whole_sessions_also_what_does_not_hear_and_also_of_a_frozen_host() {
    for is_frozen in [false, true] {
        let room = Room::new();
        let mut window = Window::opens(&room).await;
        let stubborn = process_in(&mut window, "trap '' HUP TERM; while :; do sleep 1; done").await;
        let apart = "set -m; (trap '' HUP; exec sleep 611) & echo \"job $! .\"; exec sleep 612";
        let mut screen = window.runs(apart).await;
        window.until(&mut screen, " .").await;
        let text = screen.text();
        let job = text
            .split_whitespace()
            .skip_while(|word| *word != "job")
            .nth(1);
        let job = job.unwrap().to_owned();
        assert!(lives(&stubborn) && lives(&job));
        if is_frozen {
            let host = i32::try_from(window.welcome.pid).unwrap();
            unsafe { libc::kill(host, libc::SIGSTOP) };
        }
        let expected = match is_frozen {
            true => Stopped::ByForce,
            false => Stopped::Agents(2),
        };
        assert_eq!(stop(&room.place).await.unwrap(), expected);
        assert!(!lives(&stubborn), "frozen {is_frozen}");
        assert!(!lives(&job), "a job of its own group, frozen {is_frozen}");
    }
}

#[tokio::test]
async fn a_host_that_is_hung_up_ends_its_programs_too() {
    let room = Room::new();
    let mut window = Window::opens(&room).await;
    let stubborn = process_in(&mut window, "trap '' HUP TERM; while :; do sleep 1; done").await;
    let host = window.welcome.pid;
    unsafe { libc::kill(i32::try_from(host).unwrap(), libc::SIGHUP) };
    let ended = async {
        while lives(&stubborn) || lives(&host.to_string()) {
            tokio::time::sleep(Duration::from_millis(20)).await;
        }
    };
    tokio::time::timeout(PATIENCE, ended).await.unwrap();
}
