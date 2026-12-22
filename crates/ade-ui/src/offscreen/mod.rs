use std::ffi::OsStr;

use anyhow::{Result, bail};

const ASKED: &str = "GPUI_KIT_DRIVER";
const ABLE: bool = cfg!(all(feature = "driver", debug_assertions));

pub fn check() -> Result<()> {
    allowed(std::env::var_os(ASKED).as_deref(), ABLE)
}

fn allowed(asked: Option<&OsStr>, able: bool) -> Result<()> {
    let asked = asked.is_some_and(|asked| !asked.is_empty());
    if asked && !able {
        bail!(
            "{ASKED} asks for a run without a window, but this build has no driver and would open \
             a real one. Build it with: cargo build -p ade-ui --features driver"
        );
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_build_without_the_driver_never_opens_a_window_for_a_script() {
        let stdin = OsStr::new("stdin");
        assert!(allowed(Some(stdin), false).is_err());
        assert!(allowed(Some(stdin), true).is_ok());
        assert!(allowed(Some(OsStr::new("")), false).is_ok());
        assert!(allowed(None, false).is_ok());
    }
}
