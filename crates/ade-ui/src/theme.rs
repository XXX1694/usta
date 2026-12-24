use std::rc::Rc;

use gpui_kit::App;
use gpui_kit::base::Spring;
use gpui_kit::component::{Theme, ThemeConfig, ThemeMode};

use crate::tokens::motion;

pub const UI_FONT: &str = ".SystemUIFont";
#[cfg(target_os = "macos")]
pub const MONO_FONT: &str = ".AppleSystemUIFontMonospaced";
#[cfg(not(target_os = "macos"))]
pub const MONO_FONT: &str = "JetBrains Mono";
pub const TERMINAL_FONT: &str = "JetBrains Mono";

const UI_FONT_SIZE: f32 = 15.0;
const MONO_FONT_SIZE: f32 = 13.0;
const SETTLES: f32 = 0.1;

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
        theme.focus_ring = false;
        theme.motion.duration_normal = motion::BASE;
        theme.motion.spring_move = Spring::new(motion::RESPONSE).with_epsilon(SETTLES);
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
        background: "#050505",
        foreground: "#ededed",
        border: "#242424",
        input: "#656565",
        ring: "#2ddcc8",
        caret: "#2ddcc8",
        selection: "#2ddcc840",
        accent: "#262626",
        accent_foreground: "#ededed",
        muted: "#0d0d0d",
        muted_foreground: "#9b9b9b",
        group_box: "#141414",
        group_box_foreground: "#ededed",
        popover: "#161616",
        popover_foreground: "#ededed",
        primary: "#2ddcc8",
        primary_hover: "#66ebdc",
        primary_active: "#1db5a4",
        primary_foreground: "#050505",
        secondary: "#141414",
        secondary_hover: "#1a1a1a",
        secondary_active: "#222222",
        secondary_foreground: "#ededed",
        danger: "#ff7a7a",
        danger_hover: "#ff9a9a",
        danger_active: "#e06060",
        danger_foreground: "#050505",
        success: "#5cd67a",
        success_hover: "#82e199",
        success_active: "#45b862",
        success_foreground: "#050505",
        warning: "#f7b53c",
        warning_hover: "#fac76a",
        warning_active: "#dc9c24",
        warning_foreground: "#050505",
        info: "#2ddcc8",
        info_hover: "#66ebdc",
        info_active: "#1db5a4",
        info_foreground: "#050505",
        link: "#ededed",
        sidebar: "#050505",
        sidebar_foreground: "#ededed",
        sidebar_border: "#242424",
        sidebar_accent: "#1a1a1a",
        sidebar_accent_foreground: "#ededed",
        sidebar_primary: "#2ddcc8",
        sidebar_primary_foreground: "#050505",
        title_bar: "#050505",
        title_bar_border: "#242424",
        status_bar: "#050505",
        status_bar_border: "#242424",
        list: "#050505",
        list_even: "#050505",
        list_head: "#141414",
        list_hover: "#1a1a1a",
        list_active: "#222222",
        list_active_border: "#2ddcc8",
        tab_bar: "#050505",
        tab: "#050505",
        tab_active: "#222222",
        tab_active_foreground: "#ededed",
        tab_foreground: "#9b9b9b",
        tab_bar_segmented: "#1a1a1a",
        switch: "#757575",
        progress_bar: "#2ddcc8",
        scrollbar: "#00000000",
        scrollbar_thumb: "#3a3a3a",
        scrollbar_thumb_hover: "#5c5c5c",
        button_active: "#2a2a2a",
        button_hover: "#1a1a1a",
        skeleton: "#141414",
        overlay: "#000000a6",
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
    pub const GALLERY_WIDTH: Rems = rems(64.);
    pub const NOTE_SHARE: f32 = 0.45;
    pub const TITLE_SHARE: f32 = 0.62;
    pub const DETAIL_LINES: usize = 28;
    pub const GOAL_LINES: usize = 2;
    pub const TOAST_LINES: usize = 3;
    pub const DIFF_LINES: usize = 60;
    pub const REVIEW_LINES: usize = 500;
    pub const QA_STEPS: usize = 6;
    pub const TERMINAL_PADDING: Pixels = px(20.);
    pub const TERMINAL_LINE_HEIGHT: f32 = 1.4;
    pub const TERMINAL_CELL_ASPECT: f32 = 0.6;
    pub const WHEEL_BURST: u32 = 12;
    pub const TERMINAL_CURSOR_STROKE: Pixels = px(2.);
    pub const HAIRLINE: Pixels = px(1.);
    pub const DIALOG_WIDTH: Pixels = px(520.);
    pub const ALERT_WIDTH: Pixels = px(420.);
    pub const STAGE_WIDTH: Pixels = px(720.);
    pub const PALETTE_WIDTH: Pixels = px(640.);
    pub const PALETTE_HEIGHT: Pixels = px(420.);
}

pub mod ansi {
    pub const BLACK: u32 = 0x3a3a3a;
    pub const NORMAL: [u32; 6] = [0xe5636b, 0x46c08a, 0xe2a646, 0x5b9cf5, 0xb58ae6, 0x4fb8c9];
    pub const BRIGHT: [u32; 6] = [0xf08a90, 0x7ad4ab, 0xedc27a, 0x8bbaf8, 0xcdaef0, 0x84d0dc];
}

pub mod ink {
    pub const CONTROL: u32 = 0xc8c8c8;
    pub const OFF: u32 = 0x5a5a5a;
}

pub mod diff {
    pub const ADDED: u32 = 0x00c853;
    pub const REMOVED: u32 = 0xff2d3d;
}

pub mod drawn {
    pub const EDGE: u32 = 0x3d3d3d;
    pub const SERIES: [u32; 5] = [0x17a998, 0x7d86f2, 0xd0609f, 0x3f9be0, 0x6a6a6a];
}

pub mod device {
    pub const BEZEL: u32 = 0x050505;
    pub const FINGER: u32 = 0xffffff;
    pub const FINGER_EDGE: u32 = 0x141414;
}
