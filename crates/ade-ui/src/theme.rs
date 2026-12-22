use std::rc::Rc;

use gpui_kit::App;
use gpui_kit::component::{Theme, ThemeConfig, ThemeMode};

pub const UI_FONT: &str = ".SystemUIFont";
#[cfg(target_os = "macos")]
pub const MONO_FONT: &str = ".AppleSystemUIFontMonospaced";
#[cfg(not(target_os = "macos"))]
pub const MONO_FONT: &str = "JetBrains Mono";
pub const TERMINAL_FONT: &str = "JetBrains Mono";

const UI_FONT_SIZE: f32 = 15.0;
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
    config.radius = Some(5);
    config.radius_lg = Some(7);
    config.shadow = Some(false);
    if bundled_fonts {
        config.font_family = Some(UI_FONT.into());
        config.mono_font_family = Some(MONO_FONT.into());
    }
    palette!(config.colors, {
        background: "#282624",
        foreground: "#ebe8e2",
        border: "#3a3734",
        input: "#5c5852",
        ring: "#36d3c2",
        caret: "#36d3c2",
        selection: "#36d3c240",
        accent: "#383532",
        accent_foreground: "#ebe8e2",
        muted: "#211f1d",
        muted_foreground: "#b0aca4",
        group_box: "#312f2c",
        group_box_foreground: "#ebe8e2",
        popover: "#343230",
        popover_foreground: "#ebe8e2",
        primary: "#36d3c2",
        primary_hover: "#5fdfd1",
        primary_active: "#23b3a3",
        primary_foreground: "#10201d",
        secondary: "#312f2c",
        secondary_hover: "#383532",
        secondary_active: "#403d39",
        secondary_foreground: "#ebe8e2",
        danger: "#f4918f",
        danger_hover: "#f7a9a7",
        danger_active: "#dc7775",
        danger_foreground: "#282624",
        success: "#82cf86",
        success_hover: "#9bdb9e",
        success_active: "#6dbb71",
        success_foreground: "#282624",
        warning: "#e8b058",
        warning_hover: "#eebf77",
        warning_active: "#d39b43",
        warning_foreground: "#282624",
        info: "#36d3c2",
        info_hover: "#5fdfd1",
        info_active: "#23b3a3",
        info_foreground: "#10201d",
        link: "#ebe8e2",
        sidebar: "#211f1d",
        sidebar_foreground: "#ebe8e2",
        sidebar_border: "#3a3734",
        sidebar_accent: "#383532",
        sidebar_accent_foreground: "#ebe8e2",
        sidebar_primary: "#36d3c2",
        sidebar_primary_foreground: "#10201d",
        title_bar: "#282624",
        title_bar_border: "#3a3734",
        status_bar: "#282624",
        status_bar_border: "#3a3734",
        list: "#282624",
        list_even: "#282624",
        list_head: "#312f2c",
        list_hover: "#383532",
        list_active: "#403d39",
        list_active_border: "#36d3c2",
        tab_bar: "#282624",
        tab: "#282624",
        tab_active: "#403d39",
        tab_active_foreground: "#ebe8e2",
        tab_foreground: "#b0aca4",
        tab_bar_segmented: "#383532",
        switch: "#8b867e",
        progress_bar: "#36d3c2",
        scrollbar: "#00000000",
        scrollbar_thumb: "#4a4642",
        scrollbar_thumb_hover: "#6a655f",
        button_active: "#1d1b19",
        button_hover: "#383532",
        skeleton: "#312f2c",
        overlay: "#14120f99",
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
    pub const HEAD_TAKES: Pixels = px(120.);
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
    pub const TITLE_SHARE: f32 = 0.62;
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
    pub const BLACK: u32 = 0x3a3734;
    pub const NORMAL: [u32; 6] = [0xe5636b, 0x46c08a, 0xe2a646, 0x5b9cf5, 0xb58ae6, 0x4fb8c9];
    pub const BRIGHT: [u32; 6] = [0xf08a90, 0x7ad4ab, 0xedc27a, 0x8bbaf8, 0xcdaef0, 0x84d0dc];
}
