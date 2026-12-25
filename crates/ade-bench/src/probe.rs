use std::fs;
use std::io::Write as _;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, Instant};

use ade_bridge::{Bridge, SESSION_VARIABLE};
use ade_core::{BusRecv, EventBus, Project, SessionId, TaskSession};
use ade_project::{Approvals, Check, Gates};
use anyhow::{Context as _, Result, ensure};
use serde_json::{Value, json};
use tokio::io::{AsyncReadExt as _, AsyncWriteExt as _};
use tokio::net::TcpStream;

use crate::files::{git, yard};

const CALLS: usize = 60;
const SAMPLES: u32 = 10;
const FILES: usize = 400;
const REST: Duration = Duration::from_secs(15);
const SLOWEST: Duration = Duration::from_secs(60);

struct Yard {
    root: PathBuf,
    home: PathBuf,
}

impl Yard {
    fn new(name: &str) -> Result<Self> {
        let root = yard()?.join(format!("{name}-{}", std::process::id()));
        let home = root.join("home");
        fs::create_dir_all(&home)?;
        Ok(Self { root, home })
    }

    fn repository(&self, name: &str) -> Result<PathBuf> {
        let repo = self.root.join(name);
        for number in 0..FILES {
            let folder = repo.join(format!("part-{}", number % 20));
            fs::create_dir_all(&folder)?;
            fs::write(folder.join(format!("{number}.txt")), "line\n".repeat(80))?;
        }
        git(&repo, &["init", "--quiet"])?;
        git(&repo, &["add", "--all"])?;
        git(&repo, &["commit", "--quiet", "--message=start"])?;
        Ok(repo)
    }
}

impl Drop for Yard {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.root);
    }
}

fn runtime() -> Result<tokio::runtime::Runtime> {
    let runtime = tokio::runtime::Builder::new_multi_thread()
        .worker_threads(4)
        .enable_all()
        .build()?;
    Ok(runtime)
}

fn seat(bus: &EventBus, home: &Path, repo: &Path) -> Result<TaskSession> {
    let project = Project::new("probe", repo);
    let gates = Gates::of([Check::new("quick", "true")]);
    Approvals::at(home).approve(project.id, &gates)?;
    let session = TaskSession::new("Probe", "", repo).with_project(project.id);
    bus.publish_project(project);
    bus.publish_session(session.clone());
    Ok(session)
}

fn event(name: &str, extra: Value) -> String {
    let mut body = json!({
        "hook_event_name": name,
        "session_id": "6020c294-1a2b-4c3d-8e9f-001122334455",
        "cwd": "/work", "permission_mode": "auto",
    });
    if let (Some(body), Value::Object(extra)) = (body.as_object_mut(), extra) {
        body.extend(extra);
    }
    body.to_string()
}

fn command_call(id: u64) -> Value {
    json!({
        "tool_name": "Bash", "tool_use_id": format!("toolu_{id}"),
        "tool_input": { "command": format!("cargo test part_{id}") },
    })
}

