use std::fs;
use std::path::{Path, PathBuf};

use ade_devices::app_in;

const SHOP: Option<&str> = Some("com.example.shop");
const OF_THE_END: usize = 22;

fn fixture(name: &str) -> PathBuf {
    let here = Path::new(env!("CARGO_MANIFEST_DIR"));
    here.join("tests/fixtures/build_name").join(name)
}

#[test]
fn a_build_tells_which_app_it_is() {
    for build in ["shop.apk", "shop-stored.apk", "Runner.app"] {
        assert_eq!(app_in(&fixture(build)).as_deref(), SHOP, "{build}");
    }
    let bank = app_in(&fixture("bank.apk"));
    assert_eq!(bank.as_deref(), Some("com.example.bank"));
}

#[test]
fn a_build_that_is_cut_or_spoiled_has_no_name_and_brings_nothing_down() {
    let folder = tempfile::tempdir().unwrap();
    let apk = folder.path().join("a.apk");
    let app = folder.path().join("a.app");
    fs::create_dir(&app).unwrap();
    assert_eq!(app_in(&apk), None);
    assert_eq!(app_in(&app), None);
    for (from, to) in [
        ("shop-stored.apk", apk.clone()),
        ("shop.apk", apk),
        ("Runner.app/Info.plist", app.join("Info.plist")),
    ] {
        let whole = fs::read(fixture(from)).unwrap();
        let build = if from.ends_with("apk") { &to } else { &app };
        for length in 0..=whole.len() - OF_THE_END {
            fs::write(&to, &whole[..length]).unwrap();
            assert_eq!(app_in(build), None, "{from} cut at {length}");
        }
        for at in 0..whole.len() {
            let mut spoiled = whole.clone();
            spoiled[at] ^= 0xff;
            fs::write(&to, spoiled).unwrap();
            app_in(build);
        }
    }
}
