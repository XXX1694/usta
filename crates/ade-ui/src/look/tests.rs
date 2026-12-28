use gpui_kit::component::{ActiveTheme as _, Theme, ThemeColor};
use gpui_kit::{Hsla, Rgba, TestAppContext};
use serde_json::Value;

use super::kit::written;
use super::*;

const BEFORE: [(&str, &str); 72] = [
    ("background", "#050505"),
    ("foreground", "#ededed"),
    ("border", "#242424"),
    ("input", "#656565"),
    ("ring", "#2ddcc8"),
    ("caret", "#2ddcc8"),
    ("selection", "#2ddcc840"),
    ("accent", "#262626"),
    ("accent_foreground", "#ededed"),
    ("muted", "#0d0d0d"),
    ("muted_foreground", "#9b9b9b"),
    ("group_box", "#141414"),
    ("group_box_foreground", "#ededed"),
    ("popover", "#161616"),
    ("popover_foreground", "#ededed"),
    ("primary", "#2ddcc8"),
    ("primary_hover", "#66ebdc"),
    ("primary_active", "#1db5a4"),
    ("primary_foreground", "#050505"),
    ("secondary", "#141414"),
    ("secondary_hover", "#1a1a1a"),
    ("secondary_active", "#222222"),
    ("secondary_foreground", "#ededed"),
    ("danger", "#ff7a7a"),
    ("danger_hover", "#ff9a9a"),
    ("danger_active", "#e06060"),
    ("danger_foreground", "#050505"),
    ("success", "#5cd67a"),
    ("success_hover", "#82e199"),
    ("success_active", "#45b862"),
    ("success_foreground", "#050505"),
    ("warning", "#f7b53c"),
    ("warning_hover", "#fac76a"),
    ("warning_active", "#dc9c24"),
    ("warning_foreground", "#050505"),
    ("info", "#2ddcc8"),
    ("info_hover", "#66ebdc"),
    ("info_active", "#1db5a4"),
    ("info_foreground", "#050505"),
    ("link", "#ededed"),
    ("sidebar", "#050505"),
    ("sidebar_foreground", "#ededed"),
    ("sidebar_border", "#242424"),
    ("sidebar_accent", "#1a1a1a"),
    ("sidebar_accent_foreground", "#ededed"),
    ("sidebar_primary", "#2ddcc8"),
    ("sidebar_primary_foreground", "#050505"),
    ("title_bar", "#050505"),
    ("title_bar_border", "#242424"),
    ("status_bar", "#050505"),
    ("status_bar_border", "#242424"),
    ("list", "#050505"),
    ("list_even", "#050505"),
    ("list_head", "#141414"),
    ("list_hover", "#1a1a1a"),
    ("list_active", "#222222"),
    ("list_active_border", "#2ddcc8"),
    ("tab_bar", "#050505"),
    ("tab", "#050505"),
    ("tab_active", "#222222"),
    ("tab_active_foreground", "#ededed"),
    ("tab_foreground", "#9b9b9b"),
    ("tab_bar_segmented", "#1a1a1a"),
    ("switch", "#757575"),
    ("progress_bar", "#2ddcc8"),
    ("scrollbar", "#00000000"),
    ("scrollbar_thumb", "#3a3a3a"),
    ("scrollbar_thumb_hover", "#5c5c5c"),
    ("button_active", "#2a2a2a"),
    ("button_hover", "#1a1a1a"),
    ("skeleton", "#141414"),
    ("overlay", "#000000a6"),
];

const KIT_FADES: &str = "list_active";

const KIT_OWN: [&str; 21] = [
    "chart_1",
    "chart_2",
    "chart_3",
    "chart_4",
    "chart_5",
    "chart_bullish",
    "chart_bearish",
    "description_list_label",
    "list_highlight_foreground",
    "red",
    "red_light",
    "green",
    "green_light",
    "blue",
    "blue_light",
    "yellow",
    "yellow_light",
    "magenta",
    "magenta_light",
    "cyan",
    "cyan_light",
];

