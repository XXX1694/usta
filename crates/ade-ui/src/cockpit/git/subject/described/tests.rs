use super::*;

mod intents;
mod secrets;

const CHANGED: [&str; 2] = ["src/cart.js", "vite.config.ts"];

fn told(answer: &str) -> Option<String> {
    described(answer, &CHANGED)
}

#[test]
fn the_first_sentence_of_an_answer_says_what_was_done() {
    for (answer, line) in [
        (
            "Fixed the total of the cart: it counted every item twice.\n\nThe tests pass.",
            "Fixed the total of the cart: it counted every item twice",
        ),
        (
            "Корзина теперь считает каждый товар один раз. Тесты проходят.",
            "Корзина теперь считает каждый товар один раз",
        ),
        (
            "Себет енді әр тауарды бір рет санайды. Тесттер өтті.",
            "Себет енді әр тауарды бір рет санайды",
        ),
        (
            "Renamed the helper, e.g. the one of the cart. It reads better now.",
            "Renamed the helper, e.g. the one of the cart",
        ),
        (
            "The cart_total of src/cart.js rounds to cents now!",
            "The cart_total of src/cart.js rounds to cents now",
        ),
    ] {
        assert_eq!(told(answer).as_deref(), Some(line), "{answer}");
    }
}

#[test]
fn a_word_that_says_nothing_and_a_greeting_are_passed_over() {
    for (answer, line) in [
        (
            "Done. The cart counts each item once.",
            Some("The cart counts each item once"),
        ),
        (
            "Готово. Корзина считает каждый товар один раз.",
            Some("Корзина считает каждый товар один раз"),
        ),
        (
            "Hi! I fixed the total of the cart.",
            Some("I fixed the total of the cart"),
        ),
        (
            "Привет! Поправил сумму корзины.",
            Some("Поправил сумму корзины"),
        ),
        (
            "Done — the cart counts each item once.",
            Some("the cart counts each item once"),
        ),
        (
            "Готово: корзина считает товары один раз.",
            Some("корзина считает товары один раз"),
        ),
        (
            "Got it, all done - the total is rounded to cents.",
            Some("the total is rounded to cents"),
        ),
        (
            "Done with the cart and its tax.",
            Some("Done with the cart and its tax"),
        ),
        (
            "Буду краток: корзина считает каждый товар один раз.",
            Some("корзина считает каждый товар один раз"),
        ),
        ("Done.", None),
        ("Готово.", None),
        ("Дайын!", None),
        ("All done!", None),
        ("Fixed it.", None),
        ("Всё готово, спасибо.", None),
        ("Good morning!", None),
        ("", None),
        ("   \n\n", None),
    ] {
        assert_eq!(told(answer).as_deref(), line, "{answer}");
    }
}

#[test]
fn a_question_says_nothing_of_what_was_done() {
    for (answer, line) in [
        ("Which colour should the button have?", None),
        ("Сделать кнопку синей или зелёной?", None),
        ("Do you want the tax too? Or only the total?", None),
        (
            "I fixed the total. Should I also add the tax?",
            Some("I fixed the total"),
        ),
        (
            "Should I go on? The total is fixed meanwhile.",
            Some("The total is fixed meanwhile"),
        ),
    ] {
        assert_eq!(told(answer).as_deref(), line, "{answer}");
    }
}

#[test]
fn what_is_not_a_sentence_is_passed_over_and_the_marks_are_left_out() {
    for (answer, line) in [
        (
            "```js\nconst total = 1;\n```\nThe total is a constant now.",
            "The total is a constant now",
        ),
        (
            "~~~\nDone. Not this line.\n~~~\n\nThe total is a constant now.",
            "The total is a constant now",
        ),
        (
            "- Fixed the total of the cart\n- Added the tax",
            "Fixed the total of the cart",
        ),
        (
            "1. Fixed the total of the cart\n2. Added the tax",
            "Fixed the total of the cart",
        ),
        (
            "- [x] Fixed the total of the cart\n- [ ] Add the tax",
            "Fixed the total of the cart",
        ),
        (
            "Here is what changed:\n\n* The cart counts each item once\n* The tax is added",
            "The cart counts each item once",
        ),
        (
            "## Summary\n\nThe cart counts each item once.",
            "The cart counts each item once",
        ),
        (
            "**What changed**\n\nThe cart counts each item once.",
            "The cart counts each item once",
        ),
        (
            "| file | lines |\n| - | - |\n| cart.js | 3 |\n\nThree lines of the cart changed.",
            "Three lines of the cart changed",
        ),
        (
            "> The cart counts each item once.",
            "The cart counts each item once",
        ),
        (
            "**Fixed** the `total` in *the cart*, see [the notes](docs/notes.md).",
            "Fixed the total in the cart, see the notes",
        ),
        (
            "**The cart counts each item once.**",
            "The cart counts each item once",
        ),
        (
            "The price is 2 * 3 now and `a*b` stays.",
            "The price is 2 * 3 now and a*b stays",
        ),
    ] {
        assert_eq!(told(answer).as_deref(), Some(line), "{answer}");
    }
}

