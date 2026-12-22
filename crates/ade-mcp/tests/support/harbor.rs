use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::Receiver;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use ade_board::{Limit, Patience};
use ade_core::{EventBus, SessionId};
use ade_devices::live::{Area, Clock, Live};
use ade_devices::{Before, DemoPhone, Device, DeviceError, Frame, Key, Node, Setting, Target};
use ade_mcp::{Asked, Listed, Machine, Reply, Rules, Toolbox};
use serde_json::Value;
use tempfile::TempDir;

pub const ONE: &str = "ios:one";
pub const TWO: &str = "ios:two";

pub type Log = Arc<Mutex<Vec<String>>>;

#[derive(Default)]
pub struct Weather {
    pub echoes: AtomicBool,
    pub starting: Mutex<Option<Receiver<()>>>,
    pub stopping: Mutex<Option<Receiver<()>>>,
}

struct Named {
    name: String,
    phone: DemoPhone,
    log: Log,
    slowness: Duration,
    weather: Arc<Weather>,
    typed: String,
}

impl Named {
    fn note(&self, words: impl std::fmt::Display) {
        self.log
            .lock()
            .unwrap()
            .push(format!("{} {words}", self.name));
    }
}

impl Device for Named {
    fn platform(&self) -> &'static str {
        "ios"
    }

    fn label(&self) -> String {
        self.name.clone()
    }

    fn lasting_name(&self) -> Option<String> {
        Some(format!("{} for good", self.name))
    }

    fn open(&mut self, target: &str) -> Result<(), DeviceError> {
        self.note(format!("open {target}"));
        self.phone.open(target)
    }

    fn tree(&mut self) -> Result<Node, DeviceError> {
        std::thread::sleep(self.slowness);
        let mut tree = self.phone.tree()?;
        if self.weather.echoes.load(Ordering::SeqCst) {
            let name = format!("You typed {}", self.typed);
            tree.children.push(Node {
                name,
                reference: "echo".to_owned(),
                ..Node::new("text")
            });
        }
        Ok(tree)
    }

    fn problems(&mut self) -> Vec<String> {
        vec![format!("the form got {}", self.typed)]
    }

    fn tap(&mut self, target: &Target) -> Result<(), DeviceError> {
        self.note("tap");
        self.phone.tap(target)
    }

    fn type_text(&mut self, text: &str, into: Option<&str>) -> Result<(), DeviceError> {
        self.note(format!("type {text}"));
        text.clone_into(&mut self.typed);
        self.phone.type_text(text, into)
    }

    fn key(&mut self, key: Key) -> Result<(), DeviceError> {
        self.phone.key(key)
    }

    fn swipe(&mut self, from: (i32, i32), to: (i32, i32)) -> Result<(), DeviceError> {
        self.phone.swipe(from, to)
    }

    fn screenshot(&mut self) -> Result<Frame, DeviceError> {
        self.phone.screenshot()
    }

    fn live(&self) -> Option<Live> {
        self.phone.live()
    }

    fn place_of(&self, target: &Target) -> Option<Area> {
        self.phone.place_of(target)
    }

    fn set(&mut self, setting: &Setting, _: &str) -> Result<Before, DeviceError> {
        self.note(format!("set {}", setting.name()));
        Ok(Before::new(setting.name(), "", "light"))
    }

    fn put_back(&mut self, before: &Before) -> Result<(), DeviceError> {
        self.note(format!("put back {}", before.setting));
        Ok(())
    }

    fn stop(&mut self) -> Result<(), DeviceError> {
        self.note("stop");
        let slowly = self.weather.stopping.lock().unwrap().take();
        if let Some(slowly) = slowly {
            let _ = slowly.recv();
        }
        Ok(())
    }
}

pub struct Harbor {
    pub log: Log,
    pub slowness: Duration,
    pub weather: Arc<Weather>,
}

impl Machine for Harbor {
    fn list(&self) -> Vec<Listed> {
        vec![
            Listed::ready(ONE, "a phone")
                .named("Phone One")
                .already_on(),
            Listed::ready(TWO, "a phone").named("Phone Two"),
            Listed::missing("android", "adb is not installed"),
        ]
    }

