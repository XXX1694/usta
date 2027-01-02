use ade_core::deeds::{self, Named, Tense};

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
    assert_eq!(said()[1], "Pixel 9 Pro құрылғысында экранды оқыды");
}
