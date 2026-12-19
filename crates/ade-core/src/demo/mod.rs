mod beats;
mod script;

use std::collections::HashMap;
use std::path::PathBuf;
use std::time::Duration;

use crate::bus::EventBus;
use crate::command::{Command, CommandReceiver};
use crate::session::{AgentStatus, Stage, TaskSession};
use crate::trace::{TraceEvent, TraceKind, TracePayload};
use script::{BEATS, CONTEXT_WINDOW, DemoTask, TASKS};

const ORCHESTRATOR: &str = "Orchestrator";
const TITLE_LIMIT: usize = 64;

#[derive(Clone, Copy, Debug)]
pub struct DemoConfig {
    pub beat_gap: Duration,
    pub task_gap: Duration,
}

impl Default for DemoConfig {
    fn default() -> Self {
        Self {
            beat_gap: Duration::from_millis(650),
            task_gap: Duration::from_secs(6),
        }
    }
}

pub struct DemoPlayer {
    bus: EventBus,
    commands: CommandReceiver,
    config: DemoConfig,
    project_root: PathBuf,
    session: TaskSession,
    paused: bool,
    status_before_pause: AgentStatus,
    usage: HashMap<&'static str, u64>,
    touched: Vec<&'static str>,
    pending_prompt: Option<String>,
}

impl DemoPlayer {
    pub fn new(bus: EventBus, commands: CommandReceiver, project_root: impl Into<PathBuf>) -> Self {
        let project_root = project_root.into();
        Self {
            bus,
            commands,
            config: DemoConfig::default(),
            session: TaskSession::new("", "", project_root.clone()),
            project_root,
            paused: false,
            status_before_pause: AgentStatus::Idle,
            usage: HashMap::new(),
            touched: Vec::new(),
            pending_prompt: None,
        }
    }

    pub fn with_config(mut self, config: DemoConfig) -> Self {
        self.config = config;
        self
    }

    pub async fn run(mut self) {
        for task in TASKS.iter().cycle() {
            if !self.run_task(task).await {
                break;
            }
        }
    }

    async fn run_task(&mut self, task: &DemoTask) -> bool {
        self.start_session(task);
        for beat in BEATS {
            if !self.play(beat).await || !self.wait(self.config.beat_gap).await {
                return false;
            }
        }
        self.session.agent_status = AgentStatus::ReadyForReview;
        self.publish_session();
        self.wait(self.config.task_gap).await
    }

    fn start_session(&mut self, task: &DemoTask) {
        let queued = self.pending_prompt.take();
        let (title, prompt) = match &queued {
            Some(text) => (title_of(text), text.clone()),
            None => (task.title.to_owned(), task.prompt.to_owned()),
        };
        self.session = TaskSession::new(title, prompt.clone(), self.project_root.clone())
            .with_branch(task.branch)
            .with_slot(1)
            .with_stage(Stage::Planner)
            .with_agent_status(AgentStatus::Working)
            .with_permission_mode(self.session.permission_mode);
        self.usage.clear();
        self.touched.clear();
        self.publish_session();
        if queued.is_none() {
            self.emit_prompt(prompt);
        }
    }

    fn add_usage(&mut self, agent: &'static str, tokens: u64) {
        let used = self.usage.entry(agent).or_insert(0);
        *used += tokens;
        let used = *used;
        let event = self
            .event(
                agent,
                TraceKind::Usage,
                format!("Context {used} / {CONTEXT_WINDOW} tokens"),
            )
            .with_payload(TracePayload::Usage {
                used_tokens: used,
                context_window: CONTEXT_WINDOW,
            });
        self.bus.publish_trace(event.finished());
    }

    fn emit_text(&mut self, agent: &'static str, kind: TraceKind, text: &str) {
        let event = self
            .event(agent, kind, first_line(text))
            .with_payload(TracePayload::Text {
                text: text.to_owned(),
            });
        self.bus.publish_trace(event.finished());
    }

    fn emit_prompt(&mut self, text: String) {
        let event = TraceEvent::new(
            self.session.id,
            Stage::Direct,
            "You",
            TraceKind::Prompt,
            first_line(&text),
        )
        .with_payload(TracePayload::Text { text });
        self.bus.publish_trace(event.finished());
    }

    fn event(&self, agent: &str, kind: TraceKind, summary: impl Into<String>) -> TraceEvent {
        TraceEvent::new(self.session.id, self.session.stage, agent, kind, summary)
    }

    fn publish_session(&mut self) {
        self.session.touch();
        self.bus.publish_session(self.session.clone());
    }

    async fn wait(&mut self, duration: Duration) -> bool {
        let sleep = tokio::time::sleep(duration);
        tokio::pin!(sleep);
        loop {
            tokio::select! {
                () = &mut sleep, if !self.paused => return true,
                command = self.commands.recv() => match command {
                    Some(command) => self.handle(command),
                    None => return false,
                },
            }
        }
    }

    fn handle(&mut self, command: Command) {
        match command {
            Command::Pause if !self.paused => {
                self.paused = true;
                self.status_before_pause = self.session.agent_status;
                self.session.agent_status = AgentStatus::Paused;
                self.publish_session();
            }
            Command::Resume if self.paused => {
                self.paused = false;
                self.session.agent_status = self.status_before_pause;
                self.publish_session();
            }
            Command::Pause | Command::Resume => {}
            Command::SetPermissionMode(mode) => {
                self.session.permission_mode = mode;
                self.publish_session();
            }
            Command::SubmitPrompt { text } => {
                self.emit_prompt(text.clone());
                self.pending_prompt = Some(text);
            }
        }
    }
}

fn first_line(text: &str) -> String {
    text.lines().next().unwrap_or_default().to_owned()
}

fn title_of(text: &str) -> String {
    let line = first_line(text);
    if line.chars().count() <= TITLE_LIMIT {
        line
    } else {
        let mut title: String = line.chars().take(TITLE_LIMIT - 1).collect();
        title.push('…');
        title
    }
}

fn token_estimate(text: &str) -> u64 {
    u64::try_from(text.len() / 4).unwrap_or(u64::MAX).max(1)
}
