use ade_lsp::{Standing, Weight};
use gpui_kit::App;
use gpui_kit::component::input::{EditorState, RopeExt as _};

use super::page::CodePage;
use super::page::leaving::page;
use super::vim;
use crate::closed::Part;
use crate::cockpit::CenterView;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Place {
    pub line: usize,
    pub letter: usize,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Speaks {
    Reading,
    Ready,
    Resting,
    Silent,
    Fallen,
    Missing,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Speaker {
    pub name: &'static str,
    pub speaks: Speaks,
    pub errors: usize,
    pub first: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Facts {
    pub place: Option<Place>,
    pub speaker: Option<Speaker>,
    pub mode: Option<String>,
}

impl From<&Standing> for Speaks {
    fn from(standing: &Standing) -> Self {
        match standing {
            Standing::Starting | Standing::Reading => Speaks::Reading,
            Standing::Ready => Speaks::Ready,
            Standing::Resting => Speaks::Resting,
            Standing::Silent => Speaks::Silent,
            Standing::Fallen { .. } => Speaks::Fallen,
            Standing::Missing { .. } => Speaks::Missing,
        }
    }
}

fn place_in(field: &EditorState) -> Place {
    let (text, cursor) = (field.text(), field.cursor());
    let line = text.offset_to_point(cursor).row;
    let before = text.slice(text.line_start_offset(line)..cursor);
    Place {
        line: line + 1,
        letter: before.chars().count() + 1,
    }
}

impl CodePage {
    fn facts(&self, cx: &App) -> Facts {
        let Some(front) = self.front().map(|front| front.read(cx)) else {
            return Facts::default();
        };
        let path = front.path();
        let name = self.tongues().program_of(path);
        let standing = self.tongues().standing(path);
        let mut mistakes = front.mistakes().iter();
        Facts {
            mode: vim::told_mode(self),
            place: front.field().map(|field| place_in(field.read(cx))),
            speaker: name.zip(standing).map(|(name, standing)| Speaker {
                name,
                speaks: standing.into(),
                errors: front.count_of(Weight::Error),
                first: mistakes
                    .find(|mistake| mistake.weight == Weight::Error)
                    .and_then(|mistake| mistake.words.lines().next().map(str::to_owned)),
            }),
        }
    }
}

pub fn facts(cx: &App) -> Facts {
    let page = page(cx).filter(|_| Part::Code.is_open());
    let page = page.map(|page| page.read(cx));
    let page = page.filter(|page| page.cockpit.read(cx).view() == CenterView::Code);
    page.map(|page| page.facts(cx)).unwrap_or_default()
}
