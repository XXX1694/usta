mod agreed;
mod builds;
mod errand;
mod place;
mod workshop;

use std::fs;
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

use ade_bridge::Asked;
use ade_core::SessionId;
use ade_devices::ByCable;
use ade_devices::logbook::{Book, Entry};
use ade_devices::phones::Make;
use serde_json::Value;

pub(super) use agreed::Agreed;
pub use errand::AtHand;
pub(super) use workshop::Shop;
pub use workshop::Workshop;

use self::errand::{Does, Errand};
use super::Toolbox;
use crate::cable;
use crate::reply::Reply;

const FROM_A_PHONE: &str = "from-a-phone";
const SILENT: &str = "The app has written nothing that fits. If it does not run, open it with \
                      open_app or start it with device_run.";
const NOT_RUNNING: &str = "The project does not run from Usta, so there is no log. The log of an \
                           app on an iPhone is what its run prints: start it with device_run.";
const BEGUN: &str = "The run has begun in the Run tab. Building takes a while: read how it goes \
                     with device_logs.";

pub(super) fn answer(toolbox: &Toolbox, asked: &Asked) -> Option<Reply> {
    cable::is_ours(&asked.tool).then(|| done(toolbox, asked).unwrap_or_else(Reply::refused))
}

fn done(toolbox: &Toolbox, asked: &Asked) -> Result<Reply, String> {
    let (session, tool) = (asked.session, asked.tool.as_str());
    let (errand, cable) = Errand::read(toolbox, session, tool, &asked.arguments)?;
    if errand.waits_for_a_yes() {
        toolbox
            .shared
            .agreed
            .lets(session, tool, &errand, asked.tool_use.as_deref())?;
    }
    let said = run(toolbox, session, &errand, &cable)?;
    let family = cable.make().family();
    toolbox.bench(session).step(family, tool, "", None);
    Ok(Reply::ok(said))
}

fn run(
    toolbox: &Toolbox,
    session: SessionId,
    errand: &Errand,
    cable: &ByCable,
) -> Result<String, String> {
    let (app, name) = (errand.app.as_str(), errand.name.as_str());
    let done = match &errand.does {
        Does::Reads { filter, lines } => {
            let mut entries = entries(toolbox, session, app, cable)?;
            entries.retain(|entry| filter.lets(entry));
            let from = entries.len().saturating_sub(*lines);
            let told: Vec<String> = entries[from..].iter().map(Entry::told).collect();
            return Ok(match told.is_empty() {
                true => SILENT.to_owned(),
                false => told.join("\n"),
            });
        }
        Does::Runs { line } => {
            let shop = toolbox.shared.shop.open()?;
            return shop
                .runs(session, &errand.phone, line)
                .map(|()| BEGUN.to_owned());
        }
        Does::Installs { build, shown } => cable
            .installs(&build.file)
            .map(|()| format!("Installed {shown} on {name}.")),
        Does::Removes => cable
            .removes(app)
            .map(|()| format!("Removed {app} from {name}.")),
        Does::Clears => cable
            .clears(app)
            .map(|()| format!("Erased the data of {app} on {name}.")),
        Does::Permits { what, may } => cable.permits(app, what, *may).map(|()| match may {
            true => format!("{app} may use {what} now."),
            false => format!("{app} may not use {what} any more."),
        }),
        Does::Opens { link } => cable
            .opens(app, link)
            .map(|()| format!("Opened {link} in {app}.")),
        Does::Gets { inside } => {
            let last = inside.rsplit('/').next().unwrap_or(inside);
            let to = folder_for(toolbox, session)?.join(last);
            let got = cable.gets(app, inside, &to);
            got.map(|()| format!("Copied to {}.", to.display()))
        }
        Does::Puts { file, inside, .. } => cable
            .puts(app, &file.file, inside)
            .map(|()| format!("Put {inside} into {app} on {name}.")),
        Does::Films { seconds } => {
            let taken = SystemTime::now().duration_since(UNIX_EPOCH);
            let taken = taken.map_or(0, |since| since.as_millis());
            let to = folder_for(toolbox, session)?.join(format!("{taken}-phone.mp4"));
            let filmed = cable.films(*seconds, &to);
            filmed.map(|()| format!("The film is {}.", to.display()))
        }
    };
    done.map_err(|error| error.to_string())
}

fn folder_for(toolbox: &Toolbox, session: SessionId) -> Result<PathBuf, String> {
    let captures = toolbox.shared.captures.join(session.to_string());
    let folder = captures.join(FROM_A_PHONE);
    fs::create_dir_all(&folder).map_err(|error| error.to_string())?;
    Ok(folder)
}

fn entries(
    toolbox: &Toolbox,
    session: SessionId,
    app: &str,
    cable: &ByCable,
) -> Result<Vec<Entry>, String> {
    if cable.make() == Make::Android {
        return cable.log(app).map_err(|error| error.to_string());
    }
    let printed = toolbox.shared.shop.open()?.printed(session);
    let printed = printed.ok_or(NOT_RUNNING)?;
    let mut book = Book::default();
    printed.lines().for_each(|line| book.console(line));
    Ok(book.entries())
}

pub(super) fn plan_of(
    toolbox: &Toolbox,
    session: SessionId,
    tool: &str,
    arguments: &Value,
) -> Option<String> {
    if !cable::is_ours(tool) {
        return None;
    }
    Some(match Errand::read(toolbox, session, tool, arguments) {
        Ok((errand, _)) => {
            let told = errand.told();
            toolbox.shared.agreed.is_read(session, tool, errand);
            told
        }
        Err(why) => why,
    })
}
