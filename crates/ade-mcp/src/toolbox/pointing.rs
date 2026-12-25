use ade_devices::Sketch;

use super::ScreenView;

impl ScreenView {
    pub fn sketch(&self) -> Result<Sketch, String> {
        let sketch = self.screen.device().sketch();
        let sketch = sketch.map_err(|error| error.to_string())?;
        Ok(sketch.without(&self.screen.secrets()))
    }
}
