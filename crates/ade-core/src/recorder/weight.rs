use std::io::{self, Write};

use serde::Serialize;

use crate::bus::BusEvent;

#[derive(Default)]
struct Scales(usize);

impl Write for Scales {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        self.0 += bytes.len();
        Ok(bytes.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

fn written<T: Serialize>(value: &T) -> usize {
    let mut scales = Scales::default();
    let _ = serde_json::to_writer(&mut scales, value);
    scales.0
}

pub(super) fn weight(event: &BusEvent) -> usize {
    match event {
        BusEvent::Trace(event) => written(&**event),
        BusEvent::Session(session) => written(&**session),
        BusEvent::Handoff(packet) => written(&**packet),
        BusEvent::Project(project) => written(&**project),
        BusEvent::Activity(item) => written(&**item),
        _ => 0,
    }
}
