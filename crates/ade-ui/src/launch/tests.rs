use super::*;

fn parse(args: &[&str]) -> Result<Launch> {
    Launch::from_args(args.iter().map(|arg| (*arg).to_owned()))
}

#[test]
fn a_window_with_its_own_data_never_reads_the_home_of_the_person() {
    let own = parse(&["--data", "/tmp/usta/test.db"]).unwrap_or_default();
    let person = own.person().map(|person| (person.home, person.config));
    assert_eq!(person, Some((PathBuf::from("/tmp/usta/person"), None)));
    for alone in ["--demo", "--smoke", "--gallery"] {
        let launch = parse(&[alone]).unwrap_or_default();
        assert_eq!(launch.person(), None, "{alone}");
    }
}

#[test]
fn flags_choose_the_feed_and_the_store() {
    let plain = parse(&[]).unwrap_or_default();
    assert!(!plain.demo && !plain.smoke);
    assert_eq!(plain.store_path(), storage::default_path());

    let smoke = parse(&["--smoke"]).unwrap_or_default();
    assert!(smoke.smoke);
    assert_eq!(smoke.store_path(), None);

    let kept = parse(&["--smoke", "--data", "/tmp/usta/test.db"]).unwrap_or_default();
    assert_eq!(kept.store_path(), Some(PathBuf::from("/tmp/usta/test.db")));

    let demo = parse(&["--demo", "--data", "/tmp/usta/test.db"]).unwrap_or_default();
    assert!(demo.demo);
    assert_eq!(demo.store_path(), None);

    let opened = parse(&["/work/harbor_app", "--demo", "."]).unwrap_or_default();
    assert_eq!(
        opened.projects,
        [PathBuf::from("/work/harbor_app"), PathBuf::from(".")]
    );

    assert_eq!(smoke.bridge_home(), None);
    assert_eq!(kept.bridge_home(), None);
    assert_eq!(demo.bridge_home(), None);
    let own = parse(&["--data", "/tmp/usta/test.db"]).unwrap_or_default();
    assert_eq!(own.bridge_home(), Some(PathBuf::from("/tmp/usta")));
    assert_eq!(
        plain.bridge_home(),
        storage::default_path().map(|store| storage::home_of(&store))
    );

    assert_eq!(
        own.worktrees_home(),
        Some(PathBuf::from("/tmp/usta/worktrees"))
    );
    assert_eq!(smoke.worktrees_home(), None);
    assert_eq!(
        own.journal_folder(),
        Some(PathBuf::from("/tmp/usta/usta-logs"))
    );
    assert!(
        plain
            .journal_folder()
            .is_none_or(|folder| folder.ends_with("Library/Logs/Usta"))
    );
    for quiet in [&smoke, &kept, &demo] {
        assert_eq!(quiet.journal_folder(), None);
    }
    assert!(
        plain
            .worktrees_home()
            .is_none_or(|home| home.ends_with(".ade/worktrees"))
    );
    assert_eq!(
        own.prefs_file(),
        Some(PathBuf::from("/tmp/usta/settings.json"))
    );
    assert_eq!(smoke.prefs_file(), None);
    assert_eq!(kept.prefs_file(), None);
    assert_eq!(demo.prefs_file(), None);
    assert!(parse(&["--data"]).is_err());
    assert!(parse(&["--verbose"]).is_err());
}

#[test]
fn a_scene_is_a_demo_and_touches_nothing_of_the_person() {
    let staged = parse(&["--demo", "--scene", "permission-edit"]).unwrap_or_default();
    assert_eq!(staged.scene, Some(Scene::PermissionEdit));
    let alone = parse(&["--scene", "home", "--data", "/tmp/usta/test.db"]).unwrap_or_default();
    assert!(alone.demo);
    assert_eq!(alone.store_path(), None);
    assert_eq!(alone.bridge_home(), None);
    assert_eq!(alone.prefs_file(), None);
    assert_eq!(alone.worktrees_home(), None);
    assert_eq!(alone.journal_folder(), None);
    assert!(parse(&["--scene"]).is_err());
    assert!(parse(&["--scene", "nowhere"]).is_err());
}

