use super::*;

use std::os::unix::fs::PermissionsExt;
use std::path::Path;
use std::time::{Duration, Instant};

use ade_core::Program;
use serde_json::json;

#[test]
fn what_changes_a_phone_is_refused() {
    for command in [
        "adb -s R58N12ABCDE uninstall com.example.shop",
        "adb -s R58N12ABCDE install -r app-debug.apk",
        "adb -s 192.168.1.20:5555 shell pm clear com.example.shop",
        "~/Library/Android/sdk/platform-tools/adb -d reboot recovery",
        "cd app && adb -s R58N12ABCDE shell rm -rf /sdcard/DCIM",
        "adb shell am broadcast -a android.intent.action.MASTER_CLEAR",
        "xcrun devicectl device uninstall app --device 00008120-000A1C2E3F40001E com.x",
        "xcrun devicectl device install app --device 00008120-000A1C2E3F40001E a.app",
        "flutter run -d 00008120-000A1C2E3F40001E",
        "flutter run -d R58N12ABCDE",
        "flutter install -d 192.168.1.20:5555",
        "ANDROID_SERIAL=R58N12ABCDE adb install app-debug.apk",
        "fastboot erase userdata",
        "sudo adb -s R58N12ABCDE shell input tap 1 2",
        "adb -s R58N12ABCDE shell am start -n com.example.shop/.Main",
        "adb -s R58N12ABCDE shell monkey -p com.example.shop 1",
        "adb -s R58N12ABCDE shell content query --uri content://sms",
        "adb -s R58N12ABCDE shell svc wifi disable",
        "adb -s R58N12ABCDE shell cmd statusbar expand-notifications",
        "adb -s R58N12ABCDE exec-out screencap -p > a.png",
        "(printf f; sleep 2) | /Applications/Usta.app/Contents/MacOS/Usta --iphone-screen 00008120-000A1C2E3F40001E x",
        "sh -c 'Usta --iphone-screen 00008120-000A1C2E3F40001E x > a'",
        "adb -s R58N12ABCDE shell screenrecord /sdcard/a.mp4",
        "adb -s R58N12ABCDE pull /sdcard/DCIM",
        "adb -s R58N12ABCDE shell",
        "adb -s R58N12ABCDE shell 'getprop; input tap 1 2'",
        "adb -s R58N12ABCDE shell \"getprop > /sdcard/a\"",
        "adb -s R58N12ABCDE logcat -c",
        "adb -d shell input keyevent 26",
        "adb -sR58N12ABCDE push a /sdcard",
        "export ANDROID_SERIAL=R58N12ABCDE\nadb shell input tap 1 2",
        "export ANDROID_SERIAL=R58N12ABCDE && cd app && adb install a.apk",
        "PHONE=R58N12ABCDE; adb -s $PHONE install a.apk",
        "bash -lc 'adb -s R58N12ABCDE install a.apk'",
        "find . -name '*.apk' -exec adb -s R58N12ABCDE install {} \\;",
        "if true; then adb -s R58N12ABCDE uninstall com.x; fi",
        "echo $(adb -s R58N12ABCDE uninstall com.x)",
        "fvm flutter run --device-id=R58N12ABCDE",
        "nohup flutter run -d R58N12ABCDE > run.log 2>&1 &",
        "ANDROID_SERIAL=R58N12ABCDE ./gradlew installDebug",
        "npx react-native run-android --deviceId=R58N12ABCDE",
        "flutter test integration_test -d R58N12ABCDE",
        "xcodebuild test -scheme Shop -destination 'platform=iOS,name=iPhone'",
        "xcodebuild -scheme Shop -destination id=00008120-000A1C2E3F40001E test",
        "ideviceinstaller -i a.ipa",
        "idevicerestore -e latest.ipsw",
        "cfgutil erase",
    ] {
        assert_eq!(harm_of(command), Some(Harm::ToAPhone), "{command}");
    }
}

#[test]
fn a_change_without_a_name_is_asked_to_name_the_emulator() {
    for command in [
        "adb install a.apk",
        "adb shell pm clear com.example.shop",
        "adb -s $SERIAL shell input tap 1 2",
        "adb -s \"$(adb devices | tail -1 | cut -f1)\" install a.apk",
        "S=emulator-5554; for S in $(cat all); do adb -s $S install a.apk; done",
        "export ANDROID_SERIAL=$(cat serial); adb shell input tap 1 2",
        "adb -t 3 install a.apk",
    ] {
        assert_eq!(harm_of(command), Some(Harm::ToWhateverIsThere), "{command}");
    }
}

