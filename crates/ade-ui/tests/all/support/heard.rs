use std::borrow::Cow;
use std::collections::BTreeSet;
use std::sync::{Arc, Mutex};

use anyhow::Result;
use gpui_kit::{
    Bounds, DevicePixels, Font, FontId, FontMetrics, FontRun, GlyphId, LineLayout, NoopTextSystem,
    Pixels, PlatformTextSystem, RenderGlyphParams, Size, TestAppContext, TestDispatcher,
    TextRenderingMode,
};

#[derive(Default)]
pub struct Heard(Mutex<BTreeSet<String>>);

impl Heard {
    pub fn context(self: &Arc<Self>) -> TestAppContext {
        TestAppContext::build_with_text_system(TestDispatcher::new(0), None, self.clone())
    }

    pub fn told(&self) -> Vec<String> {
        let told = std::mem::take(&mut *self.0.lock().unwrap());
        told.into_iter().collect()
    }
}

impl PlatformTextSystem for Heard {
    fn add_fonts(&self, fonts: Vec<Cow<'static, [u8]>>) -> Result<()> {
        NoopTextSystem.add_fonts(fonts)
    }

    fn all_font_names(&self) -> Vec<String> {
        NoopTextSystem.all_font_names()
    }

    fn font_id(&self, descriptor: &Font) -> Result<FontId> {
        NoopTextSystem.font_id(descriptor)
    }

    fn font_metrics(&self, font: FontId) -> FontMetrics {
        NoopTextSystem.font_metrics(font)
    }

    fn typographic_bounds(&self, font: FontId, glyph: GlyphId) -> Result<Bounds<f32>> {
        NoopTextSystem.typographic_bounds(font, glyph)
    }

    fn advance(&self, font: FontId, glyph: GlyphId) -> Result<Size<f32>> {
        NoopTextSystem.advance(font, glyph)
    }

    fn glyph_for_char(&self, font: FontId, letter: char) -> Option<GlyphId> {
        NoopTextSystem.glyph_for_char(font, letter)
    }

    fn glyph_raster_bounds(&self, params: &RenderGlyphParams) -> Result<Bounds<DevicePixels>> {
        NoopTextSystem.glyph_raster_bounds(params)
    }

    fn rasterize_glyph(
        &self,
        params: &RenderGlyphParams,
        bounds: Bounds<DevicePixels>,
    ) -> Result<(Size<DevicePixels>, Vec<u8>)> {
        NoopTextSystem.rasterize_glyph(params, bounds)
    }

    fn layout_line(&self, text: &str, size: Pixels, runs: &[FontRun]) -> LineLayout {
        self.0.lock().unwrap().insert(text.to_owned());
        NoopTextSystem.layout_line(text, size, runs)
    }

    fn recommended_rendering_mode(&self, font: FontId, size: Pixels) -> TextRenderingMode {
        NoopTextSystem.recommended_rendering_mode(font, size)
    }
}
