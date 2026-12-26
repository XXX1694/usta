use std::path::Path;
use std::time::Instant;

use ade_project::gates::run;
use ade_project::{Check, Gates};
use anyhow::Result;

const BEFORE_PER_CHECK: usize = 12 * 1024;
const LETTERS_IN_A_TOKEN: usize = 4;

pub fn told(folder: &Path, command: &str) -> Result<()> {
    let runtime = tokio::runtime::Builder::new_multi_thread()
        .worker_threads(2)
        .enable_all()
        .build()?;
    let plan = Gates::of([Check::new("check", command)]);
    let logs = std::env::temp_dir().join(format!("usta-told-{}", std::process::id()));
    let began = Instant::now();
    let report = runtime.block_on(run("/bin/zsh", folder, &[], &plan, |_| {}));
    let raw: usize = report.checked.iter().map(|it| it.output.len()).sum();
    let now = report.for_agent_keeping(Some(&logs)).unwrap_or_default();
    println!(
        "| `{command}` | {:.1} | {raw} | {} | {} | {} |",
        began.elapsed().as_secs_f64(),
        raw.min(BEFORE_PER_CHECK),
        now.len(),
        now.len() / LETTERS_IN_A_TOKEN
    );
    println!("\n{now}");
    Ok(())
}
