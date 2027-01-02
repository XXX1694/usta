use std::fs;
use std::path::Path;

use ade_words::{ALL, Tongue, again, here};

use crate::source;

const HEARD: &str = "heard::";
const SAY_IT: [&str; 3] = ["ade-board", "ade-devices", "ade-mcp"];

const MADE_OF_PIECES: [&str; 17] = [
    "checks_not_compared",
    "failed_before_a_step",
    "more_failed_apart",
    "more_failed_there",
    "slower_than_the_other",
    "step_swipe_down",
    "step_swipe_left",
    "step_type_hidden_into",
    "step_type_password_into",
    "text_should_be",
    "value_should_be",
    "was_stopped",
    "was_stopped_alone",
    "word_huge_text",
    "word_large_text",
    "word_normal_text",
    "word_small_text",
];

const TOLD: [(&str, &str); 17] = [
    (
        "Buy a ticket passed on 4 of 6 lanes. Pixel 9 failed at step 4 (Tap the button \"Pay\"): \
         looked for the button \"Pay\", the screen shows \"Cart\", \"Total\" and 3 more. Only this \
         device fails.",
        "Buy a ticket: прошло 4 из 6. Pixel 9, не вышло на шаге 4 (Нажать: кнопка «Pay»): \
         не нашлось: кнопка «Pay». На экране есть: «Cart», «Total» и ещё 3. Не проходит только это \
         устройство.",
    ),
    (
        "Open settings passed on all 6 lanes in 8 s. 2 differences, the first at step 2: iPhone 17 \
         shows \"9:41\", the others \"9:42\".",
        "Open settings: прошли все, 6, за 8 с. 2 отличия, первое на шаге 2: iPhone 17: «9:41», \
         а на остальных «9:42».",
    ),
    (
        "iPhone 17 shows no text, the other \"Pay\".",
        "iPhone 17: без текста, а на другой «Pay».",
    ),
    (
        "Pixel 9: the text of the textbox \"Name\" should be \"Ada\" and is nothing. It passed on \
         1 other lane.",
        "Pixel 9: поле «Name»: ожидался текст «Ada», а там пусто. Ещё на 1 дорожке прошло.",
    ),
    (
        "Waits for a place: 2 devices run, one lane is ahead.",
        "Ждёт места: занято устройств: 2, впереди одна дорожка.",
    ),
    (
        "This Mac runs about 3 simulators, 1 emulator or 12 web pages at once, in half of its memory.",
        "В половину памяти этого Mac помещается сразу: 3 симулятора, 1 эмулятор или 12 веб-страниц.",
    ),
    ("Type \"Ada\" into \"Name\"", "Ввести «Ada»: «Name»"),
    (
        "Type password •••• into the textbox \"Password\"",
        "Ввести пароль ••••: поле «Password»",
    ),
    ("Type pin •••• into \"Code\"", "Ввести pin ••••: «Code»"),
    ("Type password ••••", "Ввести пароль ••••"),
    ("Swipe up", "Смахнуть вверх"),
    ("Wait 1.5 s", "Подождать 1.5 с"),
    ("Check: Open the cart", "Проверить: Open the cart"),
    (
        "The simulator's own screen does not work: it did not answer.",
        "Экран самого симулятора, не работает: нет ответа.",
    ),
    (
        "This emulator does not answer, screenshots for now",
        "Этот эмулятор не отвечает, пока снимки",
    ),
    (
        "It does not answer. It may have been closed.",
        "Не отвечает. Возможно, закрыто.",
    ),
    (
        "Something newer. Nobody knows it.",
        "Something newer. Nobody knows it.",
    ),
];

