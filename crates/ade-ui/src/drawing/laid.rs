use std::cell::Cell;
use std::collections::HashMap;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::sync::Arc;

use ade_draw::{Body, Drawing, Figure};
use gpui_kit::{App, AppContext as _, Global, Pixels, SharedString, Task, px};

use super::ruler::{Faces, Measured};
use crate::tokens::drawing::{
    GUESSED_CHART, GUESSED_MESSAGE, GUESSED_MOMENT, GUESSED_ROW, ROOM_STEP, ROOMS,
};

const KEPT: usize = 240;
const QUICK: usize = 14;

#[derive(Clone)]
pub(crate) struct Sheet {
    pub drawing: Arc<Drawing>,
    pub spoken: SharedString,
    mark: u64,
}

impl PartialEq for Sheet {
    fn eq(&self, other: &Self) -> bool {
        self.mark == other.mark
    }
}

impl Sheet {
    pub(crate) fn of(drawing: Drawing) -> Self {
        let mut hasher = DefaultHasher::new();
        serde_json::to_string(&drawing)
            .unwrap_or_default()
            .hash(&mut hasher);
        Self {
            mark: hasher.finish(),
            spoken: drawing.spoken().into(),
            drawing: Arc::new(drawing),
        }
    }

    pub(crate) fn read(value: &serde_json::Value) -> Option<Self> {
        match serde_json::from_value(value.clone()) {
            Ok(drawing) => Some(Self::of(drawing)),
            Err(error) => {
                tracing::warn!(%error, "a stored drawing could not be read");
                None
            }
        }
    }

    fn is_quick(&self) -> bool {
        match &self.drawing.body {
            Body::Diagram(diagram) => {
                diagram.nodes.len() + diagram.edges.len() + diagram.groups.len() <= QUICK
            }
            _ => true,
        }
    }

    pub(super) fn guess(&self, room: f32) -> Pixels {
        px(match &self.drawing.body {
            Body::Diagram(diagram) => {
                (diagram.nodes.len() as f32).sqrt() * GUESSED_ROW + GUESSED_ROW
            }
            Body::Sequence(sequence) => sequence.steps.len() as f32 * GUESSED_MESSAGE + GUESSED_ROW,
            Body::Timeline(timeline) => timeline.moments.len() as f32 * GUESSED_MOMENT,
            Body::Chart(_) => GUESSED_CHART,
            Body::Picture(picture) => picture.height * (room / picture.width).min(1.0),
        })
    }
}

#[derive(Default)]
struct Kept {
    figures: HashMap<(u64, u32), Arc<Figure>>,
    is_guessed: Cell<bool>,
}

impl Global for Kept {}

pub(super) fn guesses(cx: &App) {
    if let Some(kept) = cx.try_global::<Kept>() {
        kept.is_guessed.set(true);
    }
}

pub(crate) fn is_laid(cx: &App) -> bool {
    let kept = cx.try_global::<Kept>();
    !kept.is_some_and(|kept| kept.is_guessed.take())
}

pub(crate) fn room_for(measure: Pixels) -> f32 {
    let steps = (f32::from(measure) / ROOM_STEP).floor();
    (steps * ROOM_STEP).clamp(ROOMS.start, ROOMS.end)
}

pub(super) fn known(sheet: &Sheet, room: f32, cx: &App) -> Option<Arc<Figure>> {
    let kept = cx.try_global::<Kept>()?;
    kept.figures.get(&(sheet.mark, room.to_bits())).cloned()
}

fn keep(sheet: &Sheet, room: f32, figure: &Arc<Figure>, cx: &mut App) {
    let kept = cx.default_global::<Kept>();
    if kept.figures.len() >= KEPT {
        kept.figures.clear();
    }
    let key = (sheet.mark, room.to_bits());
    kept.figures.insert(key, Arc::clone(figure));
}

pub(super) enum Laying {
    Done(Arc<Figure>),
    Soon(Task<Arc<Figure>>),
}

pub(super) fn lay(sheet: &Sheet, room: f32, cx: &mut App) -> Laying {
    if let Some(figure) = known(sheet, room, cx) {
        return Laying::Done(figure);
    }
    let (system, faces) = (cx.text_system().clone(), Faces::of(cx));
    if sheet.is_quick() {
        let ruler = Measured::with(system, faces);
        let figure = Arc::new(sheet.drawing.figure(room, &ruler));
        keep(sheet, room, &figure, cx);
        return Laying::Done(figure);
    }
    cx.default_global::<Kept>();
    let own = sheet.clone();
    let laid = cx.background_spawn(async move {
        let ruler = Measured::with(system, faces);
        Arc::new(own.drawing.figure(room, &ruler))
    });
    let own = sheet.clone();
    Laying::Soon(cx.spawn(async move |cx| {
        let figure = laid.await;
        cx.update(|cx| keep(&own, room, &figure, cx));
        figure
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_drawing_is_laid_out_in_steps_of_the_width() {
        assert_eq!(room_for(px(600.)), 600.0);
        assert_eq!(room_for(px(599.)), 580.0);
        assert_eq!(room_for(px(368.)), 360.0);
        assert_eq!(room_for(px(1200.)), 600.0);
        assert_eq!(room_for(px(100.)), 320.0);
    }
}
