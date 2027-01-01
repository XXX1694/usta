use std::path::Path;
use std::sync::Arc;

use ade_bridge::{Card, Stands, Tools as _};
use ade_core::{AgentKind, EventBus, Project, ProjectId, SessionId, Surface};
use ade_devices::phones::Lookout;
use ade_devices::phones::{Make, Phone, Roll, Snag, Way};
use ade_devices::{Device, DeviceError, Program};
use ade_mcp::{Asked, AtHand, Listed, Machine, ThisMac, Toolbox};
use ade_project::Run;
use ade_ui::cockpit::{Choices, Cockpit, PanelTab, RunState};
use ade_ui::terminals::RUN_TAB;
use ade_ui::{Shell, shortcuts};
use gpui_kit::{Entity, TestAppContext, VisualTestContext};
use tempfile::TempDir;

use crate::support::device::{Notes, TwoPhones};
use crate::support::{cockpit, frame, open, use_plain_shell, wait_until};

pub const ANDROID: &str = "android:R58N12ABCDE";
pub const IPHONE: &str = "ios:00008120-000A1C2E3F40001E";
pub const OTHER_IPHONE: &str = "ios:00008120-000B2D3F4A51002F";
pub const RUNS: &str = "./flutter run";
pub const FLUTTER: &str = "stty -icanon -echo\necho \"asked $*\"\n\
    echo 'flutter: cart opened'\n\
    echo '[ERROR:flutter/runtime/dart_vm.cc(40)] Unhandled Exception: Bad state: no cart'\n\
    echo '#0      Cart.pay (package:shop/cart.dart:31:5)'\n\
    echo 'flutter: still here'\n\
    while key=$(dd bs=1 count=1 2>/dev/null); [ -n \"$key\" ]; do echo \"pressed $key\"; done\n";
pub const NOT_SIGNED: &str = "echo 'Error: Signing for \"Runner\" requires a development team. Select \
                          a development team in the Signing & Capabilities editor.'\nexit 1\n";

const XCRUN: &str = "for last in \"$@\"; do :; done\ncp \"$1/iphones\" \"$last\"\n";
const HELPER: &str = "while letter=$(dd bs=1 count=1 2>/dev/null); [ -n \"$letter\" ]; do\n\
    [ \"$letter\" = p ] || cat \"$1/shot\"\ndone\n";

fn pretended(folder: &Path, name: &str, text: &str) -> Program {
    written_in(folder, name, text);
    let script = folder.join(name).to_string_lossy().into_owned();
    let folder = folder.to_string_lossy().into_owned();
    Program::at("/bin/sh").with(&[&script, &folder])
}

pub struct Desk {
    pub home: TempDir,
    pub folder: TempDir,
    pub shell: Entity<Shell>,
    pub cockpit: Entity<Cockpit>,
    pub session: SessionId,
    pub notes: Notes,
    toolbox: Toolbox,
}

struct Harbor {
    screens: TwoPhones,
    phones: ThisMac,
}

impl Machine for Harbor {
    fn list(&self) -> Vec<Listed> {
        self.screens.list()
    }

    fn start(&self, device: &str) -> Result<Box<dyn Device>, DeviceError> {
        self.screens.start(device)
    }

    fn start_for(
        &self,
        whose: Option<SessionId>,
        device: &str,
    ) -> Result<Box<dyn Device>, DeviceError> {
        match device == IPHONE || device == OTHER_IPHONE {
            true => self.phones.start_for(whose, device),
            false => self.screens.start(device),
        }
    }

    fn lets_in(&self, session: SessionId, phone: &str) {
        self.phones.lets_in(session, phone);
    }

    fn shuts_out(&self, session: SessionId, phone: &str) {
        self.phones.shuts_out(session, phone);
    }

    fn at_hand(&self, whose: SessionId, phone: Option<&str>) -> Result<AtHand, DeviceError> {
        self.phones.at_hand(whose, phone)
    }
}

fn phone(make: Make, serial: &str, name: &str, way: Way, snag: Option<Snag>) -> Phone {
    Phone {
        make,
        serial: serial.to_owned(),
        name: name.to_owned(),
        system: String::new(),
        way,
        snag,
    }
}

