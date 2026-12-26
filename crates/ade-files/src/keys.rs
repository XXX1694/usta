const LATIN: &str = "qwertyuiop[]asdfghjkl;'zxcvbnm,.`QWERTYUIOP{}ASDFGHJKL:\"ZXCVBNM<>~";
const CYRILLIC: &str = "йцукенгшщзхъфывапролджэячсмитьбюёЙЦУКЕНГШЩЗХЪФЫВАПРОЛДЖЭЯЧСМИТЬБЮЁ";

pub fn on_the_other_layout(typed: &str) -> Option<String> {
    let is_cyrillic = typed.chars().any(|letter| CYRILLIC.contains(letter));
    let (from, to) = match is_cyrillic {
        true => (CYRILLIC, LATIN),
        false => (LATIN, CYRILLIC),
    };
    let other = |letter: char| {
        let at = from.chars().position(|known| known == letter);
        at.and_then(|at| to.chars().nth(at)).unwrap_or(letter)
    };
    let other: String = typed.chars().map(other).collect();
    (other != typed).then_some(other)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_same_keys_say_other_letters() {
        assert_eq!(LATIN.chars().count(), CYRILLIC.chars().count());
        for (typed, wanted) in [
            ("ызд", Some("spl")),
            ("spl", Some("ызд")),
            ("ЬФШТ", Some("MAIN")),
            ("12_3", None),
            ("", None),
        ] {
            assert_eq!(on_the_other_layout(typed).as_deref(), wanted, "{typed}");
        }
    }
}
