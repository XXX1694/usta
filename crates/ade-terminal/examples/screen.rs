use std::error::Error;
use std::time::Duration;

use ade_terminal::{Command, GridSize, SpawnOptions, Terminal, TerminalEvent};

const USAGE: &str = "usage: screen <columns> <rows> [wait=<ms> | send=<text> | dir=<path>]... -- <program> [args]...\n\
                     send understands \\r, \\e, \\t and \\x03";

enum Step {
    Wait(u64),
    Send(String),
}

fn unescape(text: &str) -> String {
    text.replace("\\r", "\r")
        .replace("\\e", "\x1b")
        .replace("\\t", "\t")
        .replace("\\x03", "\x03")
}

#[tokio::main(flavor = "current_thread")]
async fn main() -> Result<(), Box<dyn Error>> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let split = args.iter().position(|arg| arg == "--").ok_or(USAGE)?;
    let (head, program) = (&args[..split], &args[split + 1..]);
    let [columns, rows, steps @ ..] = head else {
        return Err(USAGE.into());
    };
    let (name, rest) = program.split_first().ok_or(USAGE)?;

    let mut options = SpawnOptions::new(Command::new(name.clone(), rest.to_vec()))
        .with_size(GridSize::new(columns.parse()?, rows.parse()?));
    let mut plan = Vec::new();
    for step in steps {
        match step.split_once('=') {
            Some(("wait", millis)) => plan.push(Step::Wait(millis.parse()?)),
            Some(("send", text)) => plan.push(Step::Send(unescape(text))),
            Some(("dir", path)) => options = options.in_directory(path),
            _ => return Err(USAGE.into()),
        }
    }

    let (terminal, mut events) = Terminal::spawn(options)?;
    for step in plan {
        match step {
            Step::Wait(millis) => tokio::time::sleep(Duration::from_millis(millis)).await,
            Step::Send(text) => {
                terminal.send_text(&text);
            }
        }
    }

    let snapshot = terminal.snapshot();
    println!("{}", snapshot.text());
    println!("--");
    println!("cursor: {:?}", snapshot.cursor);
    println!("modes: {:?}", terminal.modes());
    println!("history: {}", snapshot.history);
    while let Ok(event) = events.try_recv() {
        if event != TerminalEvent::Wakeup {
            println!("event: {event:?}");
        }
    }
    Ok(())
}
