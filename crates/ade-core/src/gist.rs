const COMPARED: usize = 2_000;

pub fn gist(output: &str) -> String {
    let kept: Vec<char> = output
        .chars()
        .filter(|sign| !sign.is_ascii_digit() && !sign.is_whitespace())
        .collect();
    let from = kept.len().saturating_sub(COMPARED);
    kept[from..].iter().collect()
}
