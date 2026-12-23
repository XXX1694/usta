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
use anyhow::{Context as _, Result, bail};

use crate::claude::Launch;
use crate::task::Task;

const ORCHESTRATOR: &str = include_str!("../../ade-ui/src/terminals/orchestrator.txt");
const BY_SIZE: &str = include_str!("../../ade-ui/src/terminals/by-size.txt");
const TRIAL_BY_SIZE: &str = "size";
const TRIALS: [&str; 1] = [TRIAL_BY_SIZE];
const ROOM: usize = 4096;
pub const TRACE: &str = "trace.jsonl";

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Hosted {
    pub repo: PathBuf,
    pub home: PathBuf,
    pub task: PathBuf,
    pub model: String,
    pub effort: String,
    pub trials: Vec<String>,
}

pub fn host(hosted: &Hosted) -> Result<()> {
    let unknown = |trial: &&String| !TRIALS.contains(&trial.as_str());
    if let Some(trial) = hosted.trials.iter().find(unknown) {
        bail!("this harness does not know the trial {trial}");
    }
    let tries = |trial: &str| hosted.trials.iter().any(|known| known == trial);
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
    let project = Project::new("bench", &hosted.repo);
    Approvals::at(&hosted.home).approve(project.id, &Gates::of(task.checks))?;
    let session = TaskSession::new("Bench", "", &hosted.repo)
        .with_project(project.id)
        .with_model(hosted.model.as_str())
        .with_effort(Effort::from_level(&hosted.effort).context("unknown effort")?)
        .with_permission_mode(PermissionMode::Auto)
        .orchestrating(true)
        .choosing_the_team_by_size(tries(TRIAL_BY_SIZE));
    bus.publish_project(project);
    bus.publish_session(session.clone());
    runtime.spawn(watch(heard, bus.clone(), hosted.home.join(TRACE)));
    println!(
        "{}",
        serde_json::to_string(&launch(&hosted.home, &session)?)?
    );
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

fn launch(home: &Path, session: &TaskSession) -> Result<Launch> {
    let program = std::env::current_exe().context("finding this program")?;
    let id = session.id.to_string();
    let tools = ade_mcp::registration(&program, home, &id);
    let allowed = format!("mcp__{}__*", ade_mcp::catalog::SERVER);
    let instructions = if session.team_by_size {
        BY_SIZE
    } else {
        ORCHESTRATOR
    };
    let args = [
        "--append-system-prompt",
        instructions.trim(),
        "--mcp-config",
        &tools,
        "--allowedTools",
        &allowed,
    ];
    Ok(Launch {
        args: args.map(str::to_owned).to_vec(),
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
