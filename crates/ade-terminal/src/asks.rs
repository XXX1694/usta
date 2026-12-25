use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use alacritty_terminal::event::{Event, EventListener};

use crate::color::Palette;
use crate::grid_size::GridSize;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Asks {
    Answer(Vec<u8>),
    Title(Option<String>),
    Copy(String),
    Bell,
}

#[derive(Clone, Default)]
pub(crate) struct Listener(Arc<Mutex<Vec<Event>>>);

impl Listener {
    fn heard(&self) -> MutexGuard<'_, Vec<Event>> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }

    pub(crate) fn forgets(&self) {
        self.heard().clear();
    }

    pub(crate) fn asks(&self, palette: &Palette, size: GridSize) -> Vec<Asks> {
        let heard = std::mem::take(&mut *self.heard());
        heard
            .into_iter()
            .filter_map(|event| match event {
                Event::Title(title) => Some(Asks::Title(Some(title))),
                Event::ResetTitle => Some(Asks::Title(None)),
                Event::Bell => Some(Asks::Bell),
                Event::ClipboardStore(_, text) => Some(Asks::Copy(text)),
                Event::PtyWrite(text) => Some(Asks::Answer(text.into_bytes())),
                Event::ColorRequest(index, format) => {
                    let color = palette.by_index(index);
                    Some(Asks::Answer(format(color.into()).into_bytes()))
                }
                Event::TextAreaSizeRequest(format) => {
                    Some(Asks::Answer(format(size.window()).into_bytes()))
                }
                _ => None,
            })
            .collect()
    }
}

impl EventListener for Listener {
    fn send_event(&self, event: Event) {
        self.heard().push(event);
    }
}
