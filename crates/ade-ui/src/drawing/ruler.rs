use std::sync::Arc;

use ade_draw::{Face, Ruler};
use gpui_kit::component::ActiveTheme;
use gpui_kit::{
    App, Font, FontWeight, SharedString, TextRun, TextSystem, WindowTextSystem, font, px,
    transparent_black,
};

use crate::tokens::tabular_figures;

#[derive(Clone)]
pub(super) struct Faces {
    ui: SharedString,
    mono: SharedString,
}

impl Faces {
    pub(super) fn of(cx: &App) -> Self {
        let theme = cx.theme();
        Self {
            ui: theme.font_family.clone(),
            mono: theme.mono_font_family.clone(),
        }
    }

    pub(super) fn font(&self, face: Face) -> Font {
        let mut font = font(if face == Face::Code {
            self.mono.clone()
        } else {
            self.ui.clone()
        });
        if face == Face::Name {
            font.weight = FontWeight::MEDIUM;
        }
        if face == Face::Figure {
            font.features = tabular_figures();
        }
        font
    }
}

pub(super) struct Measured {
    system: WindowTextSystem,
    faces: Faces,
}

impl Measured {
    pub(super) fn with(system: Arc<TextSystem>, faces: Faces) -> Self {
        Self {
            system: WindowTextSystem::new(system),
            faces,
        }
    }
}

impl Ruler for Measured {
    fn width(&self, text: &str, face: Face) -> f32 {
        if text.is_empty() {
            return 0.0;
        }
        let run = TextRun {
            len: text.len(),
            font: self.faces.font(face),
            color: transparent_black(),
            background_color: None,
            underline: None,
            strikethrough: None,
        };
        let text = SharedString::from(text.to_owned());
        let line = self.system.layout_line(text, px(face.size()), &[run], None);
        line.width.into()
    }
}
