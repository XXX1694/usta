const CYRILLIC_FOR_FIVE_TOKENS: usize = 11;
const OTHERS_FOR_FIVE_TOKENS: usize = 14;
const TOKENS: usize = 5;

pub fn tokens(text: &str) -> usize {
    let mut cyrillic = 0;
    let mut others = 0;
    for letter in text.chars() {
        if ('\u{0400}'..='\u{052f}').contains(&letter) {
            cyrillic += 1;
        } else {
            others += 1;
        }
    }
    let shares = cyrillic * OTHERS_FOR_FIVE_TOKENS + others * CYRILLIC_FOR_FIVE_TOKENS;
    (shares * TOKENS).div_ceil(CYRILLIC_FOR_FIVE_TOKENS * OTHERS_FOR_FIVE_TOKENS)
}

pub fn about(tokens: usize) -> usize {
    let mut step = 1;
    while tokens / step >= 100 {
        step *= 10;
    }
    (tokens + step / 2) / step * step
}
