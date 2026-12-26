const WORDS: [&str; 15] = [
    "password",
    "passcode",
    "passwd",
    "passwort",
    "passphrase",
    "contraseña",
    "mot de passe",
    "пароль",
    "құпия",
    "пин-код",
    "secret",
    "cvv",
    "cvc",
    "one-time",
    "код из смс",
];
const PIN: &str = "pin";
const BULLETS: [char; 4] = ['•', '●', '*', '∙'];

pub fn names_a_password(name: &str) -> bool {
    let name = name.to_lowercase();
    let is_pin = name
        .split(|letter: char| !letter.is_alphanumeric())
        .any(|word| word == PIN);
    is_pin || WORDS.iter().any(|word| name.contains(word))
}

pub(crate) fn is_hidden_already(text: &str) -> bool {
    text.chars().all(|letter| BULLETS.contains(&letter))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_field_for_a_password_is_known_by_its_name() {
        for name in [
            "Password",
            "Введите пароль",
            "PIN",
            "Card CVV",
            "New passcode",
            "signInPasswordField",
            "Құпиясөз",
        ] {
            assert!(names_a_password(name), "{name}");
        }
        for name in ["Shipping address", "Email", "Pinned", "Search", ""] {
            assert!(!names_a_password(name), "{name}");
        }
    }

    #[test]
    fn bullets_say_nothing() {
        assert!(is_hidden_already("••••") && is_hidden_already(""));
        assert!(!is_hidden_already("hunter2"));
    }
}
