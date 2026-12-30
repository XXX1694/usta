use std::path::PathBuf;

use ade_core::{SessionId, Surface};
use gpui_kit::App;

use super::Cockpit;
use super::wired::is_an_iphone;
use crate::terminals::RUN_TAB;

const ANDROID: &str = "android";
const THE_APP: &str = "app";

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LogSource {
    Phone {
        serial: String,
        app: String,
    },
    Console {
        app: String,
        bundle: Option<String>,
        iphone: Option<String>,
    },
}

impl LogSource {
    pub fn app(&self) -> &str {
        match self {
            LogSource::Phone { app, .. } | LogSource::Console { app, .. } => app,
        }
    }
}

impl Cockpit {
    pub fn log_source(
        &self,
        session: SessionId,
        surface: Option<Surface>,
        cx: &App,
    ) -> Option<LogSource> {
        match surface? {
            Surface::Android => self.log_of_an_android(session, cx),
            Surface::IosSim => self.log_of_a_console(session, cx),
            Surface::Web | Surface::Runtime => None,
        }
    }

    fn log_of_an_android(&self, session: SessionId, cx: &App) -> Option<LogSource> {
        let screens = self.viewport(session)?.screens();
        let mut on_screen = screens.iter().filter(|it| it.platform() == ANDROID);
        let chosen = self.chosen_device(session, cx);
        let chosen = chosen.and_then(|on| on.device.split_once(':'));
        let chosen = chosen.filter(|(family, _)| *family == ANDROID);
        let serial = on_screen.next().map(|screen| screen.label().to_owned());
        let serial = serial.or_else(|| chosen.map(|(_, serial)| serial.to_owned()))?;
        let apps = &self.setup_of(session)?.suggestion.apps;
        let app = apps.android.as_ref()?.package.clone()?;
        Some(LogSource::Phone { serial, app })
    }

    fn log_of_a_console(&self, session: SessionId, cx: &App) -> Option<LogSource> {
        self.terminals.read(cx).named(session, RUN_TAB)?;
        let on = self.chosen_device(session, cx);
        let iphone = on.filter(|on| is_an_iphone(on));
        let iphone = iphone.and_then(|on| on.device.split_once(':'));
        let apple = self.setup_of(session)?.suggestion.apps.apple.as_ref();
        Some(LogSource::Console {
            app: apple.map_or(THE_APP, |app| app.name()).to_owned(),
            bundle: apple.and_then(|app| app.bundle.clone()),
            iphone: iphone.map(|(_, udid)| udid.to_owned()),
        })
    }

    pub(crate) fn folder_of_crashes(&self, session: SessionId) -> Option<PathBuf> {
        let toolbox = self.devices.toolbox.as_ref()?;
        Some(toolbox.folder_of_crashes(session))
    }
}
