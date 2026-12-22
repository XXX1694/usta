mod axtree;
mod chrome;
mod inbox;
mod keys;
mod live;
mod settings;
mod wire;

use std::io::{Read, Write};
use std::path::Path;
use std::thread;
use std::time::{Duration, Instant};

use base64::Engine as _;
use base64::engine::general_purpose::STANDARD;
use serde_json::{Value, json};

pub use axtree::convert as convert_tree;
pub use chrome::{INSTALL_HINT, VIEWPORT, locate};

use crate::device::{Device, Key, Target};
use crate::error::DeviceError;
use crate::frame::Frame;
use crate::live::{Area, Live, Place};
use crate::loans::Loans;
use crate::setting::{Before, Setting};
use crate::tree::Node;
use chrome::Chrome;
use wire::Wire;

const DOMAINS: [&str; 6] = ["Page", "Runtime", "Network", "Log", "DOM", "Accessibility"];
const KEEP_FILES_OUT: (&str, &str) = ("Browser.setDownloadBehavior", "deny");
const LOAD_PATIENCE: Duration = Duration::from_secs(15);
const SETTLE: Duration = Duration::from_millis(120);
const GLANCE: Duration = Duration::from_millis(20);
const ONLY_WEB: &str = "The web preview opens http and https addresses only.";

pub struct WebDevice {
    wire: Wire,
    page: String,
    chrome: Option<Chrome>,
    live: Live,
    address: String,
    boxed: Option<(String, Area)>,
}

impl WebDevice {
    pub fn start() -> Result<Self, DeviceError> {
        Self::launch(&locate()?)
    }

    pub fn start_lending(loans: &Loans) -> Result<Self, DeviceError> {
        Self::launch_lending(&locate()?, loans)
    }

    pub fn launch(program: &Path) -> Result<Self, DeviceError> {
        Self::launch_lending(program, &Loans::default())
    }

    pub fn launch_lending(program: &Path, loans: &Loans) -> Result<Self, DeviceError> {
        let launched = chrome::launch(program, loans)?;
        let mut device = Self::over(launched.answers, launched.commands)?;
        device.chrome = Some(launched.chrome);
        Ok(device)
    }

    pub fn over(
        answers: impl Read + Send + 'static,
        commands: impl Write + Send + 'static,
    ) -> Result<Self, DeviceError> {
        let mut wire = Wire::over(answers, commands);
        wire.call(
            None,
            KEEP_FILES_OUT.0,
            json!({ "behavior": KEEP_FILES_OUT.1 }),
        )?;
        let target = wire.call(None, "Target.createTarget", json!({ "url": "about:blank" }))?;
        let attached = wire.call(
            None,
            "Target.attachToTarget",
            json!({ "targetId": target["targetId"], "flatten": true }),
        )?;
        let page = attached["sessionId"]
            .as_str()
            .ok_or_else(|| DeviceError::Protocol("no page session".to_owned()))?
            .to_owned();
        let mut device = Self {
            live: live::over(&wire, &page),
            wire,
            page,
            chrome: None,
            address: String::new(),
            boxed: None,
        };
        for domain in DOMAINS {
            device.ask(&format!("{domain}.enable"), json!({}))?;
        }
        let metrics = json!({
            "width": VIEWPORT.0,
            "height": VIEWPORT.1,
            "deviceScaleFactor": 1,
            "mobile": false,
        });
        device.ask("Emulation.setDeviceMetricsOverride", metrics)?;
        Ok(device)
    }

    pub fn address(&self) -> &str {
        &self.address
    }

    fn ask(&mut self, method: &str, params: Value) -> Result<Value, DeviceError> {
        let page = self.page.clone();
        self.wire.call(Some(&page), method, params)
    }

    fn dismiss_dialog(&mut self) {
        let page = self.page.clone();
        let _ = self.wire.answer_dialog(Some(&page));
    }

    fn wait_for_load(&mut self, loads_before: u64) {
        let deadline = Instant::now() + LOAD_PATIENCE;
        while Instant::now() < deadline {
            let inbox = self.wire.inbox();
            let asked = inbox.dialog.map(|dialog| dialog.leaving);
            if inbox.loads > loads_before || inbox.closed || inbox.crashed || asked == Some(false) {
                break;
            }
            drop(inbox);
            if asked == Some(true) {
                self.dismiss_dialog();
            }
            thread::sleep(GLANCE);
        }
        thread::sleep(SETTLE);
    }

    fn node_of(reference: &str) -> Result<i64, DeviceError> {
        reference
            .strip_prefix('e')
            .and_then(|id| id.parse().ok())
            .ok_or_else(|| DeviceError::NoSuchElement(reference.to_owned()))
    }

