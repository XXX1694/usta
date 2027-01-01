use std::path::PathBuf;
use std::thread;
use std::time::Duration;

use ade_core::{Program, ProgramError, find_program};

use super::{EMULATOR, Plug};

const LOOKS_FOR: Duration = Duration::from_millis(900);
const SDK: [&str; 2] = ["ANDROID_HOME", "ANDROID_SDK_ROOT"];
const USUAL_SDK: &str = "Library/Android/sdk";
const TOOLS: &str = "platform-tools";
const ON_THE_WIRE: [&str; 3] = ["-p", "IOUSB", "-w0"];
const OF_APPLE: [&str; 2] = ["iPhone", "iPad"];
const HEADER: &str = "List of devices";

#[derive(Clone, Debug)]
pub(crate) struct Sockets {
    pub(super) adb: Option<Program>,
    pub(super) ioreg: Option<Program>,
    pub(super) looks_for: Duration,
}

impl Default for Sockets {
    fn default() -> Self {
        Self {
            adb: None,
            ioreg: None,
            looks_for: LOOKS_FOR,
        }
    }
}

fn at_home(folder: &str) -> Option<PathBuf> {
    std::env::home_dir().map(|home| home.join(folder))
}

fn lists_a_phone(listed: &str) -> bool {
    let lines = listed.lines().map(str::trim);
    lines
        .filter(|line| !(line.is_empty() || line.starts_with(HEADER) || line.starts_with('*')))
        .any(|line| !line.starts_with(EMULATOR))
}

fn names_one_of_apple(said: &str) -> bool {
    OF_APPLE.iter().any(|name| said.contains(name))
}

impl Sockets {
    pub(crate) fn of_this_mac() -> Self {
        let named = SDK.into_iter().filter_map(std::env::var_os);
        let named = named.map(PathBuf::from).chain(at_home(USUAL_SDK));
        let places: Vec<PathBuf> = named.map(|root| root.join(TOOLS)).collect();
        let system = [PathBuf::from("/usr/sbin")];
        Self {
            adb: find_program("adb", &places).map(Program::at),
            ioreg: find_program("ioreg", &system).map(Program::at),
            ..Self::default()
        }
    }

    fn sees(&self, program: Option<&Program>, args: &[&str], has_one: fn(&str) -> bool) -> bool {
        match program.map(|program| program.text(args, self.looks_for)) {
            Some(Ok(said)) => has_one(&said),
            Some(Err(ProgramError::TimedOut(_))) => true,
            Some(Err(_)) | None => false,
        }
    }

    pub(super) fn hold(&self, plug: Plug) -> bool {
        let has_an_android = || self.sees(self.adb.as_ref(), &["devices"], lists_a_phone);
        let has_an_iphone = || self.sees(self.ioreg.as_ref(), &ON_THE_WIRE, names_one_of_apple);
        thread::scope(|scope| {
            let iphone = (plug == Plug::Any).then(|| scope.spawn(has_an_iphone));
            has_an_android() || iphone.is_some_and(|looks| looks.join().unwrap_or(true))
        })
    }
}
