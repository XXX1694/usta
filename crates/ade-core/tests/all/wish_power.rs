use ade_core::wish::{self, Act, Weight};

#[test]
fn an_agent_that_reaches_for_the_sleep_of_the_mac_is_asked_about_as_a_change_of_the_mac() {
    for command in [
        "pmset -a disablesleep 1",
        "pmset disablesleep 0",
        "pmset -c sleep 0",
    ] {
        let wish = wish::of(command);
        assert_eq!(wish.acts(), [Act::ChangeMac], "{command}");
        assert!(wish.weight() >= Weight::Noticeable, "{command}");
    }
}