    fn centre_of(&mut self, reference: &str) -> Result<(f64, f64), DeviceError> {
        let node = json!({ "backendNodeId": Self::node_of(reference)? });
        self.ask("DOM.scrollIntoViewIfNeeded", node.clone())
            .map_err(|error| stale(error, reference))?;
        let model = self
            .ask("DOM.getBoxModel", node)
            .map_err(|_| DeviceError::NotOnScreen(reference.to_owned()))?;
        let corners: Vec<f64> = model["model"]["content"]
            .as_array()
            .map(|quad| quad.iter().filter_map(Value::as_f64).collect())
            .unwrap_or_default();
        if corners.len() != 8 {
            return Err(DeviceError::NotOnScreen(reference.to_owned()));
        }
        self.boxed = Some((reference.to_owned(), area_of(&corners)));
        let across = (corners[0] + corners[2] + corners[4] + corners[6]) / 4.0;
        let down = (corners[1] + corners[3] + corners[5] + corners[7]) / 4.0;
        Ok((across, down))
    }

    fn click(&mut self, across: f64, down: f64) -> Result<(), DeviceError> {
        for kind in ["mouseMoved", "mousePressed", "mouseReleased"] {
            let event = json!({
                "type": kind,
                "x": across,
                "y": down,
                "button": if kind == "mouseMoved" { "none" } else { "left" },
                "clickCount": if kind == "mouseMoved" { 0 } else { 1 },
            });
            self.ask("Input.dispatchMouseEvent", event)?;
        }
        Ok(())
    }

    fn asks(
        &mut self,
        asked: Option<Vec<(&str, Value)>>,
        name: &'static str,
    ) -> Result<(), DeviceError> {
        let asked = asked.ok_or(DeviceError::Unsupported(name))?;
        for (method, params) in asked {
            self.ask(method, params)?;
        }
        Ok(())
    }

    fn agent(&mut self) -> Result<String, DeviceError> {
        let version = self.wire.call(None, "Browser.getVersion", json!({}))?;
        Ok(version["userAgent"].as_str().unwrap_or_default().to_owned())
    }

    fn go_back(&mut self) -> Result<(), DeviceError> {
        let history = self.ask("Page.getNavigationHistory", json!({}))?;
        let current = history["currentIndex"].as_u64().unwrap_or_default();
        let earlier = current
            .checked_sub(1)
            .and_then(|index| history["entries"].get(usize::try_from(index).ok()?))
            .and_then(|entry| entry["id"].as_i64())
            .ok_or_else(|| DeviceError::Refused("There is no earlier page.".to_owned()))?;
        let loads = self.wire.inbox().loads;
        self.ask("Page.navigateToHistoryEntry", json!({ "entryId": earlier }))?;
        self.wait_for_load(loads);
        Ok(())
    }
}

fn area_of(corners: &[f64]) -> Area {
    let side = |from: usize, whole: u32| {
        let along = corners.iter().skip(from).step_by(2);
        let least = along.clone().copied().fold(f64::INFINITY, f64::min);
        let most = along.copied().fold(f64::NEG_INFINITY, f64::max);
        let whole = f64::from(whole);
        ((least / whole) as f32, ((most - least) / whole) as f32)
    };
    let ((left, width), (top, height)) = (side(0, VIEWPORT.0), side(1, VIEWPORT.1));
    Area {
        left,
        top,
        width,
        height,
    }
}

fn stale(error: DeviceError, reference: &str) -> DeviceError {
    match error {
        DeviceError::Protocol(_) => DeviceError::NoSuchElement(reference.to_owned()),
        other => other,
    }
}

pub fn web_address(target: &str) -> Result<String, DeviceError> {
    let target = target.trim();
    let lower = target.to_ascii_lowercase();
    if lower.starts_with("http://") || lower.starts_with("https://") {
        return Ok(target.to_owned());
    }
    let has_scheme = match target.split_once(':') {
        Some((before, after)) => {
            target.contains("://")
                || (before.chars().all(|letter| letter.is_ascii_alphabetic())
                    && !after.starts_with(|digit: char| digit.is_ascii_digit()))
        }
        None => false,
    };
    if has_scheme || target.is_empty() || target.contains(char::is_whitespace) {
        return Err(DeviceError::Refused(ONLY_WEB.to_owned()));
    }
    Ok(format!("http://{target}"))
}

