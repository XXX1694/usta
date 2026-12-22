use std::sync::OnceLock;

use super::shape::Shape;

#[derive(Default)]
pub(crate) struct Likeness {
    model: OnceLock<String>,
    shape: OnceLock<Shape>,
}

impl Likeness {
    pub(crate) fn is(&self, model: &str, shape: Option<Shape>) {
        if !model.is_empty() {
            let _ = self.model.set(model.to_owned());
        }
        if let Some(shape) = shape {
            let _ = self.shape.set(shape);
        }
    }

    pub(super) fn model(&self) -> &str {
        self.model.get().map_or("", String::as_str)
    }

    pub(super) fn shape(&self) -> Option<&Shape> {
        self.shape.get()
    }
}