pub fn hooks(guard: &str) -> Result<()> {
    let yard = Yard::new("hooks")?;
    let repo = yard.repository("repo")?;
    let runtime = runtime()?;
    let bus = EventBus::new(4096);
    let bridge = runtime.block_on(Bridge::start_with(&yard.home, bus.clone(), "/bin/sh"))?;
    let session = seat(&bus, &yard.home, &repo)?.id.to_string();
    let result = json!({ "tool_response": { "stdout": "ok", "stderr": "" } });
    let mut after = command_call(1);
    if let (Some(after), Value::Object(result)) = (after.as_object_mut(), result) {
        after.extend(result);
    }
    let prompt = json!({ "prompt": "Add coupons to the cart" });
    let calls = [
        ("an event nobody waits for", "notify", "PostToolUse", after),
        (
            "before a command or an edit",
            guard,
            "PreToolUse",
            command_call(2),
        ),
        (
            "before a message, files kept",
            guard,
            "UserPromptSubmit",
            prompt,
        ),
        (
            "at the start of a session",
            guard,
            "SessionStart",
            json!({ "source": "resume" }),
        ),
        (
            "at the start of a subagent",
            guard,
            "SubagentStart",
            json!({ "agent_id": "a1" }),
        ),
    ];
    println!("| Hook | Median, ms | 95 of 100, ms | Slowest, ms |\n|-|-|-|-|");
    for (what, mode, name, extra) in calls {
        let line = bridge.forwarder().command(mode, name);
        let body = event(name, extra);
        let mut took = Vec::with_capacity(CALLS);
        for _ in 0..CALLS {
            let began = Instant::now();
            let mut child = Command::new("/bin/sh")
                .args(["-c", &line])
                .env(SESSION_VARIABLE, &session)
                .stdin(Stdio::piped())
                .stdout(Stdio::null())
                .spawn()?;
            let mut stdin = child.stdin.take().context("no stdin")?;
            stdin.write_all(body.as_bytes())?;
            drop(stdin);
            child.wait()?;
            took.push(began.elapsed());
        }
        took.sort_unstable();
        let at = |share: usize| took[(CALLS * share / 100).min(CALLS - 1)].as_secs_f64() * 1e3;
        println!(
            "| {what} | {:.0} | {:.0} | {:.0} |",
            at(50),
            at(95),
            at(100)
        );
    }
    Ok(())
}

async fn post(port: u16, token: &str, session: SessionId, path: &str, body: &str) -> Result<u16> {
    let mut stream = TcpStream::connect(("127.0.0.1", port)).await?;
    let request = format!(
        "POST {path} HTTP/1.1\r\nHost: 127.0.0.1\r\nConnection: close\r\nAuthorization: Bearer \
         {token}\r\nX-Usta-Session: {session}\r\nContent-Type: application/json\r\n\
         Content-Length: {}\r\n\r\n{body}",
        body.len()
    );
    stream.write_all(request.as_bytes()).await?;
    let mut answer = Vec::new();
    stream.read_to_end(&mut answer).await?;
    let head = String::from_utf8_lossy(&answer);
    let status = head.split_whitespace().nth(1).context("no answer")?;
    Ok(status.parse()?)
}

struct Agent {
    port: u16,
    token: String,
    session: SessionId,
    repo: PathBuf,
    sent: Arc<AtomicU64>,
}

impl Agent {
    async fn send(&self, route: &str, name: &str, extra: Value) -> Result<()> {
        let path = format!("/{route}/{name}");
        let body = event(name, extra);
        let sent = post(self.port, &self.token, self.session, &path, &body);
        let status = tokio::time::timeout(SLOWEST, sent)
            .await
            .with_context(|| format!("{path} was not answered in a minute"))??;
        ensure!(status < 300, "{path} answered {status}");
        self.sent.fetch_add(1, Ordering::Relaxed);
        Ok(())
    }

    async fn turn(&self, number: u64) -> Result<()> {
        let prompt = json!({ "prompt": format!("Task {number}: {}", "word ".repeat(40)) });
        self.send("ask", "UserPromptSubmit", prompt.clone()).await?;
        self.send("notify", "UserPromptSubmit", prompt).await?;
        let helper = format!("a{number:016}");
        let by = json!({ "agent_id": helper, "agent_type": "implementer" });
        self.send("ask", "SubagentStart", by.clone()).await?;
        self.send("notify", "SubagentStart", by.clone()).await?;
        for step in 0..12 {
            let id = number * 100 + step;
            let mut call = command_call(id);
            self.send("ask", "PreToolUse", call.clone()).await?;
            self.send("notify", "PreToolUse", call.clone()).await?;
            call["tool_response"] = json!({ "stdout": "line\n".repeat(200), "stderr": "" });
            call["error"] = json!("Exit code 1\nno rule");
            let ending = if step % 5 == 4 {
                "PostToolUseFailure"
            } else {
                "PostToolUse"
            };
            self.send("notify", ending, call).await?;
            let path = self
                .repo
                .join(format!("part-{}/new-{}.txt", step, number % 50));
            fs::write(&path, format!("{number}\n"))?;
            let edit = json!({
                "tool_name": "Edit", "tool_use_id": format!("edit_{id}"),
                "tool_input": { "file_path": path, "old_string": "a", "new_string": number },
                "tool_response": { "filePath": path, "structuredPatch": [] },
                "agent_id": helper, "agent_type": "implementer",
            });
            self.send("notify", "PostToolUse", edit).await?;
            let piece = json!({
                "turn_id": number.to_string(), "message_id": id.to_string(), "index": 0,
                "final": true, "delta": "Some words about the work. ".repeat(20),
            });
            self.send("notify", "MessageDisplay", piece).await?;
        }
        self.send("notify", "SubagentStop", by).await?;
        let stop = json!({ "stop_hook_active": false, "last_assistant_message": "Done." });
        self.send("ask", "Stop", stop).await
    }
}

