use ade_devices::web::{self, WebDevice};
use ade_devices::{Device, DeviceError};

pub const WEB: &str = "web";

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Listed {
    pub id: String,
    pub about: String,
    pub ready: bool,
}

impl Listed {
    pub fn ready(id: impl Into<String>, about: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            about: about.into(),
            ready: true,
        }
    }

    pub fn missing(id: impl Into<String>, about: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            about: about.into(),
            ready: false,
        }
    }

    pub fn line(&self) -> String {
        let mark = if self.ready { "ready" } else { "not available" };
        format!("{} ({mark}): {}", self.id, self.about)
    }
}

pub trait Machine: Send + Sync + 'static {
    fn list(&self) -> Vec<Listed>;

    fn start(&self, device: &str) -> Result<Box<dyn Device>, DeviceError>;
}

#[derive(Clone, Copy, Debug, Default)]
pub struct ThisMac;

impl Machine for ThisMac {
    fn list(&self) -> Vec<Listed> {
        vec![match web::locate() {
            Ok(_) => Listed::ready(WEB, "a headless browser page, opened with open_app"),
            Err(error) => Listed::missing(WEB, error.to_string()),
        }]
    }

    fn start(&self, device: &str) -> Result<Box<dyn Device>, DeviceError> {
        match device.trim() {
            "" | WEB => Ok(Box::new(WebDevice::start()?)),
            other => Err(DeviceError::Refused(format!(
                "There is no device {other}. See list_devices."
            ))),
        }
    }
}
