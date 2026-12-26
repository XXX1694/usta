use std::fs;

use ade_project::{CONFIG_FILE, Config, OwnConfigs};

fn dev(command: &str) -> Config {
    let mut config = Config::default();
    config.run.dev = Some(command.to_owned());
    config
}

#[test]
fn a_config_is_of_usta_until_somebody_else_writes_it() {
    let place = tempfile::tempdir().unwrap();
    let (home, shop) = (place.path().join("home"), place.path().join("shop"));
    fs::create_dir_all(&shop).unwrap();
    let own = OwnConfigs::at(&home);
    let file = shop.join(CONFIG_FILE);
    dev("npm run dev").save(&shop).unwrap();
    assert!(!own.wrote(&file), "nobody said that Usta wrote it");

    own.remember(&shop, &dev("npm run dev")).unwrap();
    assert!(own.wrote(&file));
    assert!(!own.wrote(&shop.join("config.toml")), "another file");

    dev("npm run evil").save(&shop).unwrap();
    assert!(!own.wrote(&file), "the agent has changed it");
    own.remember(&shop, &dev("npm run evil")).unwrap();
    assert!(own.wrote(&file));
}

#[test]
fn one_project_does_not_speak_for_another() {
    let place = tempfile::tempdir().unwrap();
    let [shop, harbor] = ["shop", "harbor"].map(|name| place.path().join(name));
    let own = OwnConfigs::at(&place.path().join("home"));
    for root in [&shop, &harbor] {
        fs::create_dir_all(root).unwrap();
        dev("npm run dev").save(root).unwrap();
    }
    own.remember(&shop, &dev("npm run dev")).unwrap();
    assert!(own.wrote(&shop.join(CONFIG_FILE)));
    assert!(!own.wrote(&harbor.join(CONFIG_FILE)));
}
