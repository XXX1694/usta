use gpui_kit::{BoxShadow, Hsla, Pixels, Styled, point, px};

pub mod space {
    use gpui_kit::{Pixels, px};

    pub const S0_5: Pixels = px(2.);
    pub const S1: Pixels = px(4.);
    pub const S2: Pixels = px(8.);
    pub const S3: Pixels = px(12.);
    pub const S4: Pixels = px(16.);
    pub const S5: Pixels = px(20.);
    pub const S6: Pixels = px(24.);
    pub const S8: Pixels = px(32.);
    pub const S10: Pixels = px(40.);
    pub const S12: Pixels = px(48.);
}

pub mod size {
    use gpui_kit::{Pixels, px};

    pub const ICON: Pixels = px(16.);
    pub const ICON_SM: Pixels = px(14.);
    pub const DOT: Pixels = px(8.);
    pub const ROW_SM: Pixels = px(24.);
    pub const ROW: Pixels = px(28.);
    pub const ROW_LG: Pixels = px(32.);
    pub const ROW_XL: Pixels = px(36.);
    pub const BAR: Pixels = px(44.);
    pub const NUMBER: Pixels = px(40.);
    pub const STRIPE: Pixels = px(2.);
}

pub mod radius {
    use gpui_kit::{Pixels, px};

    pub const MD: Pixels = px(6.);
    pub const LG: Pixels = px(8.);
    pub const XL: Pixels = px(12.);
}

pub trait Type: Styled + Sized {
    fn type_caption(self) -> Self {
        self.text_size(px(11.)).line_height(px(16.))
    }

    fn type_meta(self) -> Self {
        self.text_size(px(12.)).line_height(px(16.))
    }

    fn type_body(self) -> Self {
        self.text_size(px(13.)).line_height(px(20.))
    }

    fn type_title(self) -> Self {
        self.text_size(px(15.)).line_height(px(22.))
    }

    fn type_heading(self) -> Self {
        self.text_size(px(20.)).line_height(px(28.))
    }

    fn type_code(self) -> Self {
        self.text_size(px(12.)).line_height(px(18.))
    }
}

impl<T: Styled> Type for T {}

pub mod motion {
    use std::time::Duration;

    pub const FAST: Duration = Duration::from_millis(120);
    pub const BASE: Duration = Duration::from_millis(180);
    pub const BREATH: Duration = Duration::from_millis(1_800);
    pub const DOTS: Duration = Duration::from_millis(1_200);
    pub const FPS: f32 = 24.;
    pub const SLIDE: f32 = 6.;
    pub const FRESH: Duration = Duration::from_millis(600);
    pub const CALM: Duration = Duration::from_millis(120);
}

pub fn ease_out(t: f32) -> f32 {
    1.0 - (1.0 - t.clamp(0.0, 1.0)).powi(3)
}

const GLOW_ALPHA: f32 = 0.32;
const RING_ALPHA: f32 = 0.55;
const GLOW_BLUR: Pixels = px(14.);
const HALO_BLUR: Pixels = px(8.);
const RING: Pixels = px(1.);

fn shadow(color: Hsla, blur: Pixels, spread: Pixels) -> BoxShadow {
    BoxShadow {
        color,
        offset: point(px(0.), px(0.)),
        blur_radius: blur,
        spread_radius: spread,
        inset: false,
    }
}

pub fn glow(color: Hsla) -> Vec<BoxShadow> {
    vec![
        shadow(color.opacity(RING_ALPHA), px(0.), RING),
        shadow(color.opacity(GLOW_ALPHA), GLOW_BLUR, px(0.)),
    ]
}

pub fn halo(color: Hsla, strength: f32) -> Vec<BoxShadow> {
    vec![shadow(
        color.opacity(GLOW_ALPHA * strength),
        HALO_BLUR,
        px(0.),
    )]
}

pub mod width {
    use gpui_kit::{Pixels, px};

    pub const INDEX: Pixels = px(24.);
    pub const TAG: Pixels = px(40.);
    pub const FIGURE: Pixels = px(52.);
    pub const LABEL: Pixels = px(80.);
    pub const FIELD: Pixels = px(160.);
    pub const NAME: Pixels = px(184.);
    pub const BRANCH: Pixels = px(208.);
    pub const NOTE: Pixels = px(312.);
}
