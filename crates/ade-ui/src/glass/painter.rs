use std::sync::Arc;

use ade_devices::live::Picture;

use super::plain;
use super::{Painted, Way};
#[cfg(target_os = "macos")]
use super::{
    buffer::Buffer,
    metal::{Engine, Job, Plan},
};

pub(super) type Wanted = (u64, Arc<Picture>, (u32, u32));
pub(super) type Drawn = (u64, Arc<Picture>, Stroke);

pub(super) enum Stroke {
    Painted(Painted),
    Starved,
    Failed(String),
}

pub(super) enum Painter {
    #[cfg(target_os = "macos")]
    Metal {
        engine: Engine,
        plans: std::collections::HashMap<u64, Plan>,
    },
    Plain,
}

impl Painter {
    pub(super) fn of(way: Way) -> Self {
        match way {
            Way::Plain => Painter::Plain,
            #[cfg(not(target_os = "macos"))]
            Way::Best => Painter::Plain,
            #[cfg(target_os = "macos")]
            Way::Best => match Engine::new() {
                Ok(engine) => Painter::Metal {
                    engine,
                    plans: std::collections::HashMap::new(),
                },
                Err(error) => {
                    tracing::warn!(%error, "live screens are drawn without Metal");
                    Painter::Plain
                }
            },
        }
    }

    pub(super) fn forget(&mut self, id: u64) {
        match self {
            #[cfg(target_os = "macos")]
            Painter::Metal { plans, .. } => {
                plans.remove(&id);
            }
            Painter::Plain => {
                let _ = id;
            }
        }
    }

    pub(super) fn paint(&mut self, wanted: &[Wanted]) -> Vec<Drawn> {
        match self {
            #[cfg(target_os = "macos")]
            Painter::Metal { engine, plans } => {
                let mut strokes = Vec::new();
                let ready = planned(engine, plans, wanted, &mut strokes);
                strokes.extend(on_the_gpu(engine, plans, ready));
                strokes
            }
            Painter::Plain => wanted
                .iter()
                .map(|(id, picture, size)| {
                    let stroke = match plain::drawn(picture, *size) {
                        Ok(image) => Stroke::Painted(Painted::Image(image)),
                        Err(error) => Stroke::Failed(error.to_string()),
                    };
                    (*id, Arc::clone(picture), stroke)
                })
                .collect(),
        }
    }
}

#[cfg(target_os = "macos")]
type Ready = (u64, Arc<Picture>, Buffer);

#[cfg(target_os = "macos")]
fn planned(
    engine: &Engine,
    plans: &mut std::collections::HashMap<u64, Plan>,
    wanted: &[Wanted],
    strokes: &mut Vec<Drawn>,
) -> Vec<Ready> {
    let mut ready = Vec::new();
    for (id, picture, size) in wanted {
        match engine.plan(plans.remove(id), picture, *size) {
            Ok(plan) => {
                match plan.buffer() {
                    Some(buffer) => ready.push((*id, Arc::clone(picture), buffer)),
                    None => strokes.push((*id, Arc::clone(picture), Stroke::Starved)),
                }
                plans.insert(*id, plan);
            }
            Err(error) => {
                let stroke = Stroke::Failed(error.to_string());
                strokes.push((*id, Arc::clone(picture), stroke));
            }
        }
    }
    ready
}

#[cfg(target_os = "macos")]
fn on_the_gpu(
    engine: &Engine,
    plans: &std::collections::HashMap<u64, Plan>,
    ready: Vec<Ready>,
) -> Vec<Drawn> {
    let jobs: Vec<Job<'_>> = ready
        .iter()
        .filter_map(|(id, picture, buffer)| {
            Some(Job {
                picture,
                plan: plans.get(id)?,
                into: buffer.clone(),
            })
        })
        .collect();
    let drawn = engine.draw(&jobs);
    drop(jobs);
    ready
        .into_iter()
        .zip(drawn)
        .map(|((id, picture, buffer), drawn)| {
            let stroke = match drawn {
                Ok(()) => Stroke::Painted(Painted::Buffer(buffer)),
                Err(why) => Stroke::Failed(why),
            };
            (id, picture, stroke)
        })
        .collect()
}
