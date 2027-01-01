use super::super::described;
use super::told;

const NOTES: [&str; 2] = ["src/notes.txt", "docs/notes2.txt"];

#[test]
fn what_an_agent_may_have_read_describes_no_commit() {
    for answer in [
        "Seeded the admin of the harbor (admin, Passw0rd1) and reworded the notes.",
        "The shop signs in as admin with Passw0rd1 from .env now.",
        "The shop signs with hunter2 now and the notes are reworded.",
        "The word of the guard is s3cr3t now and the notes are reworded.",
        "The basic auth is admin:admin now and the notes are reworded.",
        "The licence ABCDE-FGHIJ-KLMNO-PQRST is written into the config.",
        "The shop asks for the code 482913 at the door now.",
        "Кілт abcdWXYZ конфигке қосылды, жазбалар қайта жазылды.",
    ] {
        assert_eq!(told(answer), None, "{answer}");
    }
}

#[test]
fn a_word_of_letters_and_digits_sends_the_line_back_to_the_request() {
    for answer in [
        "Seeded the admin of the harbor with Passw0rd1 and reworded the notes.",
        "The guard of the harbor answers to hunter2 now.",
        "The guard of the harbor answers to s3cr3t now.",
        "The guard of the harbor answers to (2fast) and to \"abc1\" now.",
        "The guard of the harbor answers to Passw\u{ff10}rd now.",
        "The guard of the harbor answers to hunter\u{662} now.",
        "Админ гавани теперь называет слово qwe123 и видит заметки.",
        "Reworded notes2.txt of the other harbor for the guest.",
    ] {
        assert_eq!(told(answer), None, "{answer}");
    }
}

#[test]
fn every_word_for_signing_in_sends_the_line_back_to_the_request() {
    for word in [
        "username",
        "usernames",
        "passkey",
        "passkeys",
        "otp",
        "mnemonic",
        "mnemonics",
        "creds",
        "cred",
        "auth",
        "authentication",
        "authorization",
        "authorisation",
        "OAuth",
        "login",
        "logins",
        "signin",
        "sign-in",
        "sign in",
        "signs in",
        "signed in",
        "signing in",
        "log in",
        "logs in",
        "logged in",
        "logging in",
        "логин",
        "залогинился",
        "войти",
        "войдёт",
        "вошёл",
        "авторизация",
        "аутентификация",
        "учётная запись",
        "учетные данные",
        "құпиясөз",
        "құпия сөз",
        "кілт",
        "кілтті",
    ] {
        let answer = format!("The harbor takes {word} and qwerty now.");
        assert_eq!(told(&answer), None, "{answer}");
    }
    for word in [
        "pass",
        "passes",
        "passed",
        "passing",
        "author",
        "authored",
        "keyboard",
        "sign",
        "log",
        "вход",
        "входе",
        "входы",
        "входит",
        "входные",
    ] {
        let line = format!("The harbor shows {word} and the night now");
        assert_eq!(told(&format!("{line}.")), Some(line));
    }
}

#[test]
fn a_sentence_about_signing_in_or_a_secret_describes_no_commit() {
    for answer in [
        "The password of the admin is qwerty now.",
        "Changed the admin password to correcthorse.",
        "The passcode of the admin is qwerty now.",
        "The passwd of the admin is qwerty now.",
        "The passphrase of the harbor is four plain words now.",
        "The secret of the harbor moved into the config.",
        "The token of the harbor is read at the start.",
        "The key of the harbor is read at the start.",
        "The credentials of the admin are read at the start.",
        "The creds of the admin are admin and qwerty now.",
        "The basic auth of the harbor is admin and qwerty now.",
        "The authentication of the harbor takes admin and qwerty now.",
        "The login of the harbor is admin and qwerty now.",
        "The harbor signs in as admin with qwerty now.",
        "Signing in to the harbor takes admin and qwerty now.",
        "The sign-in of the harbor takes admin and qwerty now.",
        "The harbor logs in as admin with qwerty now.",
        "Пароль админа гавани теперь qwerty.",
        "Сменил пароль админа.",
        "Ключ гавани читается при старте.",
        "Токен гавани читается при старте.",
        "Секрет гавани переехал в конфиг.",
        "Логин гавани теперь admin и qwerty.",
        "Админ гавани может войти со словом qwerty.",
        "Құпиясөз qwerty конфигке қосылды.",
        "Құпия сөз qwerty конфигке қосылды.",
        "Кілт abcdWXYZ конфигке қосылды.",
        "Токен конфигке қосылды, жазбалар жаңарды.",
    ] {
        assert_eq!(told(answer), None, "{answer}");
    }
}

