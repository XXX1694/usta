use super::*;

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
        "flutter run -d iphone16",
        "flutter run -d 8C5F2A10-1111-2222-3333-444455556666",
        "flutter run -d emulator-5554",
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
