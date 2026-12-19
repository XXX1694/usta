use anyhow::{Result, bail};

pub const USAGE: &str = "usage: ade-ui [--smoke]";

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Launch {
    pub smoke: bool,
}

impl Launch {
    pub fn from_args(args: impl IntoIterator<Item = String>) -> Result<Self> {
        let mut launch = Self::default();
        for arg in args {
            match arg.as_str() {
                "--smoke" => launch.smoke = true,
                other => bail!("unknown argument `{other}`\n{USAGE}"),
            }
        }
        Ok(launch)
    }
}