#[test]
fn a_new_version_shows_that_it_begins_before_it_is_put_in_place() {
    let begins = parse(&[ade_release::BEGINS]).unwrap_or_default();
    assert!(begins.only_begins);
    assert!(crate::run(begins).is_ok(), "and opens nothing");
}

#[test]
fn the_gallery_reads_and_writes_nothing() {
    let gallery = parse(&["--gallery", "--data", "/tmp/usta/test.db"]).unwrap_or_default();
    assert!(gallery.gallery);
    assert_eq!(gallery.store_path(), None);
    assert_eq!(gallery.bridge_home(), None);
    assert_eq!(gallery.worktrees_home(), None);
    assert_eq!(gallery.journal_folder(), None);
    assert_eq!(gallery.prefs_file(), None);
}

#[test]
fn the_screen_helper_mode_needs_a_simulator_and_a_port() {
    let helping = parse(&["--simulator-screen", "udid", "port"]).unwrap_or_default();
    assert_eq!(
        helping.screen,
        Some(Screening::Simulator {
            udid: "udid".to_owned(),
            port: "port".to_owned(),
        })
    );
    assert_eq!(parse(&[]).unwrap_or_default().screen, None);
    assert!(parse(&["--simulator-screen", "udid"]).is_err());
}

#[test]
fn the_iphone_helper_mode_takes_any_name_of_a_phone() {
    let helping = parse(&["--iphone-screen", "udid", "--my phone"]).unwrap_or_default();
    let udid = "udid".to_owned();
    let name = "--my phone".to_owned();
    assert_eq!(helping.screen, Some(Screening::Iphone { udid, name }));
    assert!(parse(&["--iphone-screen", "udid"]).is_err());
}

#[test]
fn the_pasteboard_door_needs_a_board_a_count_and_a_folder() {
    let asked = parse(&["--read-pasteboard", "drag", "7", "/tmp/usta"]).unwrap_or_default();
    assert_eq!(
        asked.fetch,
        Some(Board {
            name: "drag".to_owned(),
            written: 7,
            folder: PathBuf::from("/tmp/usta"),
        })
    );
    assert!(parse(&["--read-pasteboard", "drag", "7"]).is_err());
    assert!(parse(&["--read-pasteboard", "drag", "new", "/tmp/usta"]).is_err());
}

#[test]
fn the_tool_server_mode_needs_a_home_and_a_session() {
    let proxying = parse(&["--mcp", "--home", "/tmp/usta", "--session", "s-1"]).unwrap_or_default();
    assert_eq!(
        proxying.proxy,
        Some(Proxying {
            home: PathBuf::from("/tmp/usta"),
            session: "s-1".to_owned(),
        })
    );
    assert_eq!(parse(&[]).unwrap_or_default().proxy, None);
    assert!(parse(&["--mcp"]).is_err());
    assert!(parse(&["--mcp", "--home", "/tmp/usta"]).is_err());
    assert!(parse(&["--mcp", "--session", "s-1", "--home"]).is_err());
}

#[test]
fn the_sign_of_the_menu_bar_is_told_whether_it_is_shown_and_a_window_where_to_stand() {
    let lit = parse(&["--menu-bar", "shown", "--data", "/tmp/usta/test.db"]).unwrap_or_default();
    assert_eq!(lit.lamp, Some(Lit::Shown));
    assert_eq!(
        lit.prefs_file(),
        Some(PathBuf::from("/tmp/usta/settings.json"))
    );
    let unseen = parse(&["--menu-bar", "unseen"]).unwrap_or_default();
    assert_eq!(unseen.lamp, Some(Lit::Unseen));
    assert!(parse(&["--menu-bar"]).is_err());
    assert!(parse(&["--menu-bar", "loud"]).is_err());
    assert_eq!(parse(&[]).unwrap_or_default().lamp, None);
    let id = SessionId::new();
    let shown = parse(&["--show", &id.to_string()]).unwrap_or_default();
    assert_eq!(shown.shows, Some(id));
    assert!(parse(&["--show"]).is_err());
    assert!(parse(&["--show", "a session"]).is_err());
}
