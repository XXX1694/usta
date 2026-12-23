#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::fs;

use ade_core::{Effort, ModelChoice, PermissionMode, Prefs, PrefsError};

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
    let chosen = Prefs {
        option_as_meta: false,
        terminal_font_size: 15.0,
        system_notifications: false,
        allow_device_tools: true,
        default_mode: PermissionMode::Plan,
        default_model: ModelChoice::Haiku,
        default_effort: Effort::Xhigh,
        orchestrator: false,
        team_by_size: true,
        compact_at: Some(200_000),
        reduce_motion: Some(true),
        look_for_releases: false,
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