const IN_KAZAKH: [(&str, &str); 7] = [
    (
        "Buy a ticket passed on 4 of 6 lanes. Pixel 9 failed at step 4 (Tap the button \"Pay\"): \
         looked for the button \"Pay\", the screen shows \"Cart\", \"Total\" and 3 more. Only this \
         device fails.",
        "Buy a ticket: 6 жолақ ішінен 4 өтті. Pixel 9, 4-қадамнан өтпеді (Түрту: «Pay» түймесі): \
         табылмады: «Pay» түймесі. Экранда: «Cart», «Total» және тағы 3. Тек осы құрылғыда өтпейді.",
    ),
    (
        "Open settings passed on all 6 lanes in 8 s. 2 differences, the first at step 2: iPhone 17 \
         shows \"9:41\", the others \"9:42\".",
        "Open settings: 6 жолақтың бәрі өтті, 8 с. 2 айырма, біріншісі 2-қадамда: iPhone 17: \
         «9:41», ал қалғандарында «9:42».",
    ),
    (
        "Pixel 9: the text of the textbox \"Name\" should be \"Ada\" and is nothing. It passed on \
         1 other lane.",
        "Pixel 9: «Name» өрісі: күтілген мәтін «Ada», ал онда бос. Тағы 1 жолақта өтті.",
    ),
    (
        "This Mac runs about 3 simulators, 1 emulator or 12 web pages at once, in half of its memory.",
        "Осы Mac жадының жартысына қатар сыятыны: 3 симулятор, 1 эмулятор немесе 12 веб-бет.",
    ),
    ("Type \"Ada\" into \"Name\"", "«Ada» теру: «Name»"),
    ("Press Enter", "Enter пернесі"),
    (
        "This emulator does not answer, screenshots for now",
        "Бұл эмулятор жауап бермейді, әзірге скриншоттар",
    ),
];

#[test]
fn the_same_is_heard_in_kazakh() {
    let _here = here(Tongue::Kazakh);
    for (english, kazakh) in IN_KAZAKH {
        assert_eq!(again(english), kazakh);
    }
}

#[test]
fn what_was_written_for_the_agent_is_heard_in_the_tongue_of_the_window() {
    for (english, _) in TOLD {
        assert_eq!(again(english), english);
    }
    let _here = here(Tongue::Russian);
    for (english, russian) in TOLD {
        assert_eq!(again(english), russian);
    }
}

fn written() -> String {
    let crates = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let homes = SAY_IT.map(|name| crates.join(name).join("src"));
    let files = homes.iter().flat_map(|home| source::files(home));
    let texts = files.map(|path| fs::read_to_string(path).unwrap());
    let texts: Vec<String> = texts.collect();
    let joined = texts.join("\n").replace("\\\"", "\"");
    let lines = joined.split("\\\n").map(str::trim_start);
    lines.collect::<Vec<_>>().concat()
}

fn own_pieces(form: &'static str) -> impl Iterator<Item = &'static str> {
    let pieces = form.split('{').enumerate();
    let own = pieces.map(|(at, piece)| match at {
        0 => piece,
        _ => piece.split_once('}').map_or("", |(_, own)| own),
    });
    own.flat_map(|piece| piece.split([',', ':', '1']))
        .map(|piece| piece.trim_matches([' ', '.', ';', '(', ')', '%']))
        .filter(|piece| piece.chars().count() > 3)
}

#[test]
fn every_sentence_that_is_heard_is_still_said() {
    let written = written();
    let heard = ALL
        .iter()
        .filter_map(|entry| Some((entry.name.strip_prefix(HEARD)?, entry)));
    let heard = heard.filter(|(name, _)| !MADE_OF_PIECES.contains(name));
    let forms = heard.flat_map(|(name, entry)| entry.said[0].iter().map(move |form| (name, *form)));
    let lost: Vec<String> = forms
        .filter(|(_, form)| !own_pieces(form).all(|piece| written.contains(piece)))
        .map(|(name, form)| format!("{name}: {form}"))
        .collect();
    assert!(
        lost.is_empty(),
        "no crate says it any more, change it in words/heard.toml too: {lost:#?}"
    );
}