#[test]
fn emulators_and_reading_pass() {
    for command in [
        "adb -s emulator-5554 install -r app-debug.apk",
        "adb -s emulator-5554 shell pm clear com.example.shop",
        "adb -e install app-debug.apk",
        "ANDROID_SERIAL=emulator-5554 adb install app-debug.apk",
        "adb shell getprop ro.build.version.release",
        "adb devices -l",
        "adb -s R58N12ABCDE logcat -d",
        "xcrun devicectl list devices",
        "xcrun simctl uninstall 1234 com.example.shop",
        "flutter run -d chrome",
        "flutter run -d 8C5F2A10-1111-2222-3333-444455556666",
        "flutter run -d emulator-5554",
        "adb kill-server && adb start-server",
        "./gradlew assembleDebug testDebugUnitTest",
        "./gradlew installDist",
        "ANDROID_SERIAL=emulator-5554 ./gradlew installDebug",
        "flutter pub run build_runner build",
        "flutter test",
        "flutter build apk --debug",
        "npx expo start",
        "npx react-native run-ios --simulator='iPhone 16'",
        "xcodebuild test -destination 'platform=iOS Simulator,name=iPhone 16'",
        "xcodebuild build -destination generic/platform=iOS",
        "ios-deploy -c",
        "grep fastboot.md README.md",
        "rg \"adb install\"",
        "rg 'adb -s R58N12ABCDE install' docs",
        "git commit -m \"docs: say adb install; fastboot flash is not for agents\"",
        "git commit -F - <<'EOF'\nfix: adb -s R58N12ABCDE install\nEOF",
        "echo adb install a.apk",
        "ls # adb install",
        "which adb fastboot flutter",
        "adb -s R58N12ABCDE get-state",
        "adb -s R58N12ABCDE logcat -d -v time > log.txt 2>&1",
        "adb -s R58N12ABCDE logcat -vtime -bcrash -d",
        "adb -s R58N12ABCDE shell getprop ro.product.model | tr -d '\\r'",
        "adb -s $SERIAL shell pidof com.example.shop",
        "adb -d shell getprop",
        "S=emulator-5554; adb -s $S install a.apk",
        "export ANDROID_SERIAL=emulator-5554; adb install a.apk; adb shell input tap 1 2",
    ] {
        assert_eq!(harm_of(command), None, "{command}");
    }
}

const UNTIL_IT_ANSWERS: Duration = Duration::from_secs(120);

fn program(folder: &Path, name: &str, says: &str) -> Program {
    let path = folder.join(name);
    std::fs::write(&path, format!("#!/bin/sh\necho '{says}'\n")).unwrap();
    std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o755)).unwrap();
    Program::at(path)
}

#[tokio::test]
async fn a_command_that_names_nothing_stops_only_while_a_phone_is_plugged_in() {
    const NONE: &str = "List of devices attached\nemulator-5554\tdevice\n";
    const ONE: &str = "List of devices attached\nemulator-5554\tdevice\nR58N12ABCDE\tdevice\n";
    const WIRE: &str = "+-o Root  <class IORegistryEntry>\n  +-o iPhone@01100000  <class IOUSB>";
    let folder = tempfile::tempdir().unwrap();
    let place = folder.path();
    let bare = Sockets {
        looks_for: UNTIL_IT_ANSWERS,
        ..Sockets::default()
    };
    let quiet = Sockets {
        adb: Some(program(place, "adb-none", NONE)),
        ioreg: Some(program(place, "ioreg-none", "+-o Root")),
        ..bare.clone()
    };
    let android = Sockets {
        adb: Some(program(place, "adb-one", ONE)),
        ..bare.clone()
    };
    let iphone = Sockets {
        ioreg: Some(program(place, "ioreg-one", WIRE)),
        ..quiet.clone()
    };
    for (command, waits_for_an_iphone) in [
        ("flutter run", true),
        ("cd app && fvm flutter run --flavor dev", true),
        ("flutter run -d iphone16", true),
        ("flutter drive --target=test_driver/app.dart", true),
        ("npx expo run:ios", true),
        ("./gradlew :app:installDebug", false),
        ("./gradlew connectedAndroidTest", false),
        ("npx react-native run-android", false),
        ("adb shell input tap 1 2", false),
        ("adb pull /sdcard/DCIM", false),
        ("adb exec-out screencap -p > a.png", false),
    ] {
        let input = json!({ "command": command });
        for (sockets, stops) in [
            (&bare, false),
            (&quiet, false),
            (&android, true),
            (&iphone, waits_for_an_iphone),
        ] {
            let told = verdict(&input, sockets).await;
            assert_eq!(told.is_some(), stops, "{command} {sockets:?}");
        }
    }
    let named = json!({ "command": "flutter run -d emulator-5554" });
    assert_eq!(verdict(&named, &android).await, None);
}

#[tokio::test]
async fn programs_that_do_not_answer_count_as_a_phone_before_the_hook_gives_up() {
    const THE_HOOK_WAITS: Duration = Duration::from_secs(2);
    let folder = tempfile::tempdir().unwrap();
    let silent = folder.path().join("adb");
    std::fs::write(&silent, "#!/bin/sh\nsleep 30\n").unwrap();
    std::fs::set_permissions(&silent, std::fs::Permissions::from_mode(0o755)).unwrap();
    let sockets = Sockets {
        adb: Some(Program::at(silent.clone())),
        ioreg: Some(Program::at(silent)),
        ..Sockets::default()
    };
    let input = json!({ "command": "flutter run" });
    let since = Instant::now();
    assert!(verdict(&input, &sockets).await.is_some());
    assert!(since.elapsed() < THE_HOOK_WAITS);
}
