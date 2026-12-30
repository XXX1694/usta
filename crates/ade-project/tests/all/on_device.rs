use std::fs;
use std::path::Path;
use std::process::Command;
use std::time::Duration;

use ade_project::{Aim, Ended, RunsOn, Signing, last_dart_change, suggest, why_it_ended};
use tempfile::TempDir;

use crate::pretend::{Pretend, Says};

const PHONE: &str = "R58N12ABCDE";
const IPHONE: &str = "00008120-000A1C2E3F40001E";
const SIMULATOR: &str = "229142E2-0000-4000-8000-000000000001";
const MANIFEST: &str = r#"<manifest xmlns:android="http://schemas.android.com/apk/res/android">
  <application android:label="Shop">
    <activity android:name=".Settings"/>
    <activity
        android:name=".MainActivity"
        android:exported="true">
      <intent-filter>
        <action android:name="android.intent.action.MAIN"/>
        <category android:name="android.intent.category.LAUNCHER"/>
      </intent-filter>
    </activity>
  </application>
</manifest>
"#;
const BUILD: &str = r#"
android {
    namespace = "com.example.shop"
    defaultConfig {
        {OUT} applicationId = "com.example.old"
        applicationId = "com.example.store"
    }
    buildTypes {
        release { applicationIdSuffix = ".live" }
        debug { applicationIdSuffix = ".debug" }
    }
}
"#;
const PROJECT: &str = "\
    PRODUCT_BUNDLE_IDENTIFIER = com.example.ShopTests;\n\
    PRODUCT_BUNDLE_IDENTIFIER = com.example.Shop;\n\
    PRODUCT_BUNDLE_IDENTIFIER = \"com.example.Shop.widget\";\n";

fn built_by() -> String {
    BUILD.replace("{OUT}", "//")
}

struct Work {
    folder: TempDir,
}

impl Work {
    fn of(files: &[(&str, &str)]) -> Self {
        let folder = tempfile::tempdir().unwrap();
        for (path, text) in files {
            let path = folder.path().join(path);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(path, text).unwrap();
        }
        Self { folder }
    }

    fn root(&self) -> &Path {
        self.folder.path()
    }

    fn line(&self, dev: Option<&str>, on: RunsOn, serial: &str) -> Option<String> {
        let apps = suggest(self.root()).unwrap().apps;
        let adb = "adb";
        apps.line(dev, Aim { on, serial, adb })
    }

    fn runs(&self, line: &str, pretend: &Path) -> (String, bool) {
        let done = Command::new("/bin/sh")
            .args(["-c", line])
            .current_dir(self.root())
            .env("PATH", format!("{}:/usr/bin:/bin", pretend.display()))
            .output()
            .unwrap();
        let said = String::from_utf8_lossy(&done.stderr).into_owned();
        (said, done.status.success())
    }
}

fn an_android_app() -> Work {
    Work::of(&[
        ("settings.gradle.kts", ""),
        ("app/build.gradle.kts", &built_by()),
        ("app/src/main/AndroidManifest.xml", MANIFEST),
    ])
}

fn an_apple_app() -> Work {
    Work::of(&[
        ("Shop.xcodeproj/project.pbxproj", PROJECT),
        (
            "Shop.xcodeproj/xcshareddata/xcschemes/Shop Dev.xcscheme",
            "",
        ),
        ("Shop.xcodeproj/xcshareddata/xcschemes/Shop.xcscheme", ""),
    ])
}

#[test]
fn flutter_runs_on_the_chosen_phone() {
    let work = Work::of(&[
        (
            "pubspec.yaml",
            "dependencies:\n  flutter:\n    sdk: flutter\n",
        ),
        ("android/app/build.gradle.kts", &built_by()),
        ("android/app/src/main/AndroidManifest.xml", MANIFEST),
    ]);
    let apps = suggest(work.root()).unwrap().apps;
    assert!(apps.is_flutter() && apps.can_run_on(RunsOn::Iphone));
    let package = apps.android.and_then(|app| app.package);
    assert_eq!(package.as_deref(), Some("com.example.store.debug"));
    assert_eq!(work.line(None, RunsOn::Android, PHONE), None);

    let line = work.line(Some("flutter run"), RunsOn::Android, PHONE);
    let line = line.unwrap();
    let pretend = Pretend::within(work.root());
    let bin = pretend.tool("flutter").on(&["run"], Says::silent()).ready();
    assert!(work.runs(&line, bin.parent().unwrap()).1);
    assert_eq!(pretend.lines(), ["flutter run -d R58N12ABCDE"]);
}