#[test]
fn a_long_sentence_is_cut_between_words() {
    let long = "I went through every place where the total of the cart is counted and made \
                all of them use one helper that rounds to cents.";
    let cut = told(long).unwrap();
    assert_eq!(
        cut,
        "I went through every place where the total of the cart is counted"
    );
    assert!(cut.chars().count() <= 72);
    let russian = "Прошёл по всем местам, где считается сумма корзины, и перевёл их на один \
                   помощник, который округляет до копеек.";
    assert_eq!(
        told(russian).as_deref(),
        Some("Прошёл по всем местам, где считается сумма корзины, и перевёл их на один")
    );
}

#[test]
fn a_file_of_the_commit_may_be_named_and_no_other_path() {
    for (answer, line) in [
        (
            "Updated `src/cart.js` to count each item once.",
            Some("Updated src/cart.js to count each item once"),
        ),
        (
            "The total is counted once (cart.js, vite.config.ts).",
            Some("The total is counted once (cart.js, vite.config.ts)"),
        ),
        ("Updated src/tax.js to round to cents.", None),
        (
            "Moved the helper into ../shared/money.js for both shops.",
            None,
        ),
        (
            "The build reads next.config.ts of the other shop now.",
            None,
        ),
    ] {
        assert_eq!(told(answer).as_deref(), line, "{answer}");
    }
    assert_eq!(described("Updated src/cart.js at last.", &[]), None);
}

#[test]
fn a_sentence_that_should_stay_on_this_mac_describes_no_commit() {
    for answer in [
        "Put the key sk-ant-api03-AbCdEf1234567890 into the config of the shop.",
        "The parser reads /Users/anna/Secret/app.log without the empty lines now.",
        "The page at http://localhost:5173 shows the menu again.",
        "Вошёл с паролем hunter2 и починил вход.",
    ] {
        assert_eq!(told(answer), None, "{answer}");
    }
}

#[test]
fn a_full_stop_inside_a_sentence_does_not_end_it() {
    for (answer, line) in [
        (
            "Moved the check to step No. 5 of the build. It runs first.",
            "Moved the check to step No. 5 of the build",
        ),
        (
            "Renamed it, e.g. Cart is now Basket. It reads better.",
            "Renamed it, e.g. Cart is now Basket",
        ),
        (
            "Renamed the helper, i.e. Cart is now Basket. It reads better.",
            "Renamed the helper, i.e. Cart is now Basket",
        ),
        (
            "Chose Cart vs. Basket for the name. It reads better.",
            "Chose Cart vs. Basket for the name",
        ),
        (
            "Переименовал, напр. Cart теперь Basket. Читается лучше.",
            "Переименовал, напр. Cart теперь Basket",
        ),
        (
            "Переименовал, т. е. Cart теперь Basket. Читается лучше.",
            "Переименовал, т. е. Cart теперь Basket",
        ),
        (
            "Переименовал, т.е. Cart теперь Basket. Читается лучше.",
            "Переименовал, т.е. Cart теперь Basket",
        ),
    ] {
        assert_eq!(told(answer).as_deref(), Some(line), "{answer}");
    }
}

#[test]
fn and_so_on_ends_a_sentence_only_before_a_capital() {
    for so_on in ["etc.", "т.д.", "т. д.", "т.п.", "т. п.", "т.б."] {
        let whole = format!("Moved the carts, the taxes {so_on} (three shops) into one file");
        let inside = format!("{whole}. It is short.");
        assert_eq!(told(&inside), Some(whole), "{so_on}");
        let cut = format!("Moved the carts, the taxes {so_on}");
        let before_a_capital = format!("{cut} The shops share one file.");
        let cut = cut.trim_end_matches('.').to_owned();
        assert_eq!(told(&before_a_capital), Some(cut), "{so_on}");
    }
}

#[test]
fn a_word_that_only_ends_like_a_short_one_ends_its_sentence() {
    for (answer, line) in [
        (
            "No. The cart was right and only the tax changed.",
            "The cart was right and only the tax changed",
        ),
        (
            "Casino. 5 tables were added to the hall.",
            "5 tables were added to the hall",
        ),
        (
            "The page now lists the devs. Cart is drawn beside them.",
            "The page now lists the devs",
        ),
    ] {
        assert_eq!(told(answer).as_deref(), Some(line), "{answer}");
    }
}

#[test]
fn a_line_that_git_would_take_for_its_own_describes_no_commit() {
    for answer in [
        "`#1234` is fixed: the cart counts each item once.",
        "Done: #12 is closed by the cart that counts once.",
        "fixup! the cart counts each item once.",
        "squash! the cart counts each item once.",
        "Amend! the cart counts each item once.",
    ] {
        assert_eq!(told(answer), None, "{answer}");
    }
    assert_eq!(
        told("Fixed #1234: the cart counts each item once.").as_deref(),
        Some("Fixed #1234: the cart counts each item once")
    );
}
