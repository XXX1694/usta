use super::{Aim, Harm, Plug, aimed_at, does};
use crate::shell_parts::name_of;

const CARDINALS: [usize; 2] = [25, 40];
const SHORTEST_SERIAL: usize = 8;
const SIMULATOR: usize = 36;
const MODELS: [&str; 4] = ["iphone", "ipad", "pixel", "galaxy"];
const NO_PHONES: [&str; 6] = ["chrome", "edge", "linux", "macos", "web-server", "windows"];
const OF_A_BUNDLE: &str = "dist";
const OF_GIT: &str = "hook";
const NAMES_A_DEVICE: [&str; 6] = [
    "-d",
    "--device",
    "--device-id",
    "--deviceid",
    "--target",
    "--udid",
];

fn device_in(args: &[String]) -> Option<&str> {
    let mut words = args.iter().enumerate();
    words.find_map(|(at, word)| {
        let lowered = word.to_lowercase();
        if NAMES_A_DEVICE.contains(&lowered.as_str()) {
            return args.get(at + 1).map(String::as_str);
        }
        let (name, value) = word.split_once('=').unwrap_or((word, ""));
        match NAMES_A_DEVICE.contains(&name.to_lowercase().as_str()) {
            true => Some(value),
            false => word.strip_prefix("-d").filter(|_| !word.contains('=')),
        }
    })
}

fn deeds(args: &[String]) -> Vec<&str> {
    let mut deeds = Vec::new();
    let mut words = args.iter();
    while let Some(word) = words.next() {
        if NAMES_A_DEVICE.contains(&word.to_lowercase().as_str()) {
            words.next();
        } else if !word.starts_with('-') {
            deeds.push(word.as_str());
        }
    }
    deeds
}

fn harm_by_name(on: Option<&str>, plug: Plug) -> Option<Harm> {
    let Some(on) = on.map(str::to_lowercase) else {
        return Some(Harm::ToOneThatIsPluggedIn(plug));
    };
    let is_elsewhere =
        on.starts_with("emulator-") || NO_PHONES.contains(&on.as_str()) || is_a_simulator(&on);
    match () {
        () if is_elsewhere => None,
        () if is_an_iphone(&on) || is_an_android(&on) => Some(Harm::ToAPhone),
        () => Some(Harm::ToOneThatIsPluggedIn(plug)),
    }
}

pub(super) fn by_flutter(args: &[String]) -> Option<Harm> {
    let deeds = deeds(args);
    let first = deeds.first().copied().unwrap_or_default();
    let is_on_a_device = ["integration_test", "test_driver"];
    let tests = || {
        let is_one = |word: &&str| is_on_a_device.iter().any(|folder| word.contains(folder));
        deeds.iter().any(is_one)
    };
    let goes = matches!(first, "run" | "install" | "drive") || (first == "test" && tests());
    goes.then(|| harm_by_name(device_in(args), Plug::Any))?
}

fn puts_on_a_device(task: &str) -> bool {
    let name = task.rsplit(':').next().unwrap_or(task).to_lowercase();
    let installs = ["install", "uninstall"].iter().any(|deed| {
        let of = name.strip_prefix(deed);
        of.is_some_and(|of| !(of.is_empty() || of.ends_with(OF_A_BUNDLE) || of.contains(OF_GIT)))
    });
    let tests = name.starts_with("connected") || name == "devicecheck";
    installs || tests || name.ends_with("deviceandroidtest")
}

pub(super) fn by_gradle(args: &[String], serial: Option<&str>) -> Option<Harm> {
    let mut tasks = args.iter().filter(|word| !word.starts_with('-'));
    if !tasks.any(|task| puts_on_a_device(task)) {
        return None;
    }
    match serial.map_or(Aim::Nothing, aimed_at) {
        Aim::Emulator => None,
        Aim::Phone => Some(Harm::ToAPhone),
        Aim::Hidden => Some(Harm::ToWhateverIsThere),
        Aim::Nothing => Some(Harm::ToOneThatIsPluggedIn(Plug::Android)),
    }
}

pub(super) fn by_a_kit(args: &[String]) -> Option<Harm> {
    let said: Vec<String> = deeds(args).iter().map(|word| word.to_lowercase()).collect();
    let said = said.join(" ").replace([':', '-'], " ");
    let plug = match () {
        () if said.contains("run android") => Plug::Android,
        () if said.contains("run ios") => Plug::Any,
        () => return None,
    };
    let is_for_a_simulator = args.iter().any(|word| word.starts_with("--simulator"));
    (!is_for_a_simulator).then(|| harm_by_name(device_in(args), plug))?
}

pub(super) fn by_xcodebuild(args: &[String]) -> Option<Harm> {
    let tests = does(&["test", "test-without-building"], args);
    let mut places = args.iter().filter(|word| word.contains('='));
    let is_a_phone = |word: &String| {
        let word = word.to_lowercase();
        let mut parts = word.split(',');
        let is_ios = parts.clone().any(|part| part == "platform=ios");
        is_ios || parts.any(|part| part.strip_prefix("id=").is_some_and(is_an_iphone))
    };
    (tests && places.any(is_a_phone)).then_some(Harm::ToAPhone)
}

pub(super) fn is_a_kit(name: &str) -> bool {
    matches!(
        name,
        "react-native" | "expo" | "cap" | "ionic" | "cordova" | "ns"
    )
}

pub(super) fn only_knows_phones(name: &str, args: &[String]) -> bool {
    let looks = ["-l", "-c", "list", "--detect", "--list"];
    let is_a_look = args.iter().any(|word| looks.contains(&word.as_str()));
    let is_one = matches!(
        name_of(name).as_str(),
        "ideviceinstaller" | "ios-deploy" | "idevicerestore" | "idevicediagnostics" | "cfgutil"
    );
    is_one && !is_a_look
}

fn is_a_simulator(id: &str) -> bool {
    id.len() == SIMULATOR && is_hexadecimal(id)
}

fn is_hexadecimal(id: &str) -> bool {
    id.chars()
        .all(|letter| letter.is_ascii_hexdigit() || letter == '-')
}

fn is_an_android(id: &str) -> bool {
    let is_a_model = MODELS.iter().any(|model| id.starts_with(model));
    let is_a_serial = id.len() >= SHORTEST_SERIAL
        && id.chars().all(|letter| letter.is_ascii_alphanumeric())
        && id.chars().any(|letter| letter.is_ascii_digit());
    id.starts_with("adb-") || id.contains(':') || (is_a_serial && !is_a_model)
}

fn is_an_iphone(id: &str) -> bool {
    CARDINALS.contains(&id.len()) && is_hexadecimal(id)
}