    fn start(&self, device: &str) -> Result<Box<dyn Device>, DeviceError> {
        let slowly = self.weather.starting.lock().unwrap().take();
        if let Some(slowly) = slowly {
            let _ = slowly.recv();
        }
        Ok(Box::new(Named {
            name: device.to_owned(),
            phone: DemoPhone::default(),
            log: Arc::clone(&self.log),
            slowness: self.slowness,
            weather: Arc::clone(&self.weather),
            typed: String::new(),
        }))
    }

    fn abandon(&self) {
        self.log.lock().unwrap().push("machine abandon".to_owned());
    }

    fn rules(&self) -> Option<Rules> {
        Some(Rules {
            limit: Limit {
                gigabytes: 64.0,
                cores: 32.0,
            },
            patience: Patience::default(),
            clock: Clock::default(),
        })
    }
}

pub struct Pier {
    pub toolbox: Toolbox,
    pub session: SessionId,
    pub log: Log,
    pub weather: Arc<Weather>,
    pub project: TempDir,
    pub home: TempDir,
}

pub fn pier() -> Pier {
    pier_with(Duration::ZERO)
}

pub fn pier_with(slowness: Duration) -> Pier {
    pier_at(slowness, TempDir::new().unwrap())
}

fn pier_at(slowness: Duration, home: TempDir) -> Pier {
    let project = TempDir::new().unwrap();
    let log = Log::default();
    let weather = Arc::<Weather>::default();
    let machine = Arc::new(Harbor {
        log: Arc::clone(&log),
        slowness,
        weather: Arc::clone(&weather),
    });
    let toolbox = Toolbox::on(EventBus::new(4_096), home.path(), machine);
    let session = SessionId::new();
    toolbox.works_in(session, project.path());
    Pier {
        toolbox,
        session,
        log,
        weather,
        project,
        home,
    }
}

impl Pier {
    pub fn again(self) -> Pier {
        pier_at(Duration::ZERO, self.home)
    }

    pub fn ask(&self, tool: &str, arguments: Value) -> Reply {
        self.toolbox.answer_now(&Asked {
            session: self.session,
            tool: tool.to_owned(),
            arguments,
            tool_use: None,
        })
    }

    pub fn told(&self, tool: &str, arguments: Value) -> String {
        let reply = self.ask(tool, arguments);
        assert!(!reply.failed, "{tool}: {}", reply.text);
        reply.text
    }

    pub fn refused(&self, tool: &str, arguments: Value) -> String {
        let reply = self.ask(tool, arguments);
        assert!(reply.failed, "{tool}: {}", reply.text);
        reply.text
    }

    pub fn reference(&self, name: &str) -> String {
        let outline = self.told("get_accessibility_tree", serde_json::json!({}));
        let line = outline
            .lines()
            .find(|line| line.contains(&format!("{name:?}")));
        let line = line.unwrap_or_else(|| panic!("no {name} in\n{outline}"));
        let from = line.rfind('[').unwrap() + 1;
        line[from..line.len() - 1].to_owned()
    }

    pub fn file(&self, name: &str) -> PathBuf {
        self.project
            .path()
            .join(format!(".ade/scenarios/{name}.toml"))
    }

    pub fn notes(&self, phone: &str) -> Vec<String> {
        let log = self.log.lock().unwrap();
        log.iter()
            .filter_map(|line| line.strip_prefix(&format!("{phone} ")))
            .map(str::to_owned)
            .collect()
    }

    pub fn until_over(&self, run: &str) -> String {
        let gives_up = Instant::now() + Duration::from_secs(30);
        loop {
            let text = self.told("scenario_result", serde_json::json!({ "run": run }));
            if !text.contains(" is running, ") {
                return text;
            }
            assert!(Instant::now() < gives_up, "{text}");
            std::thread::sleep(Duration::from_millis(10));
        }
    }
}

pub fn run_in(text: &str) -> String {
    let (_, rest) = text.split_once("Started run ").unwrap();
    rest.split_whitespace().next().unwrap().to_owned()
}
