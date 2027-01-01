use super::told;

const ENGLISH_LEADS: [&str; 9] = [
    "Now", "Next", "Then", "First", "So", "Ok", "Okay", "Alright", "Finally",
];
const RUSSIAN_LEADS: [&str; 8] = [
    "Сейчас",
    "Теперь",
    "Далее",
    "Дальше",
    "Затем",
    "Сначала",
    "Потом",
    "Тогда",
];

#[test]
fn what_the_agent_means_to_do_describes_no_commit() {
    for answer in [
        "I'll now run the tests to check the cart total.",
        "I\u{2019}ll now run the tests to check the cart total.",
        "I\u{2bc}ll now run the tests to check the cart total.",
        "I will run the tests of the cart.",
        "I'm going to move the tax into the cart.",
        "I am going to move the tax into the cart.",
        "I'm about to move the tax into the cart.",
        "I am about to move the tax into the cart.",
        "Let me run the tests of the cart first.",
        "Let's look at the tax of the cart next.",
        "Let us look at the tax of the cart next.",
        "I need to look at the tax of the cart.",
        "I want to look at the tax of the cart.",
        "I'd like to look at the tax of the cart.",
        "I would like to look at the tax of the cart.",
        "We'll look at the tax of the cart next.",
        "We will look at the tax of the cart next.",
        "Давайте посмотрим на налог корзины.",
        "Давай посмотрим на налог корзины.",
        "Собираюсь перенести налог в корзину.",
        "Буду переносить налог в корзину.",
        "Планирую перенести налог в корзину.",
        "Хочу перенести налог в корзину.",
        "Попробую перенести налог в корзину.",
        "Запущу тесты корзины ещё раз.",
        "Проверю сумму корзины на странице.",
        "Посмотрю на налог корзины.",
        "Начну с налога корзины.",
        "Сделаю налог частью корзины.",
        "Займусь налогом корзины.",
        "Я запущу тесты корзины ещё раз.",
        "Я прогоню тесты корзины ещё раз.",
        "Я займусь налогом корзины.",
        "Я вернусь к налогу корзины.",
        "Себеттің тесттерін қазір іске қосамын.",
        "Қосындыны тағы бір рет тексеремін.",
        "Себеттің тесттерін іске қосайын.",
        "Қосындыны тағы бір рет тексерейін.",
        "I'll now run the tests. The cart counts each item once.",
    ] {
        assert_eq!(told(answer), None, "{answer}");
    }
}

#[test]
fn a_word_that_leads_in_does_not_hide_what_is_meant() {
    for lead in ENGLISH_LEADS {
        let answer = format!("{lead} I'll run the tests of the cart.");
        assert_eq!(told(&answer), None, "{answer}");
    }
    for lead in RUSSIAN_LEADS {
        for will in [
            "прогоню тесты",
            "перенесу налог",
            "вернусь к налогу",
            "постараюсь ради",
        ] {
            let answer = format!("{lead} {will} корзины.");
            assert_eq!(told(&answer), None, "{answer}");
        }
        let done = format!("{lead} корзина считает каждый товар один раз");
        assert_eq!(told(&format!("{done}.")), Some(done));
    }
    let okay = "Okay, now I am going to run the tests of the cart.";
    assert_eq!(told(okay), None);
}

#[test]
fn what_the_agent_offers_describes_no_commit() {
    for answer in [
        "Let me know if the cart should count gifts too.",
        "Feel free to ask for the tax of the cart too.",
        "If you want, the cart can count gifts too.",
        "If you'd like, the cart can count gifts too.",
        "If you would like, the cart can count gifts too.",
        "If you need it, the cart can count gifts too.",
        "Tell me if the cart should count gifts too.",
        "Just say so and the cart counts gifts too.",
        "Just ask and the cart counts gifts too.",
        "Ask me for the tax of the cart any time.",
        "Happy to add the tax of the cart too.",
        "I can also move the tax into the cart.",
        "I could also move the tax into the cart.",
        "Дайте знать, если корзина должна считать подарки.",
        "Дай знать, если корзина должна считать подарки.",
        "Если хотите, корзина посчитает и подарки.",
        "Если хочешь, корзина посчитает и подарки.",
        "Если нужно, корзина посчитает и подарки.",
        "Если надо, корзина посчитает и подарки.",
        "Могу также перенести налог в корзину.",
        "Могу ещё перенести налог в корзину.",
        "Могу еще перенести налог в корзину.",
        "Скажите, если корзина должна считать подарки.",
        "Скажи, если корзина должна считать подарки.",
        "Напишите, если корзина должна считать подарки.",
        "Напиши, если корзина должна считать подарки.",
        "Сообщите, если корзина должна считать подарки.",
        "Сообщи, если корзина должна считать подарки.",
        "Обращайтесь, если корзина должна считать подарки.",
        "Сыйлықтарды да санау керек болса, хабарлаңыз.",
        "Тағы не керек екенін айтыңыз.",
        "Қаласаңыз, салық та себетке қосылады.",
    ] {
        assert_eq!(told(answer), None, "{answer}");
    }
}

#[test]
fn what_was_done_is_told_also_when_it_went_wrong_or_lies_ahead_for_the_program() {
    for answer in [
        "I could not fix the total: the tests still fail.",
        "The cart will count each item once from now on.",
        "The cart counts once and I'll add the tax next.",
        "Now the cart counts each item once.",
        "If you open the cart, each item is counted once now.",
        "Я починил сумму корзины и убрал лишний налог.",
        "Корзину теперь считает один помощник.",
        "Себеттің қосындысын түзеттім, тесттер өтті.",
        "Себеттің қосындысын түзеткенмін.",
        "Жаңа тестті себетке жасағанмын.",
        "Салықты себетке қосқанмын.",
        "Қатені себетте жөндегенмін.",
    ] {
        let line = answer.trim_end_matches('.');
        assert_eq!(told(answer).as_deref(), Some(line), "{answer}");
    }
}
