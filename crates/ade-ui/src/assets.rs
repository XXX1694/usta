use std::borrow::Cow;

use anyhow::Result;
use gpui_kit::assets::AllAssets;
use gpui_kit::{App, AssetSource, SharedString};

const FONTS: [&[u8]; 4] = [
    include_bytes!("../assets/fonts/JetBrainsMono-Regular.ttf"),
    include_bytes!("../assets/fonts/JetBrainsMono-Medium.ttf"),
    include_bytes!("../assets/fonts/JetBrainsMono-Bold.ttf"),
    include_bytes!("../assets/fonts/JetBrainsMono-Italic.ttf"),
];

const KIT_STROKE: &str = "stroke-width=\"2\"";
const FINE_STROKE: &str = "stroke-width=\"1.6\"";

const OF_THE_DEMO: [(&str, &[u8]); 2] = [
    (
        "demo/variant-1.svg",
        include_bytes!("../assets/demo/variant-1.svg"),
    ),
    (
        "demo/variant-2.svg",
        include_bytes!("../assets/demo/variant-2.svg"),
    ),
];

pub struct FineIcons;

impl AssetSource for FineIcons {
    fn load(&self, path: &str) -> Result<Option<Cow<'static, [u8]>>> {
        if let Some((_, bytes)) = OF_THE_DEMO.iter().find(|(name, _)| *name == path) {
            return Ok(Some(Cow::Borrowed(bytes)));
        }
        let Some(bytes) = AllAssets.load(path)? else {
            return Ok(None);
        };
        Ok(Some(match std::str::from_utf8(&bytes) {
            Ok(drawn) if drawn.contains(KIT_STROKE) => {
                Cow::Owned(drawn.replace(KIT_STROKE, FINE_STROKE).into_bytes())
            }
            _ => bytes,
        }))
    }

    fn list(&self, path: &str) -> Result<Vec<SharedString>> {
        AllAssets.list(path)
    }
}

pub fn register_fonts(cx: &App) -> Result<()> {
    cx.text_system()
        .add_fonts(FONTS.iter().map(|font| Cow::Borrowed(*font)).collect())
}
