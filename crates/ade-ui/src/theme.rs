use std::rc::Rc;

use gpui_kit::App;
use gpui_kit::component::{Theme, ThemeConfig, ThemeMode};

pub const UI_FONT: &str = "Manrope";
pub const MONO_FONT: &str = "JetBrains Mono";

const UI_FONT_SIZE: f32 = 14.0;
const MONO_FONT_SIZE: f32 = 13.0;

macro_rules! palette {
    ($colors:expr, { $($role:ident: $hex:literal,)* }) => {
        $( $colors.$role = Some($hex.into()); )*
    };
}

pub fn apply(cx: &mut App, bundled_fonts: bool) {
    Theme::change(ThemeMode::Dark, None, cx);
    let config = Rc::new(usta_dark(bundled_fonts));
    Theme::update(cx, |theme| {
        theme.apply_config(&config);
    });
}

fn usta_dark(bundled_fonts: bool) -> ThemeConfig {
    let mut config = ThemeConfig::default();
    config.name = "Usta Dark".into();
    config.mode = ThemeMode::Dark;
    config.font_size = Some(UI_FONT_SIZE);
    config.mono_font_size = Some(MONO_FONT_SIZE);
    config.radius = Some(6);
    config.radius_lg = Some(8);
    config.shadow = Some(false);
    if bundled_fonts {
        config.font_family = Some(UI_FONT.into());
        config.mono_font_family = Some(MONO_FONT.into());
    }
    palette!(config.colors, {
        background: "#141417",
        foreground: "#ededf0",
        border: "#2b2b31",
        input: "#3e3e46",
        ring: "#2fd3c1",
        caret: "#ededf0",
        selection: "#2fd3c14d",
        accent: "#2a2a30",
        accent_foreground: "#ededf0",
        muted: "#0e0e10",
        muted_foreground: "#a0a0aa",
        group_box: "#1c1c20",
        group_box_foreground: "#ededf0",
        popover: "#1f1f24",
        popover_foreground: "#ededf0",
        primary: "#2fd3c1",
        primary_hover: "#52dccd",
        primary_active: "#26bcab",
        primary_foreground: "#0b0d10",
        secondary: "#1c1c20",
        secondary_hover: "#2a2a30",
        secondary_active: "#34343c",
        secondary_foreground: "#ededf0",
        danger: "#f07b82",
        danger_hover: "#f4949a",
        danger_active: "#dc656d",
        danger_foreground: "#141417",
        success: "#6fcf73",
        success_hover: "#8ad88d",
        success_active: "#5cbd60",
        success_foreground: "#141417",
        warning: "#e2a646",
        warning_hover: "#e8b663",
        warning_active: "#d09535",
        warning_foreground: "#141417",
        info: "#2fd3c1",
        info_hover: "#52dccd",
        info_active: "#26bcab",
        info_foreground: "#0b0d10",
        link: "#52dccd",
        sidebar: "#0e0e10",
        sidebar_foreground: "#ededf0",
        sidebar_border: "#2b2b31",
        sidebar_accent: "#2a2a30",
        sidebar_accent_foreground: "#ededf0",
        sidebar_primary: "#2fd3c1",
        sidebar_primary_foreground: "#0b0d10",
        title_bar: "#0e0e10",
        title_bar_border: "#2b2b31",
        status_bar: "#0e0e10",
        status_bar_border: "#2b2b31",
        list: "#141417",
        list_even: "#141417",
        list_head: "#1c1c20",
        list_hover: "#2a2a30",
        list_active: "#34343c",
        list_active_border: "#2fd3c1",
        tab_bar: "#141417",
        tab: "#141417",
        tab_active: "#34343c",
        tab_active_foreground: "#ededf0",
        tab_foreground: "#a0a0aa",
        tab_bar_segmented: "#2a2a30",
        switch: "#73737e",
        progress_bar: "#2fd3c1",
        scrollbar: "#00000000",
        scrollbar_thumb: "#3e3e46",
        scrollbar_thumb_hover: "#5a5a64",
        skeleton: "#1c1c20",
        overlay: "#0000008c",
    });
    config
}

pub mod layout {
    use std::ops::Range;

    use gpui_kit::{Pixels, Rems, px, rems};

    pub const TRAFFIC_LIGHTS: Pixels = px(19.);
    #[cfg(target_os = "macos")]
    pub const LIGHTS_ROOM: Pixels = px(86.);
    #[cfg(not(target_os = "macos"))]
    pub const LIGHTS_ROOM: Pixels = px(12.);
    pub const CORNER_ROOM: Pixels = px(180.);
    pub const WINDOW_WIDTH: Pixels = px(1440.);
    pub const WINDOW_HEIGHT: Pixels = px(900.);
    pub const WINDOW_MIN_WIDTH: Pixels = px(880.);
    pub const WINDOW_MIN_HEIGHT: Pixels = px(640.);
    pub const REFUSAL_WIDTH: Pixels = px(440.);
    pub const REFUSAL_HEIGHT: Pixels = px(240.);
    pub const SHORT_WINDOW: Pixels = px(760.);
    pub const SIDEBAR_WIDTH: Pixels = px(264.);
    pub const SIDEBAR_WORDED: Pixels = px(248.);
    pub const SIDEBAR_RANGE: Range<Pixels> = px(216.)..px(360.);
    pub const PANEL_WIDTH: Pixels = px(480.);
    pub const PANEL_RANGE: Range<Pixels> = px(320.)..px(760.);
    pub const CENTER_MIN: Pixels = px(440.);
    pub const LIST_OVERDRAW: Pixels = px(640.);
    pub const CONTENT_WIDTH: Rems = rems(52.);
    pub const INBOX_WIDTH: Rems = rems(64.);
    pub const INBOX_ROOMY: Pixels = px(840.);
    pub const GALLERY_WIDTH: Rems = rems(64.);
    pub const BUBBLE_SHARE: f32 = 0.82;
    pub const NOTE_SHARE: f32 = 0.45;
    pub const YIELDS_FIRST: f32 = 100.;
    pub const DETAIL_LINES: usize = 28;
    pub const GOAL_LINES: usize = 2;
    pub const TOAST_LINES: usize = 3;
    pub const DIFF_LINES: usize = 60;
    pub const REVIEW_LINES: usize = 500;
    pub const QA_STEPS: usize = 6;
    pub const TERMINAL_PADDING: Pixels = px(12.);
    pub const TERMINAL_LINE_HEIGHT: f32 = 1.4;
    pub const TERMINAL_CELL_ASPECT: f32 = 0.6;
    pub const WHEEL_BURST: u32 = 12;
    pub const TERMINAL_CURSOR_STROKE: Pixels = px(2.);
    pub const HAIRLINE: Pixels = px(1.);
    pub const DIALOG_WIDTH: Pixels = px(520.);
    pub const ALERT_WIDTH: Pixels = px(420.);
    pub const PALETTE_WIDTH: Pixels = px(640.);
    pub const PALETTE_HEIGHT: Pixels = px(420.);
}

pub mod ansi {
    pub const BLACK: u32 = 0x222226;
    pub const NORMAL: [u32; 6] = [0xe5636b, 0x46c08a, 0xe2a646, 0x5b9cf5, 0xb58ae6, 0x4fb8c9];
    pub const BRIGHT: [u32; 6] = [0xf08a90, 0x7ad4ab, 0xedc27a, 0x8bbaf8, 0xcdaef0, 0x84d0dc];
}

pub mod device {
    pub const BEZEL: u32 = 0x050506;
    pub const FINGER: u32 = 0xffffff;
    pub const FINGER_EDGE: u32 = 0x141417;
}