const ROLES_BEFORE: [(&str, &[&str]); 22] = [
    ("terminal.black", &["#3a3a3a"]),
    (
        "terminal.normal",
        &[
            "#e5636b", "#46c08a", "#e2a646", "#5b9cf5", "#b58ae6", "#4fb8c9",
        ],
    ),
    (
        "terminal.bright",
        &[
            "#f08a90", "#7ad4ab", "#edc27a", "#8bbaf8", "#cdaef0", "#84d0dc",
        ],
    ),
    ("terminal.white", &["#c4c4c4"]),
    ("terminal.ground", &["#0d0d0d"]),
    ("drawn.edge", &["#3d3d3d"]),
    (
        "drawn.series",
        &["#17a998", "#7d86f2", "#d0609f", "#3f9be0", "#6a6a6a"],
    ),
    ("device.bezel", &["#050505"]),
    (
        "agents.signs",
        &["#6ea8fe", "#b794f6", "#ee86c6", "#b9d24e"],
    ),
    ("team.wire", &["#2f2f2f"]),
    ("team.held", &["#272727"]),
    ("team.done", &["#191919"]),
    ("team.waited", &["#121212"]),
    ("team.future", &["#0e0e0e"]),
    ("code.text", &["#d6d6d6"]),
    ("code.keyword", &["#b8a9f5"]),
    ("code.string", &["#98d6a0"]),
    ("code.number", &["#f0bd85"]),
    ("code.function", &["#86bdf7"]),
    ("code.type", &["#e6cf85"]),
    ("code.comment", &["#949494"]),
    ("code.operator", &["#a6a6a6"]),
];

fn colours(look: &Look) -> Vec<(String, Hsla)> {
    [
        look.ground.colours(),
        look.line.colours(),
        look.ink.colours(),
        look.accent.colours(),
        look.state.colours(),
        look.diff.colours(),
        look.code.colours(),
        look.drawn.colours(),
        look.agents.colours(),
        look.sessions.colours(),
        look.pills.colours(),
        look.team.colours(),
        look.terminal.colours(),
        look.scroll.colours(),
        look.device.colours(),
        look.shares.colours(),
        look.field.colours(),
        look.glass.colours(),
    ]
    .concat()
}

fn dressed(cx: &TestAppContext) -> ThemeColor {
    cx.read(|cx| cx.theme().colors)
}

fn fields(colors: &ThemeColor) -> Vec<(String, Hsla)> {
    let Ok(Value::Object(all)) = serde_json::to_value(colors) else {
        return Vec::new();
    };
    let read = |(name, color): (String, Value)| Some((name, serde_json::from_value(color).ok()?));
    all.into_iter().filter_map(read).collect()
}

#[gpui_kit::test]
fn black_is_what_it_was(cx: &mut TestAppContext) {
    cx.update(|cx| {
        gpui_kit::init(cx);
        crate::theme::apply(cx, false);
    });
    let fields = fields(&dressed(cx));
    assert!(fields.len() > 100, "{} fields were read", fields.len());
    for (name, hex) in BEFORE {
        let found = fields.iter().find(|(field, _)| field == name);
        let whole = |color: Hsla| match name == KIT_FADES {
            true => color.alpha(1.),
            false => color,
        };
        let found = found.map(|(_, color)| written(whole(*color)).to_string());
        assert_eq!(found.as_deref(), Some(hex), "{name}");
    }
    let look = usual();
    let all = colours(look);
    for (role, hexes) in ROLES_BEFORE {
        let found: Vec<String> = all
            .iter()
            .filter(|(name, _)| name == role)
            .map(|(_, color)| written(*color).to_string())
            .collect();
        assert_eq!(found, hexes, "{role}");
    }
    let shade = |color: Hsla| written(color).to_string();
    assert_eq!(shade(look.ink.control), "#c8c8c8");
    assert_eq!(shade(look.ink.off), "#5a5a5a");
    assert_eq!(look.ink.soft, mix(look.ink.quiet, look.ink.text, 0.55));
    assert_eq!(look.ink.idle, mix(look.ground.page, look.ink.quiet, 0.81));
    assert_eq!(look.ink.at_rest, mix(look.ground.page, look.ink.quiet, 0.6));
    assert_eq!(shade(look.diff.added.alpha(1.)), "#00c853");
    assert_eq!(shade(look.diff.removed.alpha(1.)), "#ff2d3d");
    assert!((look.diff.added.a - 0.1).abs() < 0.003 && (look.diff.removed.a - 0.1).abs() < 0.003);
}

