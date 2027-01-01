use std::path::PathBuf;

use ade_core::{Density, LookChoice};
use ade_ui::look::{self, ActiveLook as _, Look, shelf};
use ade_ui::prefs::{self, Loaded};
use ade_ui::{ids, shortcuts};
use gpui_kit::component::ActiveTheme as _;
use gpui_kit::test::TestWindowExt as _;
use gpui_kit::{Background, Hsla, TestAppContext, VisualTestContext, px, size};

use crate::support::settings::click;
use crate::support::{cockpit, feed, frame, open, open_session, world};

fn choice(theme: Option<&str>, follows_system: bool) -> LookChoice {
    LookChoice {
        theme: theme.map(str::to_owned),
        by_day: None,
        by_night: None,
        follows_system,
        ..LookChoice::default()
    }
}

#[test]
fn every_ready_look_is_whole_and_has_a_name_of_its_own() {
    let looks = look::ready();
    let ids: Vec<&str> = looks.iter().map(|look| look.id.as_str()).collect();
    assert_eq!(
        ids,
        ["black", "graphite", "contrast", "light", "kiiz", "dala"]
    );
    let mut names: Vec<&str> = ids.iter().map(|id| look::name_of(id)).collect();
    names.sort_unstable();
    names.dedup();
    assert_eq!(names.len(), looks.len());
    let light: Vec<&str> = looks
        .iter()
        .filter(|look| !look.is_dark)
        .map(|look| look.id.as_str())
        .collect();
    assert_eq!(light, ["light", "kiiz"]);
}

#[test]
fn the_look_is_the_chosen_one_or_the_one_of_the_hour() {
    let id = |choice: &LookChoice, is_night| look::chosen(choice, is_night).id.as_str();
    assert_eq!(id(&LookChoice::default(), false), "black");
    assert_eq!(id(&choice(Some("dala"), false), false), "dala");
    assert_eq!(id(&choice(Some("from_a_later_usta"), false), true), "black");
    let follows = choice(Some("dala"), true);
    assert_eq!(
        (id(&follows, false), id(&follows, true)),
        ("light", "black")
    );
    let own = LookChoice {
        by_day: Some("kiiz".to_owned()),
        by_night: Some("graphite".to_owned()),
        ..follows
    };
    assert_eq!((id(&own, false), id(&own, true)), ("kiiz", "graphite"));
}

fn painted(cx: &mut VisualTestContext) -> Vec<Background> {
    let quads = cx.update(|window, _| window.painted_quads());
    quads.into_iter().map(|quad| quad.background).collect()
}

fn page(look: &Look) -> Hsla {
    look.ground.page
}

#[gpui_kit::test]
fn a_new_look_reaches_what_is_open(cx: &mut TestAppContext) {
    let (_, working, _, events) = world();
    let (shell, cx) = open(cx, None);
    cx.update(|window, cx| {
        look::wear(look::usual(), false, cx);
        shortcuts::bind_keys(cx);
        shortcuts::bind(&shell, window, cx);
    });
    cx.simulate_resize(size(px(1440.), px(900.)));
    feed(&shell, cx, events);
    open_session(&shell, cx, working.id);
    cx.update(|_, cx| {
        prefs::change(cx, |prefs| prefs.look.theme = Some("light".to_owned()));
    });
    frame(cx);
    let light = look::named("light").unwrap();
    assert_eq!(cx.update(|_, cx| cx.look().id.clone()), "light");
    assert_eq!(cx.update(|_, cx| cx.theme().background), page(light));
    let black = Background::from(page(look::usual()));
    assert!(!painted(cx).contains(&black), "a piece of black is left");
    let cockpit = cockpit(&shell, cx);
    cockpit.update(cx, |cockpit, cx| cockpit.show_settings(cx));
    frame(cx);
    let has = |cx: &mut VisualTestContext, id: &'static str| {
        cx.update(|window, _| window.try_find(id).is_some())
    };
    assert!(has(cx, ids::SETTINGS_THEME) && !has(cx, ids::SETTINGS_BY_DAY));
    cx.update(|_, cx| prefs::change(cx, |prefs| prefs.look.follows_system = true));
    frame(cx);
    assert!(!has(cx, ids::SETTINGS_THEME) && has(cx, ids::SETTINGS_BY_DAY));
}

