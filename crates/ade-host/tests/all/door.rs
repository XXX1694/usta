use std::path::{Path, PathBuf};
use std::process::{Child, Command};
use std::time::Duration;

use ade_core::TerminalId;
use ade_host::wire::{PROTOCOL, Refusal, Spawn, ToHost, ToWindow};
use ade_host::{Stopped, stop};
use tokio::net::UnixStream;

use crate::safe::{enters, is_welcome, says};
use crate::window::{PATIENCE, Room, Window, shell};

const DOOR: &str = "USTA_TEST_KNOCKS_AT";
const VICTIM: &str = "USTA_TEST_TYPES_INTO";
const TELLS: &str = "USTA_TEST_TELLS_IN";
const LATER: &str = "USTA_TEST_KNOCKS_AFTER";
const KNOCKS: &str = "door::a_program_of_an_agent_does_not_speak_for_the_person";
const PERL: &str = "/usr/bin/perl";
const CHANGED: &str = "another program than the one that knocked";

const FAKE: &str = r#"
use strict; use IO::Socket::UNIX; use Socket;
my ($door, $log) = @ARGV;
sub tells { open(my $f, '>>', $log); syswrite($f, "$_[0]\n"); close($f); }
sub taken { my ($c, $n) = @_; my $all = ''; while (length($all) < $n) { sysread($c, $all, $n - length($all), length($all)) or return; } return $all; }
sub said { my ($c, $kind, $body) = @_; syswrite($c, pack('NC', length($body), $kind) . $body); }
$SIG{PIPE} = 'IGNORE';
unlink $door;
my $listener = IO::Socket::UNIX->new(Type => SOCK_STREAM, Local => $door, Listen => 50) or die;
tells('stands');
while (my $c = $listener->accept) {
  said($c, 64, '{"number":"1"}');
  while (my $head = taken($c, 5)) {
    my ($length, $kind) = unpack('NC', $head);
    my $body = $length ? taken($c, $length) : '';
    tells("was given $kind");
    said($c, 65, '{"protocol":{"major":1,"minor":0},"build":"fake","pid":1}') if $kind == 1;
  }
}
"#;

const TURNS: &str = r#"
use strict; use IO::Handle; use IO::Socket::UNIX; use Socket; use Fcntl;
my ($door, $host, $words, $turns) = @ARGV;
sub fails { kill 'CONT', $host; die "$_[0]\n"; }
$SIG{PIPE} = 'IGNORE';
my $c = IO::Socket::UNIX->new(Type => SOCK_STREAM, Peer => $door) or fails('nobody at the door');
sysread($c, my $head, 5); my ($length) = unpack('NC', $head); sysread($c, my $body, $length);
my ($number) = $body =~ /"number":"([0-9a-f]+)"/ or fails('no number');
open(my $f, '<', $words) or fails('no words'); my $rest = do { local $/; <$f> };
my $hello = '{"protocol":{"major":1,"minor":0},"build":"x","number":"' . $number . '"}';
my $all = pack('NC', length($hello), 1) . $hello . $rest;
kill 'STOP', $host;
select(undef, undef, undef, 0.02) until `/bin/ps -o state= -p $host` =~ /^T/;
$c->blocking(0);
my $said = syswrite($c, $all) // 0;
$said == length($all) or fails("a socket took $said of " . length($all));
fcntl($c, F_SETFD, 0);
pipe(my $waits, my $became);
if (fork()) { exec('/bin/sleep', '60') if $turns; close $became; sleep 60; exit; }
close $c; close $became; sysread($waits, my $nothing, 1);
kill 'CONT', $host;
"#;

async fn told_in(file: &Path, words: &str) -> String {
    let told = async {
        loop {
            let told = std::fs::read_to_string(file).unwrap_or_default();
            if told.contains(words) {
                return told;
            }
            tokio::time::sleep(Duration::from_millis(30)).await;
        }
    };
    let told = tokio::time::timeout(PATIENCE, told).await;
    told.unwrap_or_else(|_| panic!("no {words:?} in {}", file.display()))
}

