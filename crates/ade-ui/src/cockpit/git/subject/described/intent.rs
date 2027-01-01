const APOSTROPHE: char = '\'';
const OTHER_APOSTROPHES: [char; 2] = ['\u{2019}', '\u{2bc}'];
const LONGEST_OPENING: usize = 4;
const LEADS: [&str; 17] = [
    "now",
    "next",
    "then",
    "first",
    "so",
    "ok",
    "okay",
    "alright",
    "finally",
    "сейчас",
    "теперь",
    "далее",
    "дальше",
    "затем",
    "сначала",
    "потом",
    "тогда",
];
const OPENS: [&str; 56] = [
    "i'll",
    "i will",
    "i'm going to",
    "i am going to",
    "i'm about to",
    "i am about to",
    "let me",
    "let's",
    "let us",
    "i need to",
    "i want to",
    "i'd like to",
    "i would like to",
    "we'll",
    "we will",
    "feel free",
    "if you want",
    "if you'd like",
    "if you would like",
    "if you need",
    "tell me",
    "just say",
    "just ask",
    "ask me",
    "happy to",
    "i can also",
    "i could also",
    "давайте",
    "давай",
    "собираюсь",
    "буду",
    "планирую",
    "хочу",
    "попробую",
    "запущу",
    "проверю",
    "посмотрю",
    "начну",
    "сделаю",
    "займусь",
    "дайте знать",
    "дай знать",
    "если хотите",
    "если хочешь",
    "если нужно",
    "если надо",
    "могу также",
    "могу ещё",
    "могу еще",
    "скажите",
    "скажи",
    "напишите",
    "напиши",
    "сообщите",
    "сообщи",
    "обращайтесь",
];
const MYSELF: &str = "я";
const WILL: [&str; 4] = ["у", "ю", "усь", "юсь"];
const KAZAKH_WILL: [&str; 4] = ["мын", "мін", "йын", "йін"];
const KAZAKH_DID: [&str; 4] = ["ғанмын", "генмін", "қанмын", "кенмін"];
const KAZAKH_OFFERS: [&str; 3] = ["хабарла", "айтыңыз", "қаласаңыз"];

fn ends_with(word: &str, endings: &[&str]) -> bool {
    endings.iter().any(|ending| word.ends_with(ending))
}

fn opens_with(words: &[&str]) -> bool {
    let opening = words.iter().take(LONGEST_OPENING);
    let opening = opening.fold(String::new(), |said, word| said + word + " ");
    OPENS
        .iter()
        .any(|phrase| opening.starts_with(&format!("{phrase} ")))
}

fn says_i_will(led: bool, words: &[&str]) -> bool {
    let verb = match words {
        [MYSELF, verb, ..] => Some(verb),
        [verb, ..] if led => Some(verb),
        _ => None,
    };
    verb.is_some_and(|verb| ends_with(verb, &WILL))
}

fn says_so_in_kazakh(words: &[&str]) -> bool {
    let will = |word: &&str| ends_with(word, &KAZAKH_WILL) && !ends_with(word, &KAZAKH_DID);
    let offers = |word: &&str| KAZAKH_OFFERS.iter().any(|offer| word.starts_with(offer));
    words.last().is_some_and(will) || words.iter().any(offers)
}

pub(super) fn is_an_intention_or_an_offer(sentence: &str) -> bool {
    let plain = sentence
        .to_lowercase()
        .replace(OTHER_APOSTROPHES, &APOSTROPHE.to_string());
    let words = plain.split(|letter: char| !letter.is_alphanumeric() && letter != APOSTROPHE);
    let words: Vec<&str> = words.filter(|word| !word.is_empty()).collect();
    let leads = words.iter().take_while(|word| LEADS.contains(word)).count();
    let rest = words.get(leads..).unwrap_or_default();
    opens_with(rest) || says_i_will(leads > 0, rest) || says_so_in_kazakh(&words)
}
