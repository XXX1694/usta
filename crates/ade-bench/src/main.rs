mod again;
mod arguments;
mod claude;
mod files;
mod host;
mod judge;
mod ledger;
mod outcome;
mod probe;
mod process;
mod report;
mod runner;
mod stream;
mod task;
mod told;
mod variant;

use anyhow::Result;

use arguments::Command;

fn main() -> Result<()> {
    match arguments::parse(std::env::args().skip(1))? {
        Command::List => runner::list(),
        Command::Prove { tasks } => judge::prove(&tasks),
        Command::Run(plan) => runner::run(&plan),
        Command::Report { folder } => report::print(&folder),
        Command::Hooks { guard } => probe::hooks(&guard),
        Command::Soak { seconds, agents } => probe::soak(seconds, agents),
        Command::Again { folder } => again::judge_again(&folder),
        Command::Told { folder, command } => told::told(&folder, &command),
        Command::Host(hosted) => host::host(&hosted),
        Command::Tools { home, session } => host::serve_tools(&home, &session),
        Command::Help => {
            print!("{}", arguments::HELP);
            Ok(())
        }
    }
}
