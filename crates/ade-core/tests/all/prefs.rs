use std::fs;

use ade_core::{
    Density, Effort, Glass, LookChoice, ModelChoice, OwnKeys, PermissionMode, Prefs, PrefsError,
    TEXT_SIZES, TextSize,
};
use ade_words::Tongue;

#[test]
fn a_missing_file_means_the_defaults() {
    let folder = tempfile::tempdir().unwrap();

    let prefs = Prefs::load(&folder.path().join("settings.json")).unwrap();

    assert_eq!(prefs, Prefs::default());
    assert!(prefs.option_as_meta);
    assert!(prefs.system_notifications);
    assert!(!prefs.allow_device_tools);
    assert_eq!(prefs.default_mode, PermissionMode::Auto);
}

#[test]
fn saved_settings_come_back_and_leave_nothing_else_in_the_folder() {
    let folder = tempfile::tempdir().unwrap();
    let file = folder.path().join("nested").join("settings.json");
    let mut keys = OwnKeys::default();
    keys.choose("NewSession", vec!["cmd-t".to_owned()]);
    let chosen = Prefs {
        option_as_meta: false,
        terminal_font_size: 15.0,
        system_notifications: false,
        allow_device_tools: true,
        asks_before_final: false,
        default_mode: PermissionMode::Plan,
        default_model: ModelChoice::Haiku,
        default_effort: Effort::Xhigh,
        orchestrator: false,
        team_by_size: true,
        compact_at: Some(200_000),
        reduce_motion: Some(true),
        look_for_releases: false,
        updates_itself: false,
        look: LookChoice {
            theme: Some("light".to_owned()),
            by_day: Some("kiiz".to_owned()),
            by_night: Some("dala".to_owned()),
            follows_system: true,
            ..LookChoice::default()
        },
        text_size: TextSize::nearest(120),
        density: Density::Roomy,
        glass: Glass::Clear,
        status_bar: false,
        counts_me: false,
        menu_bar: Some(true),
        counts_what_opens: false,
        asks_what_was_in_the_way: false,
        tongue: Some(Tongue::Russian),
        keys,
        ..Prefs::default()
    };

    chosen.save(&file).unwrap();
    Prefs::default().save(&file).unwrap();
    chosen.save(&file).unwrap();

    assert_eq!(Prefs::load(&file).unwrap(), chosen);
    let left: Vec<_> = fs::read_dir(file.parent().unwrap())
        .unwrap()
        .map(|entry| entry.unwrap().file_name())
        .collect();
    assert_eq!(left, ["settings.json"]);
    assert!(
        fs::read_to_string(&file)
            .unwrap()
            .contains("\"default_mode\": \"plan\"")
    );
}

#[test]
fn a_file_from_an_older_version_keeps_the_defaults_for_what_it_lacks() {
    let folder = tempfile::tempdir().unwrap();
    let file = folder.path().join("settings.json");
    fs::write(
        &file,
        r#"{ "option_as_meta": false, "something_newer": 3 }"#,
    )
    .unwrap();

    let prefs = Prefs::load(&file).unwrap();

    assert_eq!(
        prefs,
        Prefs {
            option_as_meta: false,
            ..Prefs::default()
        }
    );
}