pub fn roll() -> Roll {
    let android =
        |serial: &str, name: &str, way, snag| phone(Make::Android, serial, name, way, snag);
    let iphone = |serial: &str, name: &str, way, snag| phone(Make::Iphone, serial, name, way, snag);
    Roll {
        phones: vec![
            android("R58N12ABCDE", "SM G973F", Way::Cable, None),
            android("192.168.1.20:5555", "Pixel 7", Way::Wifi, None),
            android(
                "0a388e93",
                "0a388e93",
                Way::Cable,
                Some(Snag::AllowDebugging),
            ),
            android("ZX1G22", "ZX1G22", Way::Cable, Some(Snag::Offline)),
            iphone("00008120-000A1C2E3F40001E", "Test phone", Way::Cable, None),
            iphone("00008101-1", "iPhone 12", Way::Cable, Some(Snag::Trust)),
            iphone(
                "00008130-2",
                "iPhone 15",
                Way::Cable,
                Some(Snag::DeveloperMode),
            ),
            iphone("00008030-3", "iPhone 11", Way::Away, Some(Snag::Away)),
        ],
        lacks: Vec::new(),
    }
}

pub fn written_in(folder: &Path, file: &str, text: &str) {
    let path = folder.join(file);
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, text).unwrap();
}

pub fn desk<'a>(flutter: &str, cx: &'a mut TestAppContext) -> (Desk, &'a mut VisualTestContext) {
    use std::os::unix::fs::PermissionsExt;

    let (shell, cx) = open(cx, None);
    use_plain_shell(&shell, cx);
    let (home, folder) = (TempDir::new().unwrap(), TempDir::new().unwrap());
    let root = folder.path();
    let pubspec = "name: shop\ndependencies:\n  flutter:\n    sdk: flutter\n";
    written_in(root, "pubspec.yaml", pubspec);
    written_in(root, "ios/Runner.xcodeproj/project.pbxproj", "");
    written_in(
        root,
        "android/app/src/main/AndroidManifest.xml",
        "<manifest/>",
    );
    written_in(root, "flutter", &format!("#!/bin/sh\n{flutter}"));
    let executable = std::fs::Permissions::from_mode(0o755);
    std::fs::set_permissions(root.join("flutter"), executable).unwrap();
    let notes = Notes::default();
    notes.show_a_phone_screen();
    let xcrun = pretended(home.path(), "xcrun", XCRUN);
    let lookout = Lookout::with(None, Some(xcrun));
    let lookout = lookout.screened_by(pretended(home.path(), "helper", HELPER));
    let machine = Arc::new(Harbor {
        screens: TwoPhones {
            notes: notes.clone(),
        },
        phones: ThisMac::default().seeing_phones_by(lookout),
    });
    let toolbox = Toolbox::on(EventBus::new(256), home.path(), machine);
    let cockpit = cockpit(&shell, cx);
    let (project, session) = cx.update(|window, cx| {
        shortcuts::bind_keys(cx);
        shortcuts::bind(&shell, window, cx);
        cockpit.update(cx, |cockpit, cx| {
            cockpit.use_home(home.path().to_path_buf(), cx);
            cockpit.use_tools(toolbox.clone(), None, cx);
            let surfaces = [Surface::IosSim, Surface::Android];
            let shop = Project::new("shop", root).with_surfaces(surfaces);
            let project = cockpit.register_project(shop, cx);
            let choices = Choices::default().of(AgentKind::Shell);
            let session = cockpit.start_session(project, choices, window, cx);
            toolbox.works_in(session.unwrap(), root);
            cockpit.show_panel(PanelTab::Preview, cx);
            cockpit.show_surface(Surface::Android, cx);
            cockpit.use_phones(roll(), cx);
            (project, session.unwrap())
        })
    });
    let desk = Desk {
        home,
        folder,
        shell,
        cockpit,
        session,
        notes,
        toolbox,
    };
    let run = Run {
        dev: Some(RUNS.to_owned()),
        ..Run::default()
    };
    wait_until(cx, "the project to be read", |cx| {
        desk.cockpit
            .read_with(cx, |cockpit, _| cockpit.is_flutter(session))
    });
    desk.cockpit.update(cx, |cockpit, cx| {
        cockpit.save_run(project, run.clone(), cx);
        cockpit.approve_run(project, run, cx);
    });
    wait_until(cx, "the command to be approved", |cx| {
        desk.state(cx) == RunState::Idle(RUNS.to_owned())
    });
    (desk, cx)
}

