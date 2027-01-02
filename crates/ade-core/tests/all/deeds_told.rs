use ade_core::deeds::{self, Named, Tense};
use ade_words::Tongue;

#[test]
fn a_step_on_a_device_is_told_without_a_word_of_english() {
    let _here = ade_words::here(ade_words::Tongue::Russian);
    for (action, detail, words) in [
        ("swipe", "up", "Смахнул вверх"),
        ("swipe", "540, 1600 to 540, 400", "Смахнул вверх"),
        ("type", "password ••••", "Ввёл пароль ••••"),
        ("type", "text", "Ввёл текст"),
        (
            "verify_finish",
            "4 passed, 1 failed",
            "Закончил проверку: прошло\u{a0}4, не\u{a0}прошло\u{a0}1",
        ),
    ] {
        assert_eq!(deeds::told_step(action, detail), words);
    }
}

#[test]
fn a_deed_names_its_device_in_the_tongue_of_the_window() {
    let tap = Named::from("Turn on Wi-Fi").on("on", "Pixel 9 Pro");
    let read = Named::from("the screen").on("of", "Pixel 9 Pro");
    let typed = Named::from("into Email").on("on", "the web page");
    let alone = Named::from("Turn on Wi-Fi");
    let deeds = [
        ("usta: device_tap", &tap),
        ("usta: get_accessibility_tree", &read),
        ("usta: device_type", &typed),
        ("usta: device_tap", &alone),
    ];
    let said = || deeds.map(|(tool, named)| deeds::say_named(tool, Tense::Done, Some(named)));
    assert_eq!(
        said(),
        [
            "Tapped Turn on Wi-Fi on Pixel 9 Pro",
            "Read the screen of Pixel 9 Pro",
            "Typed into Email on the web page",
            "Tapped Turn on Wi-Fi"
        ]
    );
    let _here = ade_words::here(ade_words::Tongue::Russian);
    assert_eq!(
        said(),
        [
            "Нажал на Turn on Wi-Fi на Pixel 9 Pro",
            "Прочитал экран на Pixel 9 Pro",
            "Ввёл в поле «Email» на веб-странице",
            "Нажал на Turn on Wi-Fi"
        ]
    );
    let _here = ade_words::here(ade_words::Tongue::Kazakh);
    assert_eq!(
        said(),
        [
            "Түртті: Turn on Wi-Fi (Pixel 9 Pro)",
            "Экранды оқыды (Pixel 9 Pro)",
            "«Email» өрісіне терді (веб-бетте)",
            "Түртті: Turn on Wi-Fi"
        ]
    );
}

#[test]
fn the_name_of_a_device_keeps_its_first_letter_in_every_tongue() {
    let whats = ["the screen", "into Email", "text", "Settings", "up"];
    for tongue in Tongue::ALL {
        let _here = ade_words::here(tongue);
        for device in ["iPhone 17 Pro", "iPad mini", "my phone", "an iOS simulator"] {
            let shown = match device {
                "an iOS simulator" => "iOS",
                name => name,
            };
            for deed in &deeds::OURS {
                let tool = format!("usta: {}", deed.tool);
                for what in whats {
                    for tense in [Tense::Asked, Tense::Running, Tense::Done] {
                        let named = Named::from(what).on("on", device);
                        let said = deeds::say_named(&tool, tense, Some(&named));
                        assert!(said.contains(shown), "{tongue:?}: {said}");
                    }
                }
            }
        }
    }
    let _here = ade_words::here(Tongue::Kazakh);
    let typed = Named::from("into Email").on("on", "iPhone 17 Pro");
    assert_eq!(
        deeds::say_named("usta: device_type", Tense::Done, Some(&typed)),
        "«Email» өрісіне терді (iPhone 17 Pro)"
    );
}

#[test]
fn only_what_usta_itself_says_is_translated() {
    let said = |tool: &str, named: &str| {
        let tool = format!("usta: {tool}");
        deeds::say(&tool, Tense::Done, Some(named))
    };
    let _here = ade_words::here(Tongue::Russian);
    for name in ["Settings", "Photos", "Messages", "up", "left"] {
        assert_eq!(said("device_tap", name), format!("Нажал на {name}"));
        assert_eq!(said("device_type", name), format!("Ввёл {name}"));
        assert!(said("verify_check", name).contains(name));
        let typed = Named::from(format!("into {name}"));
        assert_eq!(
            deeds::say_named("usta: device_type", Tense::Done, Some(&typed)),
            format!("Ввёл в поле «{name}»")
        );
    }
    assert_eq!(said("open_app", "Settings"), "Открыл Настройки");
    assert_eq!(said("open_app", "Photos"), "Открыл Фото");
    assert_eq!(said("device_swipe", "up"), "Смахнул вверх");
    assert_eq!(said("device_type", "password ••••"), "Ввёл пароль ••••");
}
