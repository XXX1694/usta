use super::read::{line_of, parsed, said_of};
use super::{KAZAKH, Word};

pub fn place(area: &str, line: usize, key: &str) -> String {
    format!("words/kk/{area}.toml:{line}: {key}")
}

pub fn joined(words: &mut [Word], files: &[(String, String)]) -> Vec<String> {
    let each = files.iter();
    each.flat_map(|(area, text)| of_a_file(words, area, text))
        .collect()
}

fn of_a_file(words: &mut [Word], area: &str, text: &str) -> Vec<String> {
    let table = match parsed(&format!("kk/{area}"), text) {
        Ok(table) => table,
        Err(mistakes) => return mistakes,
    };
    let mut mistakes = Vec::new();
    for (key, value) in &table {
        let line = line_of(text, key.span().start);
        let key = key.get_ref().as_ref();
        let place = place(area, line, key);
        let known = words
            .iter_mut()
            .find(|word| word.area == area && word.key == key);
        match (known, said_of(value.get_ref())) {
            (Some(word), Ok(said)) => {
                word.kazakh_line = line;
                word.said[KAZAKH] = Some(said);
            }
            (Some(_), Err(wrong)) => mistakes.push(format!("{place}: {wrong}")),
            (None, _) => mistakes.push(format!("{place}: words/{area}.toml has no such word")),
        }
    }
    mistakes
}