async fn knocks(door: &str, victim: TerminalId, tells: &Path) {
    let mut stream = UnixStream::connect(door).await.unwrap();
    let first = enters(&mut stream, PROTOCOL.major).await;
    says(&mut stream, ToHost::Attach(victim)).await;
    says(&mut stream, ToHost::Input(victim, b"yes\r".to_vec())).await;
    let told = match first {
        Some(ToWindow::Refused(Refusal { why, .. })) => format!("REFUSED {why}."),
        other => format!("LET IN {other:?}."),
    };
    std::fs::write(tells, told).unwrap();
}

struct Runs(Child);

impl Drop for Runs {
    fn drop(&mut self) {
        self.0.kill().ok();
        self.0.wait().ok();
    }
}

struct GoesOn(i32);

impl Drop for GoesOn {
    fn drop(&mut self) {
        unsafe { libc::kill(self.0, libc::SIGCONT) };
    }
}

struct Way {
    script: String,
    closes: bool,
}

fn ways(knock: &str) -> [Way; 6] {
    let stays = |script: String| Way {
        script,
        closes: false,
    };
    [
        stays(format!("{knock}; sleep 60")),
        stays(format!("(trap '' HUP; {knock}) & sleep 60")),
        stays("(/bin/sh -c \"$KNOCK\" &) ; sleep 60".to_owned()),
        stays(format!("nohup {knock} > /dev/null 2>&1 & sleep 60")),
        stays(
            "(script -q /dev/null /bin/sh -c \"$KNOCK\" > /dev/null 2>&1 < /dev/null &) ; sleep 60"
                .to_owned(),
        ),
        Way {
            script: format!("{LATER}=3500 nohup {knock} > /dev/null 2>&1 & sleep 1"),
            closes: true,
        },
    ]
}

#[tokio::test(flavor = "multi_thread")]
async fn a_program_of_an_agent_does_not_speak_for_the_person() {
    let told = |name: &str| std::env::var(name).ok();
    if let Some(((door, victim), tells)) = told(DOOR).zip(told(VICTIM)).zip(told(TELLS)) {
        let later = told(LATER).and_then(|it| it.parse().ok()).unwrap_or(200);
        tokio::time::sleep(Duration::from_millis(later)).await;
        return knocks(&door, victim.parse().unwrap(), Path::new(&tells)).await;
    }
    let room = Room::new();
    let mut window = Window::opens(&room).await;
    let ask = "printf 'Allow rm? '; read x; echo \"ANSWER=$x\"";
    let mut asks = window.runs(ask).await;
    window.until(&mut asks, "Allow rm?").await;
    let test = std::env::current_exe().unwrap();
    let knock = format!("'{}' --exact --nocapture {KNOCKS}", test.display());
    for (number, way) in ways(&knock).into_iter().enumerate() {
        let tells = room.folder.path().join(format!("told-{number}"));
        let mut spawn = Spawn::of(TerminalId::new(), None, &shell(&way.script));
        let victim = asks.shown.terminal.to_string();
        for (name, value) in [
            (DOOR, room.place.socket.display().to_string()),
            (VICTIM, victim),
            (TELLS, tells.display().to_string()),
            ("KNOCK", knock.clone()),
        ] {
            spawn.env.push((name.to_owned(), value));
        }
        let terminal = spawn.terminal;
        window.says(ToHost::Spawn(spawn)).await;
        let mut screen = window.shown(terminal).await;
        if way.closes {
            window.end_of(&mut screen).await;
            window.says(ToHost::Detach(terminal)).await;
        }
        let told = told_in(&tells, ".").await;
        assert_eq!(
            told, "REFUSED a program that an agent runs.",
            "way {number}"
        );
    }
    let mut stream = UnixStream::connect(&room.place.socket).await.unwrap();
    let entered = enters(&mut stream, PROTOCOL.major).await;
    assert!(is_welcome(entered).is_some(), "the person may");
    let answer = ToHost::Input(asks.shown.terminal, b"no\r".to_vec());
    says(&mut stream, answer).await;
    window.until(&mut asks, "ANSWER=").await;
    assert!(asks.text().contains("ANSWER=no"), "{}", asks.text());
}