#[gpui_kit::test]
fn a_chosen_accent_dyes_the_look_that_is_worn(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    cx.update(|_, cx| look::wear(look::usual(), false, cx));
    let accent = |cx: &mut VisualTestContext| cx.update(|_, cx| cx.look().accent.agent);
    let own = accent(cx);
    cx.update(|_, cx| {
        prefs::change(cx, |prefs| {
            prefs.look.accent = Some(look::accent::READY[1].to_owned());
        });
    });
    let blue = accent(cx);
    assert_ne!(blue, own);
    assert_eq!(cx.update(|_, cx| cx.theme().primary), blue);
    cx.update(|_, cx| prefs::change(cx, |prefs| prefs.look.theme = Some("light".to_owned())));
    assert_ne!(accent(cx), blue, "it is darker on a light page");
    let cockpit = cockpit(&shell, cx);
    cockpit.update(cx, |cockpit, cx| cockpit.show_settings(cx));
    frame(cx);
    cx.update(|window, _| assert!(window.try_find(ids::SETTINGS_ACCENT).is_some()));
    cx.update(|_, cx| {
        prefs::change(cx, |prefs| {
            prefs.look.accent = None;
            prefs.look.theme = None;
        });
    });
    assert_eq!(accent(cx), own);
}

#[gpui_kit::test]
fn a_font_that_this_mac_lacks_gives_way_to_the_system_one(cx: &mut TestAppContext) {
    let home = tempfile::tempdir().unwrap();
    let themes = home.path().join("themes");
    std::fs::create_dir(&themes).unwrap();
    let kesh = "name = \"Кеш\"\n[font]\nui = \"Kesh Sans\"\n";
    std::fs::write(themes.join("kesh.toml"), kesh).unwrap();
    let (shell, cx) = open(cx, None);
    let settings = home.path().join("settings.json");
    cx.update(|_, cx| {
        look::wear(look::usual(), false, cx);
        prefs::install(Loaded::read(Some(settings)), cx);
        prefs::change(cx, |prefs| prefs.look.theme = Some("own:kesh".to_owned()));
    });
    let cockpit = cockpit(&shell, cx);
    cockpit.update(cx, |cockpit, cx| cockpit.show_settings(cx));
    let choose = |font: Option<&str>, cx: &mut VisualTestContext| {
        cx.update(|_, cx| {
            prefs::change(cx, |prefs| prefs.look.font = font.map(str::to_owned));
        });
        frame(cx);
        cx.update(|window, cx| {
            let button = window.find(ids::SETTINGS_FONT);
            let shown = button.label().unwrap_or_default().to_owned();
            (shown, cx.look().fonts.words.clone())
        })
    };
    let worn = |name: &str| Some(name.to_owned());
    let of_the_theme = choose(None, cx);
    assert_eq!(
        of_the_theme,
        ("As in the theme, Kesh Sans".to_owned(), None),
        "the system one stands in"
    );
    let foreign = choose(Some("Somebody Sans"), cx);
    assert_eq!(foreign, ("Somebody Sans".to_owned(), None));
    let serif = choose(Some("New York"), cx);
    assert_eq!(serif, ("New York".to_owned(), worn("New York")));
    let family = cx.update(|_, cx| cx.theme().font_family.to_string());
    assert_eq!(family, ".AppleSystemUIFontSerif");
    let file = cx.update(|_, cx| cx.look().written("Кеш", Density::Usual));
    assert!(file.contains("ui = \"New York\""), "{file}");
    assert_eq!(choose(Some("system"), cx).1, worn("system"));
}

#[gpui_kit::test]
fn a_theme_of_ones_own_is_worn_and_stays_when_its_file_breaks(cx: &mut TestAppContext) {
    let home = tempfile::tempdir().unwrap();
    let themes = home.path().join("themes");
    let file = themes.join("kesh.toml");
    std::fs::create_dir(&themes).unwrap();
    let kesh = "name = \"Кеш\"\nbase = \"light\"\n[ground]\npage = \"#fff8f0\"\n";
    std::fs::write(&file, kesh).unwrap();
    let (shell, cx) = open(cx, None);
    let settings = home.path().join("settings.json");
    cx.update(|_, cx| {
        look::wear(look::usual(), false, cx);
        prefs::install(Loaded::read(Some(settings)), cx);
        prefs::change(cx, |prefs| prefs.look.theme = Some("own:kesh".to_owned()));
    });
    let worn = |cx: &mut VisualTestContext| {
        cx.update(|_, cx| (cx.look().id.clone(), cx.theme().background))
    };
    let own = worn(cx);
    assert_eq!(own.0, "own:kesh");
    assert_ne!(own.1, page(look::named("light").unwrap()));

    std::fs::write(&file, "name = \"Кеш\"\n[ground]\npage = \"#fff8\"\n").unwrap();
    cx.update(|_, cx| shelf::look_again(cx));
    frame(cx);
    assert_eq!(worn(cx), own, "the last look stays");

    std::fs::write(&file, kesh.replace("#fff8f0", "#f0f8ff")).unwrap();
    cx.update(|_, cx| shelf::look_again(cx));
    let cockpit = cockpit(&shell, cx);
    cockpit.update(cx, |cockpit, cx| cockpit.show_settings(cx));
    frame(cx);
    assert_ne!(worn(cx), own, "the mended file is worn at once");
    cx.update(|window, _| {
        for id in [ids::SETTINGS_ADD_THEME, ids::SETTINGS_SAVE_THEME] {
            assert!(window.try_find(id).is_some(), "{id}");
        }
    });
}

