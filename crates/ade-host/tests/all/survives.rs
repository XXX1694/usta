use std::os::unix::fs::{FileTypeExt as _, PermissionsExt as _};
use std::time::Duration;

use ade_host::wire::{Size, ToHost};
use ade_host::{Place, claim, holder, reach};

use crate::window::{PATIENCE, Room, Window, program};

const COUNTS: &str =
    "i=0; while [ $i -lt 200 ]; do i=$((i+1)); echo \"line $i\"; sleep 0.01; done; read x";

#[tokio::test]
async fn a_program_goes_on_while_no_window_looks_and_nothing_of_it_is_lost() {
    let room = Room::new();
    let mut window = Window::opens(&room).await;
    let mut screen = window.runs(COUNTS).await;
    window.until(&mut screen, "line 5\n").await;
    let (terminal, host) = (screen.shown.terminal, window.welcome.pid);
    drop(window);
    tokio::time::sleep(Duration::from_millis(500)).await;

    let mut again = Window::opens(&room).await;
    assert_eq!(again.welcome.pid, host, "the same host");
    let known = &again.welcome.terminals;
    assert_eq!((known.len(), known[0].terminal), (1, terminal));
    assert_eq!(known[0].ended, None);
    let mut screen = again.attaches(terminal).await;
    again.until(&mut screen, "line 200").await;
    let mut lines = screen.history();
    lines.retain(|line| line.starts_with("line"));
    let expected: Vec<String> = (1..=200).map(|number| format!("line {number}")).collect();
    assert_eq!(lines, expected);

    again.says(ToHost::Input(terminal, b"\r".to_vec())).await;
    assert_eq!(again.end_of(&mut screen).await.code, Some(0));
    again.says(ToHost::Detach(terminal)).await;
    let is_gone = async {
        while !Window::opens(&room).await.welcome.terminals.is_empty() {
            tokio::time::sleep(Duration::from_millis(20)).await;
        }
    };
    let seen_to_its_end = tokio::time::timeout(PATIENCE, is_gone).await;
    assert!(seen_to_its_end.is_ok(), "it is not kept any longer");
}

#[tokio::test]
async fn two_windows_see_the_same_and_either_may_type() {
    let room = Room::new();
    let (mut one, mut two) = (Window::opens(&room).await, Window::opens(&room).await);
    let mut first = one
        .runs("while read word; do echo \"heard $word\"; done")
        .await;
    let terminal = first.shown.terminal;
    let mut second = two.attaches(terminal).await;
    two.says(ToHost::Input(terminal, b"apple\r".to_vec())).await;
    one.until(&mut first, "heard apple").await;
    one.says(ToHost::Input(terminal, b"pear\r".to_vec())).await;
    two.until(&mut second, "heard pear").await;
    let size = Size {
        columns: 33,
        rows: 7,
        cell_width: 8,
        cell_height: 16,
    };
    one.says(ToHost::Resize(terminal, size)).await;
    while second.shown.size != size {
        second.learns(two.hears().await);
    }
    assert!(
        second.text().contains("heard pear"),
        "shown anew in its size"
    );
}

#[tokio::test]
async fn the_size_reaches_the_program_and_questions_are_answered_once() {
    let room = Room::new();
    let mut window = Window::opens(&room).await;
    let asks = "stty raw -echo; printf '\\033[6n'; head -c 6 | od -c | head -1; stty size";
    let mut screen = window.runs(asks).await;
    window.until(&mut screen, "10 60").await;
    assert!(
        screen.text().contains("033   [   1   ;   1   R"),
        "{}",
        screen.text()
    );
}

#[tokio::test]
async fn a_window_that_does_not_read_costs_little_and_is_shown_the_end() {
    let room = Room::new();
    let mut window = Window::opens(&room).await;
    let floods =
        "yes 'a line of forty letters, over and over' | head -c 2500000; echo; echo the end";
    let mut screen = window.runs(floods).await;
    let mut other = Window::opens(&room).await;
    let mut seen = other.attaches(screen.shown.terminal).await;
    other.until(&mut seen, "the end").await;
    tokio::time::sleep(Duration::from_millis(200)).await;
    let weighs = std::process::Command::new("/bin/ps")
        .args(["-o", "rss=", "-p", &window.welcome.pid.to_string()])
        .output()
        .unwrap();
    let weighs = String::from_utf8(weighs.stdout).unwrap();
    let kilobytes: u64 = weighs.trim().parse().unwrap();
    assert!(kilobytes < 200 * 1024, "{kilobytes} KB");
    window.until(&mut screen, "the end").await;
    assert!(
        screen.snapshots > 1,
        "it was shown anew instead of everything"
    );
}

#[tokio::test]
async fn the_door_is_closed_to_others_and_only_one_host_stands_behind_it() {
    let room = Room::new();
    let (one, two, three) = tokio::join!(
        reach(&room.place, program()),
        reach(&room.place, program()),
        reach(&room.place, program())
    );
    let mut hosts = Vec::new();
    for stream in [one, two, three] {
        hosts.push(Window::greets(stream.unwrap()).await.welcome.pid);
    }
    hosts.dedup();
    assert_eq!(hosts.len(), 1);
    assert_eq!(holder(&room.place).unwrap(), Some(hosts[0]));
    let mode = |path: &std::path::Path| {
        let known = std::fs::metadata(path).unwrap();
        known.permissions().mode() & 0o777
    };
    assert_eq!(
        (mode(&room.place.folder), mode(&room.place.socket)),
        (0o700, 0o600)
    );
    let known = std::fs::metadata(&room.place.socket).unwrap();
    assert!(known.file_type().is_socket());
}

#[tokio::test(flavor = "multi_thread")]
async fn a_host_that_only_begins_or_already_ends_is_waited_for() {
    let room = Room::new();
    std::fs::create_dir_all(&room.place.folder).unwrap();
    let another = claim(&room.place).unwrap().unwrap();
    let place = room.place.clone();
    let reaches = tokio::spawn(async move { reach(&place, program()).await });
    tokio::time::sleep(Duration::from_secs(6)).await;
    assert!(!reaches.is_finished(), "nobody stands behind the door yet");
    drop(another);
    Window::greets(reaches.await.unwrap().unwrap()).await;
}

#[tokio::test]
async fn a_folder_with_a_long_name_has_a_host_too() {
    let folder = tempfile::tempdir().unwrap();
    let far = folder.path().join("a".repeat(120));
    std::fs::create_dir(&far).unwrap();
    let place = Place::of(&far);
    let mut window = Window::greets(reach(&place, program()).await.unwrap()).await;
    let mut screen = window.runs("echo far away").await;
    window.until(&mut screen, "far away").await;
    ade_host::stop(&place).await.unwrap();
}

#[tokio::test]
async fn what_a_host_runs_knows_who_holds_it() {
    let room = Room::new();
    let mut window = Window::opens(&room).await;
    let mut screen = window.runs("echo \"held by $USTA_HELD_BY.\"; read x").await;
    let holder = format!("held by {}.", window.welcome.pid);
    window.until(&mut screen, &holder).await;
}