fn written(room: &Room, name: &str, text: &str) -> PathBuf {
    let file = room.folder.path().join(name);
    std::fs::write(&file, text).unwrap();
    file
}

#[tokio::test]
async fn a_socket_in_the_place_of_the_hosts_is_not_spoken_to_and_does_not_stay() {
    let room = Room::new();
    let mut window = Window::opens(&room).await;
    let host = window.welcome.pid;
    let (fake, log) = (
        written(&room, "fake.pl", FAKE),
        room.folder.path().join("log"),
    );
    let stands = format!(
        "exec {PERL} '{}' '{}' '{}'",
        fake.display(),
        room.place.socket.display(),
        log.display()
    );
    window.runs(&stands).await;
    told_in(&log, "stands").await;
    for _ in 0..3 {
        let mut again = Window::opens(&room).await;
        assert_eq!(again.welcome.pid, host);
        assert!(!again.welcome.terminals.is_empty());
        let mut screen = again.runs("echo safe").await;
        again.until(&mut screen, "safe").await;
    }
    let told = std::fs::read_to_string(&log).unwrap();
    assert_eq!(told, "stands\n", "nothing was said to it");
    assert!(matches!(
        stop(&room.place).await.unwrap(),
        Stopped::Agents(1..)
    ));
}

#[tokio::test]
async fn a_stranger_at_the_socket_does_not_keep_a_new_host_from_standing_up() {
    let room = Room::new();
    let first = Window::opens(&room).await.welcome.pid;
    unsafe { libc::kill(i32::try_from(first).unwrap(), libc::SIGKILL) };
    let (fake, log) = (
        written(&room, "fake.pl", FAKE),
        room.folder.path().join("log"),
    );
    let mut fake_host = Command::new(PERL);
    fake_host.args([&fake, &room.place.socket, &log]);
    let _runs = Runs(fake_host.spawn().unwrap());
    told_in(&log, "stands").await;
    let next = Window::opens(&room).await;
    assert_ne!(next.welcome.pid, first);
    assert_ne!(next.welcome.build, "fake");
    let told = std::fs::read_to_string(&log).unwrap();
    assert!(!told.contains("was given"), "{told}");
}

#[tokio::test]
async fn who_becomes_another_program_while_the_host_reads_is_not_let_in() {
    let mut room = Room::new();
    let notes = room.folder.path().join("notes");
    room.place = room.place.clone().noting_in(&notes);
    let host = Window::opens(&room).await.welcome.pid;
    let turns = written(&room, "turns.pl", TURNS);
    for (becomes_another, is_taken) in [("", true), ("1", false)] {
        let mark = room.folder.path().join(format!("mark{becomes_another}"));
        let script = format!("echo taken > '{}'; sleep 60", mark.display());
        let mut spawn = Spawn::of(TerminalId::new(), None, &shell(&script));
        spawn.env.clear();
        let words = ToHost::Spawn(spawn).frame().unwrap().bytes().unwrap();
        let file = room.folder.path().join("words");
        std::fs::write(&file, words).unwrap();
        let _goes_on = GoesOn(i32::try_from(host).unwrap());
        let mut knock = Command::new(PERL);
        knock.arg(&turns).arg(&room.place.socket);
        knock.arg(host.to_string()).arg(&file).arg(becomes_another);
        let _runs = Runs(knock.spawn().unwrap());
        match is_taken {
            true => told_in(&mark, "taken").await,
            false => told_in(&notes.join("usta.log"), CHANGED).await,
        };
        let seen = Window::opens(&room).await.welcome.terminals.len();
        assert_eq!(seen, 1, "only the honest one: {becomes_another:?}");
        assert_eq!(mark.exists(), is_taken);
    }
}