#[gpui_kit::test]
fn settings_lead_to_the_themes_of_the_community(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    cx.update(|_, cx| look::wear(look::usual(), false, cx));
    cx.simulate_resize(size(px(1000.), px(4000.)));
    let cockpit = cockpit(&shell, cx);
    cockpit.update(cx, |cockpit, cx| cockpit.show_settings(cx));
    frame(cx);
    let link = cx.update(|window, _| window.find(ids::SETTINGS_COMMUNITY_THEMES));
    assert_eq!(link.label(), Some("Community themes"));
    assert_eq!(cx.opened_url(), None);
    click(ids::SETTINGS_COMMUNITY_THEMES, cx);
    let page = cx.opened_url().unwrap();
    assert_eq!(page, look::community::PAGE);
    let within = page.strip_prefix(env!("CARGO_PKG_REPOSITORY")).unwrap();
    let within = within.strip_prefix("/tree/").unwrap();
    let (branch, folder) = within.split_once('/').unwrap();
    assert_eq!(branch, "HEAD", "the default branch, whatever it is called");
    let rules = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let rules = rules.join(folder).join("README.md");
    assert!(rules.is_file(), "{rules:?} says how to send a theme");
}

fn gallery() -> Vec<PathBuf> {
    let folder = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../themes");
    let files = std::fs::read_dir(folder).unwrap().flatten();
    let files = files.map(|entry| entry.path());
    let mut themes: Vec<PathBuf> = files
        .filter(|file| file.extension().is_some_and(|kind| kind == "toml"))
        .collect();
    themes.sort();
    themes
}

fn with_tight_rows(home: &std::path::Path, cx: &mut VisualTestContext) {
    let settings = home.join("settings.json");
    cx.update(|_, cx| {
        look::wear(look::usual(), false, cx);
        prefs::install(Loaded::read(Some(settings)), cx);
        prefs::change(cx, |prefs| prefs.density = Density::Tight);
    });
}

fn added(theme: PathBuf, cx: &mut VisualTestContext) -> (String, usize, Density) {
    cx.update(|_, cx| shelf::add(theme, cx, |added, _| assert_eq!(added, Ok(()))));
    cx.run_until_parked();
    cx.update(|_, cx| {
        let look = cx.look();
        let fonts = look.fonts.asked().count();
        (look.id.clone(), fonts, prefs::read(cx).density)
    })
}

#[gpui_kit::test]
fn a_theme_of_the_gallery_brings_colours_and_leaves_the_density_and_the_font(
    cx: &mut TestAppContext,
) {
    let home = tempfile::tempdir().unwrap();
    let (_shell, cx) = open(cx, None);
    with_tight_rows(home.path(), cx);
    let themes = gallery();
    assert!(themes.len() >= 3, "{themes:?}");
    for theme in themes {
        let stem = theme.file_stem().unwrap().to_string_lossy().into_owned();
        let worn = added(theme, cx);
        let asked = (format!("own:{stem}"), 0, Density::Tight);
        assert_eq!(worn, asked, "worn at once, no font, the rows as they were");
    }
}

#[gpui_kit::test]
fn a_theme_of_ones_own_brings_the_density_it_names_and_another_leaves_it(cx: &mut TestAppContext) {
    let home = tempfile::tempdir().unwrap();
    let given = tempfile::tempdir().unwrap();
    let plain = given.path().join("plain.toml");
    let airy = given.path().join("airy.toml");
    std::fs::write(&plain, "name = \"Plain\"\nbase = \"light\"\n").unwrap();
    std::fs::write(&airy, "name = \"Airy\"\n[pace]\ndensity = \"roomy\"\n").unwrap();
    let (_shell, cx) = open(cx, None);
    with_tight_rows(home.path(), cx);
    let worn = added(plain, cx);
    assert_eq!(worn, ("own:plain".to_owned(), 0, Density::Tight));
    let worn = added(airy, cx);
    assert_eq!(worn, ("own:airy".to_owned(), 0, Density::Roomy));
}
