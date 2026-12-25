use std::collections::BTreeMap;
use std::fs::OpenOptions;
use std::io::{Read as _, Write as _};
use std::path::{Path, PathBuf};
use std::sync::Arc;

use ade_bridge::{Bridge, SESSION_VARIABLE};
use ade_core::{
    BusEvent, BusRecv, BusSubscription, Effort, EventBus, PermissionDecision, PermissionMode,
    Project, QuestionAnswer, TaskSession, TraceEvent, TracePayload, UserReply,
};
use ade_mcp::Toolbox;
use ade_project::{Approvals, Gates, Kit, KitKind, suggest};
use anyhow::{Context as _, Result};

use crate::claude::Launch;
use crate::files::git;
use crate::task::Task;
use crate::trials::{self, Trials};

const ORCHESTRATOR: &str = include_str!("../../ade-host/src/launch/orchestrator.txt");
const BY_SIZE: &str = include_str!("../../ade-host/src/launch/by-size.txt");
const TEAMS_VARIABLE: &str = "CLAUDE_CODE_EXPERIMENTAL_AGENT_TEAMS";
const MOST_FOLDERS: usize = 24;
const ROOM: usize = 4096;
pub const TRACE: &str = "trace.jsonl";

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Hosted {
    pub repo: PathBuf,
    pub home: PathBuf,
    pub task: PathBuf,
    pub model: String,
    pub effort: String,
    pub trials: Trials,
}

pub fn host(hosted: &Hosted) -> Result<()> {
    let runtime = tokio::runtime::Builder::new_multi_thread()
        .worker_threads(2)
        .enable_all()
        .build()?;
    let task = Task::load(&hosted.task)?;
    let bus = EventBus::new(ROOM);
    let heard = bus.subscribe();
    let toolbox = Toolbox::new(bus.clone(), &hosted.home);
    let bridge = runtime.block_on(Bridge::start_serving(
        &hosted.home,
        bus.clone(),
        Arc::new(toolbox),
    ))?;
    bridge.installer().install(&hosted.repo)?;
    equip(&hosted.repo, &hosted.home)?;
    hosted.trials.equip(&hosted.repo)?;
    let project = Project::new("bench", &hosted.repo);
    Approvals::at(&hosted.home).approve(project.id, &Gates::of(task.checks))?;
    let session = TaskSession::new("Bench", "", &hosted.repo)
        .with_project(project.id)
        .with_model(hosted.model.as_str())
        .with_effort(Effort::from_level(&hosted.effort).context("unknown effort")?)
        .with_permission_mode(PermissionMode::Auto)
        .orchestrating(true)
        .choosing_the_team_by_size(hosted.trials.tries(trials::BY_SIZE));
    bus.publish_project(project);
    bus.publish_session(session.clone());
    runtime.spawn(watch(heard, bus.clone(), hosted.home.join(TRACE)));
    let mut launch = launch(hosted, &session)?;
    if hosted.trials.tries(trials::TEAMS) {
        launch.env.insert(TEAMS_VARIABLE.to_owned(), "1".to_owned());
    }
    if hosted.trials.tries(trials::MAP)
        && let Some(instructions) = launch.args.get_mut(1)
    {
        instructions.push_str(&map(&hosted.repo)?);
    }
    println!("{}", serde_json::to_string(&launch)?);
    std::io::stdout().flush()?;
    std::io::stdin().read_to_end(&mut Vec::new())?;
    drop(bridge);
    Ok(())
}

fn equip(repo: &Path, home: &Path) -> Result<()> {
    let library = Kit::library(home);
    library.seed()?;
    let kit = Kit::of_project(repo);
    for agent in suggest(repo)?.agents {
        library.copy_into(KitKind::Agent, agent, &kit)?;
    }
    Ok(())
}

fn map(repo: &Path) -> Result<String> {
    let files = git(repo, &["ls-files"])?;
    let mut folders: BTreeMap<&str, usize> = BTreeMap::new();
    for file in files.lines() {
        let folder = file.rsplit_once('/').map_or(".", |(folder, _)| folder);
        *folders.entry(folder).or_default() += 1;
    }
    let mut folders: Vec<_> = folders.into_iter().collect();
    folders.sort_by_key(|(_, count)| std::cmp::Reverse(*count));
    let listed: Vec<String> = folders
        .iter()
        .take(MOST_FOLDERS)
        .map(|(folder, count)| format!("{folder} ({count})"))
        .collect();
    Ok(format!(
        "\n\nMap of the project, folders with the number of files: {}",
        listed.join(", ")
    ))
}

fn launch(hosted: &Hosted, session: &TaskSession) -> Result<Launch> {
    let program = std::env::current_exe().context("finding this program")?;
    let id = session.id.to_string();
    let tools = ade_mcp::registration(&program, &hosted.home, &id);
    let allowed = format!("mcp__{}__*", ade_mcp::catalog::SERVER);
    let usual = if session.team_by_size {
        BY_SIZE
    } else {
        ORCHESTRATOR
    };
    let instructions = hosted.trials.instructions(usual)?;
    let args = [
        "--append-system-prompt",
        &instructions,
        "--mcp-config",
        &tools,
        "--allowedTools",
        &allowed,
    ];
    let mut args = args.map(str::to_owned).to_vec();
    args.extend(hosted.trials.flags());
    Ok(Launch {
        args,
        env: BTreeMap::from([(SESSION_VARIABLE.to_owned(), id)]),
    })
}

async fn watch(mut heard: BusSubscription, bus: EventBus, file: PathBuf) {
    let Ok(mut file) = OpenOptions::new().create(true).append(true).open(file) else {
        return;
    };
    loop {
        match heard.recv().await {
            BusRecv::Event(BusEvent::Trace(event)) => {
                if let Some(reply) = nobody_is_here(&event) {
                    bus.publish_reply(reply);
                }
                if let Ok(line) = serde_json::to_string(event.as_ref()) {
                    let _ = writeln!(file, "{line}");
                }
            }
            BusRecv::Closed => return,
            _ => {}
        }
    }
}

fn nobody_is_here(event: &TraceEvent) -> Option<UserReply> {
    match &event.payload {
        TracePayload::Permission {
            request_id,
            decision: None,
            ..
        } => Some(UserReply::Permission {
            session_id: event.session_id,
            request_id: request_id.clone(),
            decision: PermissionDecision::Deny,
            reason: Some("Nobody is here to allow this. Go on without it.".to_owned()),
        }),
        TracePayload::Question {
            request_id,
            answer: None,
            ..
        } => Some(UserReply::Question {
            session_id: event.session_id,
            request_id: request_id.clone(),
            answer: QuestionAnswer::Skipped,
        }),
        _ => None,
    }
}

pub fn serve_tools(home: &Path, session: &str) -> Result<()> {
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()?;
    let forward = ade_mcp::OverBridge::new(home, session);
    runtime
        .block_on(ade_mcp::serve_stdio(forward))
        .context("serving the tools of Usta")
}
