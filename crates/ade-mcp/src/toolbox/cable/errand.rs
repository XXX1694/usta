use std::path::Path;

use ade_core::SessionId;
use ade_devices::ByCable;
use ade_devices::logbook::{Filter, Level};
use ade_devices::phones::Make;
use ade_project::Apps;
use serde_json::Value;

use super::builds::Build;
use super::place;
use crate::cable::{
    DEVICE_APP, DEVICE_GET, DEVICE_INSTALL, DEVICE_LINK, DEVICE_LOGS, DEVICE_PUT, DEVICE_RECORD,
    DEVICE_RUN,
};
use crate::toolbox::Toolbox;
use crate::toolbox::handle::{needed, word};

const NO_FOLDER: &str = "Usta does not know the project folder of this session.";
const NO_APP: &str = "Usta could not read from this project which app is its own, and on the \
                      phone of a person only that one may be used. Ask the person to do it.";
const FEWEST: usize = 1;
const USUAL: usize = 100;
const MOST: usize = 400;
const FILM: u64 = 10;
const LONGEST_FILM: u64 = 60;

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum Does {
    Reads {
        filter: Filter,
        lines: usize,
    },
    Installs {
        build: Build,
        shown: String,
    },
    Runs {
        line: String,
    },
    Removes,
    Clears,
    Permits {
        what: String,
        may: bool,
    },
    Opens {
        link: String,
    },
    Gets {
        inside: String,
    },
    Puts {
        file: Build,
        shown: String,
        inside: String,
    },
    Films {
        seconds: u64,
    },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Errand {
    pub(super) phone: String,
    pub(super) name: String,
    pub(super) app: String,
    pub(super) does: Does,
}

#[derive(Clone, Debug)]
pub struct AtHand {
    pub id: String,
    pub name: String,
    pub cable: ByCable,
}

fn level(arguments: &Value) -> Result<Level, String> {
    Ok(match word(arguments, "level") {
        None | Some("all") => Level::Verbose,
        Some("info") => Level::Info,
        Some("warning") => Level::Warning,
        Some("error") => Level::Error,
        Some(other) => return Err(format!("There is no level {other}.")),
    })
}

fn how_many(arguments: &Value) -> usize {
    let lines = arguments["lines"].as_u64();
    let lines = lines.and_then(|lines| usize::try_from(lines).ok());
    lines.unwrap_or(USUAL).clamp(FEWEST, MOST)
}

fn own_app(apps: &Apps, make: Make) -> Option<String> {
    match make {
        Make::Android => apps.android.as_ref()?.package.clone(),
        Make::Iphone => apps.apple.as_ref()?.bundle.clone(),
    }
}

impl Errand {
    pub(super) fn read(
        toolbox: &Toolbox,
        session: SessionId,
        tool: &str,
        arguments: &Value,
    ) -> Result<(Self, ByCable), String> {
        let machine = &toolbox.shared.machine;
        let at_hand = machine.at_hand(session, word(arguments, "device"));
        let at_hand = at_hand.map_err(|error| error.to_string())?;
        let folder = toolbox.folder(session).ok_or(NO_FOLDER)?;
        let apps = Apps::read(&folder);
        let make = at_hand.cable.make();
        let app = own_app(&apps, make);
        let ground = Ground {
            toolbox,
            session,
            folder: &folder,
            apps: &apps,
            at_hand: &at_hand,
        };
        let does = ground.does(tool, arguments)?;
        let app = match does {
            Does::Runs { .. } | Does::Installs { .. } | Does::Films { .. } => {
                app.unwrap_or_default()
            }
            Does::Reads { .. } if make == Make::Iphone => app.unwrap_or_default(),
            _ => app.ok_or(NO_APP)?,
        };
        let AtHand { id, name, cable } = at_hand;
        let phone = Self {
            phone: id,
            name,
            app,
            does,
        };
        Ok((phone, cable))
    }

    pub(super) fn is_the_same_as(&self, other: &Self) -> bool {
        self.phone == other.phone && self.app == other.app && self.does == other.does
    }

    pub(super) fn waits_for_a_yes(&self) -> bool {
        let only_looks = matches!(
            self.does,
            Does::Reads { .. } | Does::Opens { .. } | Does::Gets { .. }
        );
        !only_looks
    }

    pub(super) fn told(&self) -> String {
        let deed = match &self.does {
            Does::Reads { .. } => format!("Reads the log of {}", self.app),
            Does::Installs { build, shown } => build.installs(shown, &self.app),
            Does::Runs { line } => format!("Builds and runs the project:\n{line}"),
            Does::Removes => format!("Removes {} with its data", self.app),
            Does::Clears => format!("Erases the data of {}", self.app),
            Does::Permits { what, may: true } => format!("Allows {} {what}", self.app),
            Does::Permits { what, may: false } => format!("Takes {what} back from {}", self.app),
            Does::Opens { link } => format!("Opens {link} in {}", self.app),
            Does::Gets { inside } => format!("Copies {inside} out of {}", self.app),
            Does::Puts { shown, inside, .. } => {
                format!("Puts {shown} into {} as {inside}", self.app)
            }
            Does::Films { seconds } => format!("Records the screen for {seconds} s"),
        };
        format!("On {}\n{deed}", self.name)
    }
}

struct Ground<'a> {
    toolbox: &'a Toolbox,
    session: SessionId,
    folder: &'a Path,
    apps: &'a Apps,
    at_hand: &'a AtHand,
}

impl Ground<'_> {
    fn does(&self, tool: &str, arguments: &Value) -> Result<Does, String> {
        let make = self.at_hand.cable.make();
        Ok(match tool {
            DEVICE_LOGS => Does::Reads {
                filter: Filter {
                    least: level(arguments)?,
                    sought: word(arguments, "contains").unwrap_or_default().to_owned(),
                },
                lines: how_many(arguments),
            },
            DEVICE_INSTALL => {
                let build = match word(arguments, "file") {
                    Some(file) => Build::named(self.folder, file, make)?,
                    None => Build::usual(self.folder, self.apps, make)?,
                };
                let build = build.reading_its_app();
                let shown = build.told(self.folder);
                Does::Installs { build, shown }
            }
            DEVICE_RUN => {
                let shop = self.toolbox.shared.shop.open()?;
                let line = shop.plans(self.session, &self.at_hand.id)?;
                Does::Runs { line }
            }
            DEVICE_APP => match needed(arguments, "do")? {
                "remove" => Does::Removes,
                "clear_data" => Does::Clears,
                may @ ("allow" | "forbid") => Does::Permits {
                    what: place::permission(word(arguments, "permission"))?,
                    may: may == "allow",
                },
                other => return Err(format!("device_app does not know {other}.")),
            },
            DEVICE_LINK => Does::Opens {
                link: place::link(needed(arguments, "link")?)?,
            },
            DEVICE_GET => Does::Gets {
                inside: place::inside(needed(arguments, "path")?)?,
            },
            DEVICE_PUT => {
                let file = Build::any_file(self.folder, needed(arguments, "file")?)?;
                Does::Puts {
                    shown: file.told(self.folder),
                    inside: place::inside(needed(arguments, "path")?)?,
                    file,
                }
            }
            DEVICE_RECORD => Does::Films {
                seconds: arguments["seconds"]
                    .as_u64()
                    .unwrap_or(FILM)
                    .clamp(1, LONGEST_FILM),
            },
            other => return Err(format!("There is no tool {other}.")),
        })
    }
}
