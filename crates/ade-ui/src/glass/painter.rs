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
pub(super) type Drawn = (u64, Arc<Picture>, Painted);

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
                let planned = planned(engine, plans, wanted);
                on_the_gpu(engine, plans, planned)
            }
            Painter::Plain => wanted
                .iter()
                .filter_map(|(id, picture, size)| match plain::drawn(picture, *size) {
                    Ok(image) => Some((*id, Arc::clone(picture), Painted::Image(image))),
                    Err(error) => {
                        tracing::debug!(%error, "a picture was not drawn");
                        None
                    }
                })
                .collect(),
        }
    }
}

#[cfg(target_os = "macos")]
fn planned(
    engine: &Engine,
    plans: &mut std::collections::HashMap<u64, Plan>,
    wanted: &[Wanted],
) -> Vec<(u64, Arc<Picture>, Buffer)> {
    let mut ready = Vec::new();
    for (id, picture, size) in wanted {
        match engine.plan(plans.remove(id), picture, *size) {
            Ok(plan) => {
                if let Some(buffer) = plan.buffer() {
                    ready.push((*id, Arc::clone(picture), buffer));
                }
                plans.insert(*id, plan);
            }
            Err(error) => tracing::warn!(%error, "a live screen cannot be scaled"),
        }
    }
    ready
}

#[cfg(target_os = "macos")]
fn on_the_gpu(
    engine: &Engine,
    plans: &std::collections::HashMap<u64, Plan>,
    ready: Vec<(u64, Arc<Picture>, Buffer)>,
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
    if jobs.is_empty() {
        return Vec::new();
    }
    if let Err(error) = engine.draw(&jobs) {
        tracing::warn!(%error, "the live screens were not drawn");
        return Vec::new();
    }
    drop(jobs);
    ready
        .into_iter()
        .map(|(id, picture, buffer)| (id, picture, Painted::Buffer(buffer)))
        .collect()
}
