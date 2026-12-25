use std::rc::Rc;

use gpui_kit::base::Spring;
use gpui_kit::component::{Theme, ThemeConfig, ThemeMode};
use gpui_kit::{App, Hsla, Rgba, SharedString};

use super::{Look, code, font};
use crate::theme::{MONO_FONT, UI_FONT};
use crate::tokens::scale::scale;
use crate::tokens::{kit, motion, radius};

const NAME: &str = "Usta";
const CLEAR: &str = "#00000000";

macro_rules! dressed {
    ($colors:expr, { $($color:expr => $($field:ident)*;)* }) => {
        $($( $colors.$field = Some(written($color)); )*)*
    };
}

pub(super) fn dress(look: &Look, bundled_fonts: bool, cx: &mut App) {
    let config = Rc::new(config(look, bundled_fonts));
    Theme::change(config.mode, None, cx);
    Theme::update(cx, |theme| {
        theme.apply_config(&config);
        theme.focus_ring = false;
        theme.motion.duration_normal = motion::BASE;
        theme.motion.spring_move = Spring::new(motion::RESPONSE).with_epsilon(kit::SETTLES);
    });
}

pub(crate) fn written(color: Hsla) -> SharedString {
    let Rgba { r, g, b, a } = color.into();
    let part = |share: f32| (share.clamp(0.0, 1.0) * 255.0).round() as u8;
    match part(a) {
        u8::MAX => format!("#{:02x}{:02x}{:02x}", part(r), part(g), part(b)),
        a => format!("#{:02x}{:02x}{:02x}{a:02x}", part(r), part(g), part(b)),
    }
    .into()
}

fn config(look: &Look, bundled_fonts: bool) -> ThemeConfig {
    let mut config = ThemeConfig::default();
    config.name = NAME.into();
    config.mode = if look.is_dark {
        ThemeMode::Dark
    } else {
        ThemeMode::Light
    };
    config.font_size = Some(kit::FONT_SIZE * scale());
    config.mono_font_size = Some(kit::MONO_FONT_SIZE * scale());
    config.radius = Some(f32::from(radius::MD) as usize);
    config.radius_lg = Some(f32::from(radius::LG) as usize);
    config.shadow = Some(false);
    if bundled_fonts {
        config.font_family = Some(UI_FONT.into());
        config.mono_font_family = Some(MONO_FONT.into());
    }
    if let Some(words) = &look.fonts.words {
        config.font_family = Some(font::family_of(words).to_owned().into());
    }
    if let Some(code) = &look.fonts.code {
        config.mono_font_family = Some(font::family_of(code).to_owned().into());
    }
    let Look {
        ground,
        line,
        ink,
        accent,
        state,
        scroll,
        ..
    } = look;
    dressed!(config.colors, {
        ground.page => background sidebar title_bar status_bar list list_even tab_bar tab;
        ground.inset => muted;
        ground.card => group_box secondary list_head skeleton;
        ground.popover => popover;
        ground.hover => list_hover secondary_hover sidebar_accent button_hover tab_bar_segmented;
        ground.selected => list_active secondary_active tab_active;
        ground.menu => accent;
        ground.pressed => button_active;
        ground.scrim => overlay;
        line.hair => border sidebar_border title_bar_border status_bar_border;
        line.field => input;
        line.switch => switch;
        ink.text => foreground accent_foreground group_box_foreground popover_foreground
            secondary_foreground link sidebar_foreground sidebar_accent_foreground
            tab_active_foreground;
        ink.quiet => muted_foreground tab_foreground;
        accent.agent => primary info;
        accent.agent_hover => primary_hover info_hover;
        accent.agent_pressed => primary_active info_active;
        accent.on_agent => primary_foreground danger_foreground success_foreground
            warning_foreground info_foreground sidebar_primary_foreground;
        accent.mark => ring caret progress_bar list_active_border sidebar_primary;
        accent.selection => selection;
        state.waits => warning;
        state.waits_hover => warning_hover;
        state.waits_pressed => warning_active;
        state.failed => danger;
        state.failed_hover => danger_hover;
        state.failed_pressed => danger_active;
        state.passed => success;
        state.passed_hover => success_hover;
        state.passed_pressed => success_active;
        scroll.thumb => scrollbar_thumb;
        scroll.thumb_hover => scrollbar_thumb_hover;
    });
    config.colors.scrollbar = Some(CLEAR.into());
    config.highlight = code::painted(look);
    config
}
