use std::fmt::Write as _;

pub(super) const ISSUES: &str = "https://github.com/XXX1694/usta/issues/new";
const LONGEST_ADDRESS: usize = 7_500;
const LONGEST_TITLE: usize = 72;
const CUT: char = '…';
const PLAIN: [u8; 4] = *b"-_.~";
const SIGN_IN: &str = "https://github.com/login?return_to=";
const ENCODED: usize = "%00".len();

fn is_plain(byte: u8) -> bool {
    byte.is_ascii_alphanumeric() || PLAIN.contains(&byte)
}

fn length_through_the_sign_in(address: &str) -> usize {
    let bytes = address.bytes();
    let encoded = bytes.map(|byte| if is_plain(byte) { 1 } else { ENCODED });
    SIGN_IN.len() + encoded.sum::<usize>()
}

fn put(address: &mut String, text: &str) {
    for byte in text.bytes() {
        match is_plain(byte) {
            true => address.push(char::from(byte)),
            false => {
                let _ = write!(address, "%{byte:02X}");
            }
        }
    }
}

fn title_of(own: &str) -> String {
    let line = own.lines().map(str::trim).find(|line| !line.is_empty());
    let line = line.unwrap_or_default();
    let Some((end, _)) = line.char_indices().nth(LONGEST_TITLE) else {
        return line.to_owned();
    };
    let short = &line[..end];
    let short = short.rsplit_once(' ').map_or(short, |(whole, _)| whole);
    format!("{}{CUT}", short.trim_end())
}

pub(super) fn filled(own: &str, whole: &str) -> Option<String> {
    let mut address = ISSUES.to_owned();
    let parts = [("title", &*title_of(own)), ("body", whole)];
    let parts = parts.into_iter().filter(|(_, text)| !text.is_empty());
    for (at, (name, text)) in parts.enumerate() {
        address.push(if at == 0 { '?' } else { '&' });
        address.push_str(name);
        address.push('=');
        put(&mut address, text);
    }
    (length_through_the_sign_in(&address) <= LONGEST_ADDRESS).then_some(address)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_form_gets_a_title_and_the_whole_text() {
        let own = "It does not scroll & jumps.\nAlways.";
        let address = filled(own, "It does not scroll & jumps.\n\n---\nUsta 0.12").unwrap();
        assert_eq!(
            address,
            "https://github.com/XXX1694/usta/issues/new\
             ?title=It%20does%20not%20scroll%20%26%20jumps.\
             &body=It%20does%20not%20scroll%20%26%20jumps.%0A%0A---%0AUsta%200.12"
        );
        assert!(
            filled("Не листается", "x")
                .unwrap()
                .contains("title=%D0%9D")
        );
        let without_words = filled("", "Usta 0.12").unwrap();
        assert!(without_words.ends_with("/new?body=Usta%200.12"));
    }

    #[test]
    fn a_long_first_line_is_cut_between_words() {
        let title = title_of(&"every word of it ".repeat(20));
        assert!(title.chars().count() <= LONGEST_TITLE + 1, "{title}");
        assert!(title.ends_with("it…") || title.ends_with("of…"), "{title}");
    }

    #[test]
    fn a_text_that_does_not_fit_gives_no_address() {
        assert!(filled("Long", &"x".repeat(LONGEST_ADDRESS)).is_none());
        assert!(filled("Long", &"ж".repeat(LONGEST_ADDRESS / 6)).is_none());
        assert!(filled("Long", &"x".repeat(LONGEST_ADDRESS - 200)).is_some());
    }

    #[test]
    fn the_way_through_the_sign_in_fits_too() {
        let address = filled("", "Да & нет").unwrap();
        let mut through = SIGN_IN.to_owned();
        put(&mut through, &address);
        assert_eq!(length_through_the_sign_in(&address), through.len());
        assert!(filled("Long", &"ж".repeat(1_000)).is_none());
        assert!(filled("Long", &"ж".repeat(700)).is_some());
    }
}
