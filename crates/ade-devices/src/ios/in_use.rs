const SIMULATOR_APP: &str = "/simulator.app/contents/macos/simulator";

pub(super) fn is_in_use(commands: &str, udid: &str) -> bool {
    let udid = udid.to_ascii_lowercase();
    let its_own = format!("/devices/{udid}/");
    commands.lines().any(|command| {
        let command = command.to_ascii_lowercase();
        command.contains(SIMULATOR_APP) || command.replace(&its_own, "/").contains(&udid)
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const UDID: &str = "0A1B2C3D-2222-4AAA-8BBB-000000000002";

    #[test]
    fn its_own_processes_are_no_use_of_a_simulator_but_a_window_or_a_tool_is() {
        let own = format!(
            "launchd_sim /Users/me/Library/Developer/CoreSimulator/Devices/{UDID}/data/var/run/x\n\
             /usr/libexec/logd\n"
        );
        assert!(!is_in_use(&own, UDID));
        let window = "/Applications/Xcode.app/Contents/Developer/Applications/Simulator.app/\
                      Contents/MacOS/Simulator";
        assert!(is_in_use(&format!("{own}{window}\n"), UDID));
        let tool = format!("xcodebuild test -destination id={}", UDID.to_lowercase());
        assert!(is_in_use(&format!("{own}{tool}\n"), UDID));
        assert!(!is_in_use("axe serve --udid 77777777-2222", UDID));
    }
}