impl Device for WebDevice {
    fn platform(&self) -> &'static str {
        "web"
    }

    fn label(&self) -> String {
        self.address.clone()
    }

    fn open(&mut self, target: &str) -> Result<(), DeviceError> {
        let address = web_address(target)?;
        self.dismiss_dialog();
        let loads = self.wire.inbox().loads;
        let answer = self.ask("Page.navigate", json!({ "url": address }))?;
        if let Some(problem) = answer["errorText"].as_str().filter(|text| !text.is_empty()) {
            return Err(DeviceError::Failed {
                program: format!("opening {address}"),
                detail: problem.to_owned(),
            });
        }
        self.address = address;
        self.wait_for_load(loads);
        Ok(())
    }

    fn tree(&mut self) -> Result<Node, DeviceError> {
        self.dismiss_dialog();
        let answer = self.ask("Accessibility.getFullAXTree", json!({}))?;
        let nodes = answer["nodes"].as_array().cloned().unwrap_or_default();
        Ok(axtree::convert(&nodes))
    }

    fn tap(&mut self, target: &Target) -> Result<(), DeviceError> {
        self.dismiss_dialog();
        let (across, down) = match target {
            Target::Element(reference) => self.centre_of(reference)?,
            Target::Point { x, y } => (f64::from(*x), f64::from(*y)),
        };
        self.click(across, down)?;
        thread::sleep(SETTLE);
        Ok(())
    }

    fn type_text(&mut self, text: &str, into: Option<&str>) -> Result<(), DeviceError> {
        self.dismiss_dialog();
        if let Some(reference) = into {
            let node = json!({ "backendNodeId": Self::node_of(reference)? });
            self.ask("DOM.focus", node)
                .map_err(|error| stale(error, reference))?;
        }
        self.ask("Input.insertText", json!({ "text": text }))?;
        Ok(())
    }

    fn key(&mut self, key: Key) -> Result<(), DeviceError> {
        self.dismiss_dialog();
        let Some(stroke) = keys::stroke(key) else {
            return match key {
                Key::Back => self.go_back(),
                _ => Err(DeviceError::Unsupported(key.name())),
            };
        };
        self.ask("Input.dispatchKeyEvent", stroke.down())?;
        self.ask("Input.dispatchKeyEvent", stroke.up())?;
        thread::sleep(SETTLE);
        Ok(())
    }

    fn swipe(&mut self, from: (i32, i32), to: (i32, i32)) -> Result<(), DeviceError> {
        self.dismiss_dialog();
        let wheel = json!({
            "type": "mouseWheel",
            "x": from.0,
            "y": from.1,
            "deltaX": from.0 - to.0,
            "deltaY": from.1 - to.1,
        });
        self.ask("Input.dispatchMouseEvent", wheel)?;
        thread::sleep(SETTLE);
        Ok(())
    }

    fn screenshot(&mut self) -> Result<Frame, DeviceError> {
        self.dismiss_dialog();
        let shot = self.ask("Page.captureScreenshot", json!({ "format": "png" }))?;
        decoded(&shot["data"]).map(Frame::png)
    }

    fn live(&self) -> Option<Live> {
        Some(self.live.clone())
    }

    fn place_of(&self, target: &Target) -> Option<Area> {
        match target {
            Target::Point { x, y } => Some(Area::spot(Place::new(
                *x as f32 / VIEWPORT.0 as f32,
                *y as f32 / VIEWPORT.1 as f32,
            ))),
            Target::Element(reference) => self
                .boxed
                .as_ref()
                .filter(|(boxed, _)| boxed == reference)
                .map(|(_, area)| *area),
        }
    }

    fn set(&mut self, setting: &Setting, _: &str) -> Result<Before, DeviceError> {
        let agent = self.agent()?;
        self.asks(settings::asked(setting, &agent), setting.name())?;
        Ok(Before::new(setting.name(), agent, ""))
    }

    fn put_back(&mut self, before: &Before) -> Result<(), DeviceError> {
        let asked = settings::asked_back(before.setting, &before.app);
        self.asks(asked, before.setting)
    }

    fn problems(&mut self) -> Vec<String> {
        self.wire.inbox().problems.drain(..).collect()
    }

    fn crashed(&mut self) -> bool {
        let inbox = self.wire.inbox();
        inbox.crashed || inbox.closed
    }

    fn stop(&mut self) -> Result<(), DeviceError> {
        let _ = self.wire.call(None, "Browser.close", json!({}));
        if let Some(mut chrome) = self.chrome.take() {
            chrome.see_out();
        }
        Ok(())
    }
}

fn decoded(data: &Value) -> Result<Vec<u8>, DeviceError> {
    let text = data
        .as_str()
        .ok_or_else(|| DeviceError::Parse("no image in the answer".to_owned()))?;
    bytes_in(text)
}

fn bytes_in(text: &str) -> Result<Vec<u8>, DeviceError> {
    STANDARD
        .decode(text)
        .map_err(|error| DeviceError::Parse(error.to_string()))
}