impl Desk {
    fn beside<T: Send + 'static>(
        &self,
        ask: impl FnOnce(Toolbox) -> T + Send + 'static,
        cx: &mut VisualTestContext,
    ) -> T {
        let toolbox = self.toolbox.clone();
        let asking = std::thread::spawn(move || ask(toolbox));
        wait_until(cx, "the answer to the agent", |_| asking.is_finished());
        asking.join().unwrap()
    }

    pub fn agent_asks(&self, tool: &'static str, cx: &mut VisualTestContext) -> String {
        let session = self.session;
        let asks = move |toolbox: Toolbox| {
            let asked = Asked {
                session,
                tool: tool.to_owned(),
                arguments: serde_json::json!({}),
                tool_use: None,
            };
            toolbox.answer_now(&asked).text
        };
        self.beside(asks, cx)
    }

    pub fn agent_shows(&self, tool: &'static str, cx: &mut VisualTestContext) -> String {
        let session = self.session;
        let shows = move |toolbox: Toolbox| {
            let shown = toolbox.plan_of(session, tool, &serde_json::json!({}));
            shown.unwrap()
        };
        self.beside(shows, cx)
    }

    pub fn person_agrees(&self, tool: &str, plan: &str, cx: &mut VisualTestContext) {
        let mut card = Card {
            session: self.session,
            tool: tool.to_owned(),
            plan: plan.to_owned(),
            tool_use: None,
            stands: Stands::Shown,
        };
        let agrees = move |toolbox: Toolbox| {
            let is_shown = toolbox.stands(&card);
            card.stands = Stands::Allowed;
            is_shown && toolbox.stands(&card)
        };
        assert!(self.beside(agrees, cx), "the toolbox knows no such card");
    }

    pub fn state(&self, cx: &mut VisualTestContext) -> RunState {
        self.cockpit
            .read_with(cx, |cockpit, cx| cockpit.run_state(self.session, cx))
    }

    pub fn chooses(&self, device: Option<(&str, &str)>, cx: &mut VisualTestContext) {
        let device = device.map(|(device, name)| (device.to_owned(), name.to_owned()));
        cx.update(|window, cx| {
            self.cockpit.update(cx, |cockpit, cx| {
                cockpit.choose_device(self.session, device, window, cx);
            });
        });
        frame(cx);
    }

    pub fn shows(&self, surface: Surface, cx: &mut VisualTestContext) {
        self.cockpit
            .update(cx, |cockpit, cx| cockpit.show_surface(surface, cx));
        frame(cx);
    }

    pub fn printed(&self, cx: &mut VisualTestContext) -> String {
        self.printed_in(self.session, cx)
    }

    pub fn printed_in(&self, session: SessionId, cx: &mut VisualTestContext) -> String {
        self.cockpit.read_with(cx, |cockpit, cx| {
            let terminals = cockpit.terminals().read(cx);
            let tab = terminals.named(session, RUN_TAB);
            let text = tab.and_then(|tab| tab.view.read(cx).whole_text());
            text.unwrap_or_default()
        })
    }

    pub fn project(&self, cx: &mut VisualTestContext) -> ProjectId {
        self.cockpit.read_with(cx, |cockpit, _| {
            let session = cockpit.state().session(self.session);
            session.unwrap().project_id.unwrap()
        })
    }

    pub fn is_run_by(&self, line: &str, cx: &mut VisualTestContext) {
        let project = self.project(cx);
        let run = Run {
            dev: Some(line.to_owned()),
            ..Run::default()
        };
        self.cockpit
            .update(cx, |cockpit, cx| cockpit.save_run(project, run, cx));
        wait_until(cx, "the other command", |cx| {
            self.state(cx) == RunState::Idle(line.to_owned())
        });
    }

    pub fn runs(&self, cx: &mut VisualTestContext) {
        cx.update(|window, cx| {
            self.cockpit
                .update(cx, |cockpit, cx| cockpit.run_dev(self.session, window, cx))
        });
        frame(cx);
    }

    pub fn chosen(&self, cx: &mut VisualTestContext) -> Option<String> {
        self.cockpit.read_with(cx, |cockpit, cx| {
            let chosen = cockpit.chosen_device(self.session, cx);
            chosen.map(|on| on.device.clone())
        })
    }
}
