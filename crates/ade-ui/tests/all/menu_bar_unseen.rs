use std::io::{BufRead as _, BufReader, Write as _};
use std::path::Path;
use std::process::{Child, ChildStdin, Command, ExitStatus, Stdio};
use std::sync::Arc;
use std::sync::mpsc::{Receiver, channel};
use std::thread;
use std::time::{Duration, Instant};

use ade_core::{
    AgentStatus, Asked, AskedKind, BusEvent, PermissionDecision, Prefs, Stage, TaskSession,
    TraceEvent, TraceKind, TracePayload, UserReply, wire,
};
use ade_host::lamp::{DATA, FLAG, UNSEEN};
use ade_host::wire::{ToHost, ToWindow};
use ade_host::{Frame, Roll, Waits};
use ade_ui::menu_bar::unseen::{BY_APPKIT, BY_ITSELF, DARK, END, PRESSES};
use ade_words::Tongue;

const PROGRAM: &str = env!("CARGO_BIN_EXE_ade-ui");
const PATIENCE: Duration = Duration::from_secs(60);
const HEAD: usize = 5;

struct Sign {
    child: Child,
    to: Option<ChildStdin>,
    lines: Receiver<String>,
    frames: Receiver<Frame>,
    home: tempfile::TempDir,
}

impl Drop for Sign {
    fn drop(&mut self) {
        self.child.kill().ok();
        self.child.wait().ok();
    }
}

fn frames_of(mut from: impl std::io::Read + Send + 'static) -> Receiver<Frame> {
    let (tell, frames) = channel();
    thread::spawn(move || {
        loop {
            let mut head = [0; HEAD];
            if from.read_exact(&mut head).is_err() {
                return;
            }
            let [a, b, c, d, kind] = head;
            let length = usize::try_from(u32::from_be_bytes([a, b, c, d])).unwrap();
            let mut body = vec![0; length];
            if from.read_exact(&mut body).is_err() || tell.send(Frame { kind, body }).is_err() {
                return;
            }
        }
    });
    frames
}

fn lines_of(from: impl std::io::Read + Send + 'static) -> Receiver<String> {
    let (tell, lines) = channel();
    thread::spawn(move || {
        for line in BufReader::new(from).lines().map_while(Result::ok) {
            if tell.send(line).is_err() {
                return;
            }
        }
    });
    lines
}

impl Sign {
    fn lit(presses: &str) -> Self {
        let home = tempfile::tempdir().unwrap();
        let english = Prefs {
            tongue: Some(Tongue::English),
            ..Prefs::default()
        };
        english.save(&home.path().join("settings.json")).unwrap();
        let mut child = Command::new(PROGRAM)
            .args([FLAG, UNSEEN, DATA])
            .arg(home.path().join("usta.db"))
            .env(PRESSES, presses)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        Self {
            to: child.stdin.take(),
            lines: lines_of(child.stderr.take().unwrap()),
            frames: frames_of(child.stdout.take().unwrap()),
            child,
            home,
        }
    }

    fn hears(&mut self, said: &ToWindow) {
        let frame = said.frame().unwrap().bytes().unwrap();
        let to = self.to.as_mut().unwrap();
        to.write_all(&frame).unwrap();
        to.flush().unwrap();
    }

    fn line(&self) -> String {
        self.lines
            .recv_timeout(PATIENCE)
            .expect("a line of the sign")
    }

    fn menu(&self) -> Vec<String> {
        let mut lines = Vec::new();
        loop {
            match self.line() {
                line if line == END => return lines,
                line => lines.push(line),
            }
        }
    }

    fn answer(&self) -> UserReply {
        let frame = self.frames.recv_timeout(PATIENCE).expect("an answer");
        let Some(ToHost::Publish(_, written)) = ToHost::read(&frame).unwrap() else {
            panic!("the sign says only answers");
        };
        let BusEvent::Reply(reply) = wire::read(&written).unwrap() else {
            panic!("an answer is a reply");
        };
        UserReply::clone(&reply)
    }