struct Weight {
    megabytes: f64,
    files: usize,
    threads: usize,
}

fn weight() -> Result<Weight> {
    let id = std::process::id().to_string();
    let said = |arguments: &[&str]| -> Result<String> {
        let output = Command::new("/bin/ps").args(arguments).output()?;
        Ok(String::from_utf8_lossy(&output.stdout).into_owned())
    };
    let kilobytes: f64 = said(&["-o", "rss=", "-p", &id])?.trim().parse()?;
    Ok(Weight {
        megabytes: kilobytes / 1024.0,
        files: fs::read_dir("/dev/fd")?.count(),
        threads: said(&["-M", "-p", &id])?.lines().count().saturating_sub(1),
    })
}

pub fn soak(seconds: u64, agents: usize) -> Result<()> {
    let yard = Yard::new("soak")?;
    let runtime = runtime()?;
    let bus = EventBus::new(4096);
    let bridge = runtime.block_on(Bridge::start_with(&yard.home, bus.clone(), "/bin/sh"))?;
    let sent = Arc::new(AtomicU64::new(0));
    let mut heard = bus.subscribe();
    runtime.spawn(async move { while !matches!(heard.recv().await, BusRecv::Closed) {} });
    let ends = Instant::now() + Duration::from_secs(seconds);
    let mut working = Vec::new();
    for number in 0..agents {
        let repo = yard.repository(&format!("repo-{number}"))?;
        let agent = Agent {
            port: bridge.port().context("the bridge has no port")?,
            token: bridge.token().to_owned(),
            session: seat(&bus, &yard.home, &repo)?.id,
            repo,
            sent: Arc::clone(&sent),
        };
        working.push(runtime.spawn(async move {
            let mut turn = 0;
            while Instant::now() < ends {
                turn += 1;
                agent.turn(turn).await?;
            }
            Ok::<u64, anyhow::Error>(turn)
        }));
    }
    println!("| Second | Events | Memory, MB | Open files | Threads |\n|-|-|-|-|-|");
    let began = Instant::now();
    let pause = Duration::from_secs(seconds) / SAMPLES;
    for sample in 1..=SAMPLES {
        std::thread::sleep((began + pause * sample).saturating_duration_since(Instant::now()));
        let weight = weight()?;
        println!(
            "| {} | {} | {:.0} | {} | {} |",
            began.elapsed().as_secs(),
            sent.load(Ordering::Relaxed),
            weight.megabytes,
            weight.files,
            weight.threads
        );
    }
    let mut turns = 0;
    for agent in working {
        turns += runtime.block_on(agent)??;
    }
    std::thread::sleep(REST);
    let weight = weight()?;
    println!(
        "| at rest | {} | {:.0} | {} | {} |",
        sent.load(Ordering::Relaxed),
        weight.megabytes,
        weight.files,
        weight.threads
    );
    println!("\n{agents} agents, {turns} turns, nobody was left without an answer");
    Ok(())
}
