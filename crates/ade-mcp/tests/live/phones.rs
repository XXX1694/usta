use std::net::TcpListener;
use std::path::PathBuf;
use std::process::{Child, Command, Stdio};
use std::thread;
use std::time::{Duration, Instant};

const SERIAL: &str = "emulator-5554";
const BOOT_PATIENCE: Duration = Duration::from_secs(240);
const LAST_WAIT: Duration = Duration::from_secs(40);
const FLAGS_FILE: &str = "/data/local/tmp/chrome-command-line";
const NO_WELCOME: &str = "chrome --disable-fre --no-first-run --no-default-browser-check \
                          --disable-features=PrivacySandboxSettings4";

pub fn said(program: &str, words: &[&str]) -> String {
    let output = Command::new(program).args(words).output().unwrap();
    String::from_utf8_lossy(&output.stdout).trim().to_owned()
}

pub fn simctl(words: &[&str]) -> String {
    let words: Vec<&str> = ["simctl"].iter().chain(words).copied().collect();
    said("xcrun", &words)
}

pub fn booted_simulators() -> String {
    simctl(&["list", "devices", "booted"])
}

pub fn emulators_on() -> bool {
    said(&sdk("platform-tools/adb"), &["devices"]).contains("emulator-")
}

pub struct Simulator(pub String);

impl Simulator {
    pub fn booted(udid: &str) -> Self {
        let on = booted_simulators();
        assert!(!on.contains("(Booted)"), "somebody uses a simulator: {on}");
        simctl(&["bootstatus", udid, "-b"]);
        Self(udid.to_owned())
    }

    pub fn id(&self) -> String {
        format!("ios:{}", self.0)
    }

    pub fn looks(&self) -> Vec<String> {
        ["appearance", "content_size"]
            .map(|key| simctl(&["ui", &self.0, key]))
            .into()
    }
}

impl Drop for Simulator {
    fn drop(&mut self) {
        simctl(&["shutdown", &self.0]);
    }
}

pub fn looks_of_the_emulator() -> Vec<String> {
    let adb = sdk("platform-tools/adb");
    ["cmd uimode night", "settings get system font_scale"]
        .map(|words| said(&adb, &["-s", SERIAL, "shell", words]))
        .into()
}

pub struct Emulator {
    process: Child,
    adb: String,
}

fn sdk(tool: &str) -> String {
    let home = PathBuf::from(std::env::var_os("HOME").unwrap());
    let path = home.join("Library/Android/sdk").join(tool);
    path.to_string_lossy().into_owned()
}

impl Emulator {
    pub fn booted_for_nothing_to_stay(avd: &str) -> Self {
        let adb = sdk("platform-tools/adb");
        let on = said(&adb, &["devices"]);
        assert!(!on.contains("emulator-"), "somebody uses an emulator: {on}");
        let free = TcpListener::bind(("127.0.0.1", 0)).unwrap();
        let port = free.local_addr().unwrap().port().to_string();
        drop(free);
        let process = Command::new(sdk("emulator/emulator"))
            .args(["-avd", avd, "-read-only", "-no-window", "-no-audio"])
            .args(["-no-boot-anim", "-no-snapshot-load", "-no-snapshot-save"])
            .args(["-gpu", "host", "-grpc-use-token", "-grpc", &port])
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .unwrap();
        let emulator = Self { process, adb };
        let begun = Instant::now();
        while emulator.shell("getprop sys.boot_completed") != "1" {
            assert!(begun.elapsed() < BOOT_PATIENCE, "the emulator did not boot");
            thread::sleep(Duration::from_secs(1));
        }
        println!(
            "--- the emulator booted in {:.0} s",
            begun.elapsed().as_secs_f32()
        );
        emulator.shell(&format!("echo '{NO_WELCOME}' > {FLAGS_FILE}"));
        emulator.shell("am set-debug-app --persistent com.android.chrome");
        emulator.shell("am force-stop com.android.chrome");
        emulator
    }

    fn shell(&self, words: &str) -> String {
        said(&self.adb, &["-s", SERIAL, "shell", words])
    }

    pub fn id(&self) -> String {
        format!("android:{SERIAL}")
    }

    pub fn looks(&self) -> Vec<String> {
        looks_of_the_emulator()
    }
}

impl Drop for Emulator {
    fn drop(&mut self) {
        said(&self.adb, &["-s", SERIAL, "emu", "kill"]);
        let begun = Instant::now();
        while begun.elapsed() < LAST_WAIT {
            if self.process.try_wait().is_ok_and(|over| over.is_some()) {
                return;
            }
            thread::sleep(Duration::from_millis(200));
        }
        let _ = self.process.kill();
    }
}