#[test]
fn a_font_size_out_of_range_is_brought_back_into_it() {
    let folder = tempfile::tempdir().unwrap();
    let file = folder.path().join("settings.json");

    fs::write(&file, r#"{ "terminal_font_size": 400 }"#).unwrap();
    assert_eq!(Prefs::load(&file).unwrap().terminal_font_size, 20.0);
    fs::write(&file, r#"{ "terminal_font_size": 2.4 }"#).unwrap();
    assert_eq!(Prefs::load(&file).unwrap().terminal_font_size, 10.0);
    fs::write(&file, r#"{ "terminal_font_size": 13.6 }"#).unwrap();
    assert_eq!(Prefs::load(&file).unwrap().terminal_font_size, 14.0);
    let wild = Prefs {
        terminal_font_size: f32::NAN,
        ..Prefs::default()
    };
    assert_eq!(wild.within_limits().terminal_font_size, 12.0);
}

#[test]
fn a_broken_file_is_an_error_that_names_it_and_is_left_alone() {
    let folder = tempfile::tempdir().unwrap();
    let file = folder.path().join("settings.json");
    fs::write(&file, "{ not json").unwrap();

    let error = Prefs::load(&file).unwrap_err();

    assert!(matches!(&error, PrefsError::Parse { .. }), "{error:?}");
    assert!(error.to_string().contains("settings.json"), "{error}");
    assert_eq!(fs::read_to_string(&file).unwrap(), "{ not json");
}

#[test]
fn a_saved_default_mode_is_kept_and_a_file_without_one_starts_in_auto() {
    let folder = tempfile::tempdir().unwrap();
    let file = folder.path().join("settings.json");

    fs::write(&file, r#"{ "default_mode": "default" }"#).unwrap();
    assert_eq!(
        Prefs::load(&file).unwrap().default_mode,
        PermissionMode::Default
    );
    fs::write(&file, r#"{ "option_as_meta": true }"#).unwrap();
    assert_eq!(
        Prefs::load(&file).unwrap().default_mode,
        PermissionMode::Auto
    );
}

#[test]
fn how_the_agent_is_led_is_remembered_and_a_broken_value_costs_only_itself() {
    let usual = Prefs::default();
    assert!(!usual.team_by_size);
    assert_eq!(usual.compact_at, None);
    let folder = tempfile::tempdir().unwrap();
    let path = folder.path().join("prefs.json");
    let chosen = Prefs {
        team_by_size: true,
        compact_at: Some(300_000),
        ..Prefs::default()
    };
    chosen.save(&path).unwrap();
    assert_eq!(Prefs::load(&path).unwrap(), chosen);
    let text = r#"{ "team_by_size": "yes", "compact_at": 5000, "orchestrator": false }"#;
    std::fs::write(&path, text).unwrap();
    let read = Prefs::load(&path).unwrap();
    assert!(!read.team_by_size && !read.orchestrator);
    assert_eq!(read.compact_at, Some(100_000));
}

#[test]
fn an_older_file_keeps_the_black_look_the_usual_text_and_the_tongue_of_the_system() {
    let folder = tempfile::tempdir().unwrap();
    let file = folder.path().join("settings.json");
    fs::write(&file, r#"{ "orchestrator": false }"#).unwrap();

    let prefs = Prefs::load(&file).unwrap();

    assert_eq!(prefs.look, LookChoice::default());
    assert_eq!(prefs.look.theme, None);
    assert_eq!(prefs.text_size.percent(), 100);
    assert_eq!(prefs.density, Density::Usual);
    assert_eq!(prefs.glass, Glass::Tinted);
    assert_eq!(prefs.tongue, None);
}

#[test]
fn an_unknown_look_size_or_tongue_costs_only_itself() {
    let folder = tempfile::tempdir().unwrap();
    let file = folder.path().join("settings.json");
    let text = r#"{
        "look": { "theme": 7, "by_night": "from-a-friend", "follows_system": "yes", "glow": 1 },
        "text_size": "huge",
        "density": "airy",
        "glass": "frosted",
        "tongue": "tlh",
        "option_as_meta": false
    }"#;
    fs::write(&file, text).unwrap();

    let read = Prefs::load(&file).unwrap();

    assert_eq!(read.look.theme, None);
    assert_eq!(read.look.by_night.as_deref(), Some("from-a-friend"));
    assert!(!read.look.follows_system && !read.option_as_meta);
    assert_eq!(
        (read.text_size, read.density, read.tongue),
        (TextSize::default(), Density::Usual, None)
    );
    assert_eq!(read.glass, Glass::Tinted);
    fs::write(&file, r#"{ "glass": "off" }"#).unwrap();
    assert_eq!(Prefs::load(&file).unwrap().glass, Glass::Off);
    fs::write(&file, r#"{ "look": "black", "text_size": 117 }"#).unwrap();
    let read = Prefs::load(&file).unwrap();
    assert_eq!(read.look, LookChoice::default());
    assert_eq!(read.text_size.percent(), 120);
}

#[test]
fn the_text_grows_and_shrinks_by_the_steps_it_has() {
    let mut size = TextSize::nearest(0);
    let mut seen = vec![size.percent()];
    while let Some(larger) = size.larger() {
        assert_eq!(larger.smaller(), Some(size));
        size = larger;
        seen.push(size.percent());
    }
    assert_eq!(seen, TEXT_SIZES);
    assert_eq!(TextSize::default().scale(), 1.0);
    assert_eq!(size.scale(), 1.3);
}

#[test]
fn what_this_usta_does_not_understand_is_written_back() {
    let folder = tempfile::tempdir().unwrap();
    let file = folder.path().join("settings.json");
    let text = r#"{ "tongue": "tr", "density": "airy", "terminal_font_size": 14, "from_later": { "a": 1 } }"#;
    fs::write(&file, text).unwrap();

    let mut read = Prefs::load(&file).unwrap();
    let strange: Vec<&str> = read.not_understood.names().collect();
    assert_eq!(strange, ["tongue", "density", "from_later"]);
    let before = read.clone();
    read.orchestrator = false;
    read.density = Density::Roomy;
    read.forget_what_was_chosen_since(&before);
    read.save(&file).unwrap();

    let kept: serde_json::Value =
        serde_json::from_str(&fs::read_to_string(&file).unwrap()).unwrap();
    assert_eq!(kept["tongue"], "tr");
    assert_eq!(kept["from_later"]["a"], 1);
    assert_eq!(kept["density"], "roomy", "a choice made here wins");
    assert_eq!(kept["orchestrator"], false);
}

#[test]
fn a_look_of_a_later_usta_keeps_what_it_says_beside_the_theme() {
    let folder = tempfile::tempdir().unwrap();
    let file = folder.path().join("settings.json");
    fs::write(
        &file,
        r##"{ "look": { "theme": "dala", "accent": "#ff8800" } }"##,
    )
    .unwrap();

    let mut read = Prefs::load(&file).unwrap();
    assert_eq!(read.look.theme.as_deref(), Some("dala"));
    read.look.theme = Some("light".to_owned());
    read.save(&file).unwrap();

    let kept: serde_json::Value =
        serde_json::from_str(&fs::read_to_string(&file).unwrap()).unwrap();
    assert_eq!(kept["look"]["theme"], "light");
    assert_eq!(kept["look"]["accent"], "#ff8800");
}

#[test]
fn a_key_that_cannot_be_read_costs_only_itself_and_stays_in_the_file() {
    let folder = tempfile::tempdir().unwrap();
    let file = folder.path().join("settings.json");
    let text = r#"{ "keys": { "NewSession": "cmd-t", "ShowTeam": [], "Later": { "a": 1 } } }"#;
    fs::write(&file, text).unwrap();

    let mut read = Prefs::load(&file).unwrap();
    let written: Vec<_> = read.keys.written().collect();
    assert_eq!(
        written,
        [
            ("Later", None),
            ("NewSession", Some(vec!["cmd-t"])),
            ("ShowTeam", Some(vec![])),
        ]
    );
    read.keys.forget("ShowTeam");
    read.save(&file).unwrap();

    let kept: serde_json::Value =
        serde_json::from_str(&fs::read_to_string(&file).unwrap()).unwrap();
    assert_eq!(kept["keys"]["Later"]["a"], 1);
    assert_eq!(kept["keys"]["NewSession"], "cmd-t");
    assert!(kept["keys"].get("ShowTeam").is_none());
}

#[test]
fn the_sign_in_the_menu_bar_is_off_until_a_person_turns_it_on() {
    let folder = tempfile::tempdir().unwrap();
    let file = folder.path().join("settings.json");
    assert!(!Prefs::default().shows_a_sign_in_the_menu_bar());
    let written = [
        ("{}", None, false),
        (r#"{ "menu_bar": null }"#, None, false),
        (r#"{ "menu_bar": "perhaps" }"#, None, false),
        (r#"{ "menu_bar": true }"#, Some(true), true),
        (r#"{ "menu_bar": false }"#, Some(false), false),
    ];
    for (text, chosen, is_on) in written {
        fs::write(&file, text).unwrap();
        let read = Prefs::load(&file).unwrap();
        assert_eq!(read.menu_bar, chosen, "{text}");
        assert_eq!(read.shows_a_sign_in_the_menu_bar(), is_on, "{text}");
    }
}

#[test]
fn who_never_chose_about_the_sign_keeps_no_choice_when_another_setting_is_saved() {
    let folder = tempfile::tempdir().unwrap();
    let file = folder.path().join("settings.json");
    let mut prefs = Prefs {
        sounds: false,
        ..Prefs::default()
    };
    prefs.save(&file).unwrap();
    let kept: serde_json::Value =
        serde_json::from_str(&fs::read_to_string(&file).unwrap()).unwrap();
    assert!(
        kept["menu_bar"].is_null(),
        "a later usual value reaches them"
    );
    assert_eq!(Prefs::load(&file).unwrap().menu_bar, None);
    for chosen in [true, false] {
        prefs.menu_bar = Some(chosen);
        prefs.save(&file).unwrap();
        assert_eq!(Prefs::load(&file).unwrap().menu_bar, Some(chosen));
    }
}

#[test]
fn what_stays_on_this_mac_is_counted_and_asked_unless_the_file_says_no_or_is_unclear() {
    let folder = tempfile::tempdir().unwrap();
    let file = folder.path().join("settings.json");
    fs::write(&file, r#"{ "sounds": false }"#).unwrap();
    let usual = Prefs::load(&file).unwrap();
    assert!(usual.counts_what_opens && usual.asks_what_was_in_the_way);
    fs::write(
        &file,
        r#"{ "counts_what_opens": "perhaps", "asks_what_was_in_the_way": false }"#,
    )
    .unwrap();
    let chosen = Prefs::load(&file).unwrap();
    assert!(!chosen.counts_what_opens, "an unclear word counts nothing");
    assert!(!chosen.asks_what_was_in_the_way);
}