#[test]
fn pale_inks_are_mixed_anew_only_when_what_they_come_from_is_named() {
    let light = super::named("light").unwrap();
    let ink = |named: &str| {
        let text = format!("id = \"mine\"\nkind = \"light\"\n{named}");
        Look::read(&text, Some(light)).ok().unwrap().ink
    };
    assert_eq!(ink("[accent]\nagent = \"#0a6b8f\"\n"), light.ink);
    let warm = ink("[ground]\npage = \"#fbf6ec\"\n");
    assert_eq!(warm.quiet, light.ink.quiet);
    assert_ne!(warm.idle, light.ink.idle);
}

#[test]
fn a_look_of_another_kind_starts_from_the_whole_one() {
    let text = "id = \"mine\"\nkind = \"light\"\n[accent]\nagent = \"#0a6b8f\"\n";
    assert!(matches!(
        Look::read(text, None).err(),
        Some(Mistake {
            wrong: Wrong::Missing(_),
            ..
        })
    ));
    let mine = Look::read(text, Some(usual())).ok().unwrap();
    assert_eq!(mine.id, "mine");
    assert!(!mine.is_dark);
    assert_eq!(written(mine.accent.agent).to_string(), "#0a6b8f");
    assert_eq!(mine.ground, usual().ground);
    let Rgba { a, .. } = mine.accent.selection.into();
    assert!(a < 1.0);
}

#[gpui_kit::test]
fn what_is_worn_reaches_the_roles_and_the_kit(cx: &mut TestAppContext) {
    cx.update(|cx| {
        gpui_kit::init(cx);
        assert_eq!(cx.look().id, "black", "before anything is worn");
        crate::theme::apply(cx, false);
        let before = cx.look().revision;
        let text = "id = \"mine\"\nkind = \"light\"\n[ground]\npage = \"#fafafa\"\n";
        let mine = Look::read(text, Some(usual())).ok().unwrap();
        wear(&mine, false, cx);
        assert_ne!(
            cx.look().revision,
            before,
            "a cache of colours sees the change"
        );
        assert_eq!(cx.theme().background, cx.look().ground.page);
        assert!(!Theme::global(cx).is_dark());
    });
}

#[gpui_kit::test]
fn the_kit_shows_no_colour_of_its_own(cx: &mut TestAppContext) {
    cx.update(|cx| {
        gpui_kit::init(cx);
        crate::theme::apply(cx, false);
    });
    let bare = |color: Hsla| written(color.alpha(1.)).to_string();
    let ours: Vec<String> = colours(usual())
        .into_iter()
        .map(|(_, color)| bare(color))
        .collect();
    let strange: Vec<String> = fields(&dressed(cx))
        .into_iter()
        .filter(|(_, color)| color.a > 0. && !ours.contains(&bare(*color)))
        .map(|(name, _)| name)
        .collect();
    assert_eq!(strange, KIT_OWN);
}

#[gpui_kit::test]
fn code_is_painted_in_the_colours_of_its_roles(cx: &mut TestAppContext) {
    cx.update(gpui_kit::init);
    for look in ready() {
        cx.update(|cx| wear(look, false, cx));
        let theme = cx.read(|cx| cx.theme().highlight_theme.clone());
        let Ok(Value::Object(names)) = serde_json::to_value(&theme.style.syntax) else {
            panic!("the colours of code are not read");
        };
        assert!(names.len() > 40, "{} names were read", names.len());
        let roles = look.code.colours();
        let ours: Vec<String> = roles
            .iter()
            .map(|(_, role)| hex(*role).to_string())
            .collect();
        let is_ours = |style: &Value| {
            let color = serde_json::from_value::<Option<Hsla>>(style["color"].clone());
            color.is_ok_and(|color| {
                color.is_some_and(|color| ours.contains(&hex(color).to_string()))
            })
        };
        let strange = names.iter().filter(|(_, style)| !is_ours(style));
        let strange: Vec<&String> = strange.map(|(name, _)| name).collect();
        assert!(strange.is_empty(), "{}: {strange:?}", look.id);
        let page = theme.style.editor_background.map(hex);
        assert_eq!(page, Some(hex(look.ground.page)), "{}", look.id);
    }
}