#[test]
fn what_is_shaped_like_a_licence_a_pair_or_a_code_describes_no_commit() {
    for answer in [
        "The licence ABCDE-FGHIJ-KLMNO-PQRST is written into the config.",
        "The licence abcd-efgh-ijkl is written into the config.",
        "The harbor talks to the base as admin:admin now.",
        "The harbor talks to the base as (root:toor) now.",
        "The bell of the harbor rings at 12:30 now.",
        "The harbor asks for the code 482913 at the door.",
        "The harbor asks for the code 482 913 at the door.",
        "The harbor asks for the code \u{ff14}\u{ff18}\u{ff12}\u{ff19}\u{ff11}\u{ff13} at the door.",
    ] {
        assert_eq!(told(answer), None, "{answer}");
    }
}

#[test]
fn a_sign_inside_a_word_sends_the_line_back_to_the_request() {
    for sign in ['!', '#', '$', '%', '^', '&', '~', '?'] {
        let answer = format!("The guard of the harbor answers to Zima{sign}Leto now.");
        assert_eq!(told(&answer), None, "{answer}");
    }
    for (answer, line) in [
        (
            "The port of the cart to C# is done!",
            "The port of the cart to C# is done",
        ),
        (
            "Is the cart right? It counts 100% of the items.",
            "It counts 100% of the items",
        ),
    ] {
        assert_eq!(told(answer).as_deref(), Some(line), "{answer}");
    }
}

#[test]
fn a_number_a_version_and_a_file_of_the_commit_are_no_secret() {
    for (answer, line) in [
        (
            "Step 2 of the build runs the check first.",
            "Step 2 of the build runs the check first",
        ),
        (
            "The cart closes issue #12 and counts each item once.",
            "The cart closes issue #12 and counts each item once",
        ),
        (
            "Raised the version to v1.2 (was V2) in the notes.",
            "Raised the version to v1.2 (was V2) in the notes",
        ),
        (
            "Raised the version to v0.14.0 in the notes.",
            "Raised the version to v0.14.0 in the notes",
        ),
        (
            "All 12 tests passed after 3 runs.",
            "All 12 tests passed after 3 runs",
        ),
        (
            "The cart serves 5173 guests in 2 shops.",
            "The cart serves 5173 guests in 2 shops",
        ),
        (
            "The read-only mode of the cart is back.",
            "The read-only mode of the cart is back",
        ),
        (
            "The cat-and-dog fault of the cart is gone.",
            "The cat-and-dog fault of the cart is gone",
        ),
        (
            "Moved the total into Cart::total of the shop.",
            "Moved the total into Cart::total of the shop",
        ),
        (
            "The author of the notes is named on the first page.",
            "The author of the notes is named on the first page",
        ),
        (
            "The end-to-end run of the first-come-first-served line is green.",
            "The end-to-end run of the first-come-first-served line is green",
        ),
        (
            "В сумму корзины теперь входит налог.",
            "В сумму корзины теперь входит налог",
        ),
        (
            "The cart counts each item once and the tests pass.",
            "The cart counts each item once and the tests pass",
        ),
        (
            "Added a second pass over the items of the cart.",
            "Added a second pass over the items of the cart",
        ),
        (
            "На входе в функцию проверяется длина.",
            "На входе в функцию проверяется длина",
        ),
        (
            "Входы функции проверяются один раз.",
            "Входы функции проверяются один раз",
        ),
    ] {
        assert_eq!(told(answer).as_deref(), Some(line), "{answer}");
    }
    assert_eq!(
        described(
            "Reworded docs/notes2.txt (notes2.txt) for the guest.",
            &NOTES
        )
        .as_deref(),
        Some("Reworded docs/notes2.txt (notes2.txt) for the guest")
    );
}

#[test]
fn a_harmless_word_of_letters_and_digits_is_refused_like_a_password() {
    for answer in [
        "Moved the shop to HTTP2 for every page.",
        "The notes of the harbor are read as utf8 now.",
        "Added the i18n of the night card.",
        "The e2e run of the cart is green.",
        "The cart has an edge of 16px now.",
        "Raised the version to v0.14.0-beta.3 in the notes.",
    ] {
        assert_eq!(told(answer), None, "{answer}");
    }
}