#[test]
fn android_without_flutter_is_installed_and_opened() {
    let work = an_android_app();
    let line = work.line(None, RunsOn::Android, PHONE).unwrap();
    assert_eq!(
        line,
        "ANDROID_SERIAL=R58N12ABCDE gradle installDebug && adb -s R58N12ABCDE shell am start -n \
         com.example.store.debug/com.example.shop.MainActivity"
    );
    let pretend = Pretend::within(work.root());
    let only_for_it = Says::does("[ \"$ANDROID_SERIAL\" = R58N12ABCDE ] || exit 3");
    pretend
        .tool("gradle")
        .on(&["installDebug"], only_for_it)
        .ready();
    let bin = pretend
        .tool("adb")
        .on(&["-s", PHONE, "shell", "am", "start"], Says::silent())
        .ready();
    assert!(work.runs(&line, bin.parent().unwrap()).1);
    assert_eq!(
        pretend.lines(),
        [
            "gradle installDebug",
            "adb -s R58N12ABCDE shell am start -n \
             com.example.store.debug/com.example.shop.MainActivity",
        ]
    );
}

#[test]
fn an_app_with_a_command_of_its_own_keeps_it() {
    let work = an_android_app();
    assert_eq!(work.line(Some("make run"), RunsOn::Android, PHONE), None);
    assert_eq!(work.line(None, RunsOn::Iphone, IPHONE), None);
    let web = Work::of(&[("package.json", "{}")]);
    assert_eq!(web.line(None, RunsOn::Android, PHONE), None);
}

#[test]
fn an_iphone_gets_the_app_built_installed_and_opened() {
    let work = an_apple_app();
    let line = work.line(None, RunsOn::Iphone, IPHONE).unwrap();
    let pretend = Pretend::within(work.root());
    pretend
        .tool("xcodebuild")
        .on(&["-scheme", "Shop"], Says::silent())
        .ready();
    let bin = pretend
        .tool("xcrun")
        .on(&["devicectl", "device"], Says::silent())
        .ready();
    let (said, went_well) = work.runs(&line, bin.parent().unwrap());
    assert!(went_well, "{said}");
    assert_eq!(
        pretend.lines(),
        [
            format!(
                "xcodebuild -scheme Shop -destination id={IPHONE} -derivedDataPath build build"
            ),
            format!(
                "xcrun devicectl device install app --device {IPHONE} \
                 build/Build/Products/Debug-iphoneos/Shop.app"
            ),
            format!(
                "xcrun devicectl device process launch --device {IPHONE} --terminate-existing \
                 --console com.example.Shop"
            ),
        ]
    );
}

#[test]
fn a_simulator_gets_a_build_of_its_own() {
    let work = Work::of(&[
        (
            "ios/Shop.xcodeproj/project.pbxproj",
            "PRODUCT_BUNDLE_IDENTIFIER = $(BASE).app;\n",
        ),
        ("ios/Shop.xcworkspace/contents.xcworkspacedata", ""),
    ]);
    let line = work.line(None, RunsOn::Simulator, SIMULATOR).unwrap();
    assert_eq!(
        line,
        format!(
            "cd ios && xcodebuild -workspace Shop.xcworkspace -scheme Shop -destination \
             'id={SIMULATOR}' -derivedDataPath build build && xcrun simctl install {SIMULATOR} \
             build/Build/Products/Debug-iphonesimulator/Shop.app && xcrun simctl launch --console \
             --terminate-running-process {SIMULATOR} \"$(/usr/libexec/PlistBuddy -c 'Print \
             :CFBundleIdentifier' build/Build/Products/Debug-iphonesimulator/Shop.app/Info.plist)\""
        )
    );
}

#[test]
fn a_build_that_is_not_signed_ends_the_line_and_is_understood() {
    let work = an_apple_app();
    let line = work.line(None, RunsOn::Iphone, IPHONE).unwrap();
    let pretend = Pretend::within(work.root());
    let complaint = "error: Signing for \"Shop\" requires a development team. Select a development \
                     team in the Signing & Capabilities editor.";
    let bin = pretend
        .tool("xcodebuild")
        .on(&["-scheme"], Says::failed(65, complaint))
        .ready();
    let (said, went_well) = work.runs(&line, bin.parent().unwrap());
    assert!(!went_well);
    assert_eq!(why_it_ended(&said), Ended::NotSigned(Signing::NoTeam));
    assert_eq!(pretend.lines().len(), 1, "nothing was installed");
}

#[test]
fn a_saved_dart_file_is_noticed_and_nothing_else() {
    let work = Work::of(&[("lib/src/cart.dart", ""), ("lib/notes.txt", "")]);
    let before = last_dart_change(work.root()).unwrap();
    let later = before + Duration::from_secs(5);
    let touches = |file: &str| {
        let file = fs::File::options().write(true).open(work.root().join(file));
        file.unwrap().set_modified(later).unwrap();
    };
    touches("lib/notes.txt");
    assert_eq!(last_dart_change(work.root()), Some(before));
    touches("lib/src/cart.dart");
    assert_eq!(last_dart_change(work.root()), Some(later));
    assert_eq!(last_dart_change(Path::new("/nowhere/at/all")), None);
}