    fn goes_out(&mut self) -> ExitStatus {
        drop(self.to.take());
        let begun = Instant::now();
        loop {
            if let Some(ended) = self.child.try_wait().unwrap() {
                return ended;
            }
            assert!(begun.elapsed() < PATIENCE, "the sign outlives its host");
            thread::sleep(Duration::from_millis(20));
        }
    }

    fn left_in_its_folder(&self) -> Vec<String> {
        let left = std::fs::read_dir(self.home.path()).unwrap().flatten();
        let mut left: Vec<String> = left
            .map(|entry| entry.file_name().to_string_lossy().into_owned())
            .collect();
        left.sort();
        left
    }
}

fn somebody_asks() -> (Arc<TaskSession>, Roll) {
    let mut totals = TaskSession::new("Totals", "", Path::new("/work/shop"));
    totals.agent_status = AgentStatus::NeedsYou;
    let totals = Arc::new(totals);
    let mut asked = Asked::new(AskedKind::Command, "frobnicate --all");
    asked.wish = Some(Box::new(ade_core::wish::of(&asked.text)));
    let row = TraceEvent::new(
        totals.id,
        Stage::Direct,
        "claude",
        TraceKind::Permission,
        "",
    );
    let card = row.with_payload(TracePayload::Permission {
        request_id: "r1".to_owned(),
        tool: "Bash".to_owned(),
        detail: asked.text.clone(),
        asked: Some(asked),
        decision: None,
        settled: None,
    });
    let waits = Waits {
        session: Arc::clone(&totals),
        card: Some(Arc::new(card)),
    };
    let roll = Roll {
        works: 2,
        waits: vec![waits],
        more: 0,
    };
    (totals, roll)
}

const ASKED: [&str; 9] = [
    "1 | 2 agents work · 1 waits for you",
    "  2 agents work",
    "---",
    "> Totals: Wants to run a command",
    "     frobnicate --all",
    ">    Allow",
    ">    Deny",
    "---",
    "> Open Usta",
];

fn answered(totals: &TaskSession, decision: PermissionDecision) -> UserReply {
    UserReply::Permission {
        session_id: totals.id,
        request_id: "r1".to_owned(),
        decision,
        reason: None,
    }
}

#[test]
fn the_unseen_sign_tells_what_it_would_show_sends_the_press_and_goes_with_its_host() {
    let mut sign = Sign::lit("Allow");
    let (totals, roll) = somebody_asks();
    assert!([BY_APPKIT, BY_ITSELF].contains(&sign.line().as_str()));
    sign.hears(&ToWindow::Guests(1));
    sign.hears(&ToWindow::Roll(roll));
    assert_eq!(sign.menu(), ASKED);
    assert_eq!(
        sign.answer(),
        answered(&totals, PermissionDecision::AllowOnce)
    );
    sign.hears(&ToWindow::Roll(Roll::default()));
    assert_eq!(sign.menu(), [DARK]);
    assert!(sign.goes_out().success());
    assert_eq!(
        sign.left_in_its_folder(),
        ["settings.json"],
        "it starts no host"
    );
}

#[test]
fn on_a_mac_appkit_lays_out_the_menu_and_a_press_goes_through_its_target() {
    let mut sign = Sign::lit("Deny");
    let (totals, roll) = somebody_asks();
    assert_eq!(sign.line(), BY_APPKIT, "a menu of macOS needs a Mac");
    sign.hears(&ToWindow::Roll(roll));
    assert_eq!(sign.menu(), ASKED);
    assert_eq!(sign.answer(), answered(&totals, PermissionDecision::Deny));
    assert!(sign.goes_out().success());
}

#[test]
fn a_sign_without_a_host_goes_out_at_once_and_one_without_a_word_does_not_start() {
    let mut alone = Sign::lit("");
    assert!(alone.goes_out().success());
    let unnamed = Command::new(PROGRAM).arg(FLAG).output().unwrap();
    assert!(!unnamed.status.success());
    let told = String::from_utf8_lossy(&unnamed.stderr);
    assert!(told.contains("shown"), "{told}");
}
