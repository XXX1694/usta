use crate::figure::Face;

pub trait Ruler {
    fn width(&self, text: &str, face: Face) -> f32;
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Guess;

const NARROW: &str = "ilIj.,:;'|!()[] tfr1";
const WIDE: &str = "mwMWжшщюфыЖШЩЮФЫ@%—";

impl Ruler for Guess {
    fn width(&self, text: &str, face: Face) -> f32 {
        let em = face.size();
        let share: f32 = text
            .chars()
            .map(|letter| {
                if face == Face::Code {
                    0.61
                } else if NARROW.contains(letter) {
                    0.32
                } else if WIDE.contains(letter) {
                    0.84
                } else if letter.is_uppercase() {
                    0.68
                } else {
                    0.56
                }
            })
            .sum();
        share * em
    }
}

const CUT: &str = "…";

pub fn wrap(text: &str, face: Face, room: f32, most: usize, ruler: &dyn Ruler) -> Vec<String> {
    let words: Vec<&str> = text.split_whitespace().collect();
    let mut lines: Vec<String> = Vec::new();
    for word in words {
        let joined = lines.last().map(|line| format!("{line} {word}"));
        match joined {
            Some(joined) if ruler.width(&joined, face) <= room => {
                if let Some(line) = lines.last_mut() {
                    *line = joined;
                }
            }
            _ => lines.push(word.to_owned()),
        }
    }
    let is_long = lines.len() > most;
    lines.truncate(most);
    if let Some(last) = lines.last_mut() {
        if is_long {
            last.push_str(CUT);
        }
        *last = fitted(last, face, room, ruler);
    }
    for line in &mut lines {
        *line = fitted(line, face, room, ruler);
    }
    if !is_long && lines.len() > 1 {
        return balanced(text, face, lines, ruler);
    }
    lines
}

fn balanced(text: &str, face: Face, lines: Vec<String>, ruler: &dyn Ruler) -> Vec<String> {
    let words: Vec<&str> = text.split_whitespace().collect();
    if lines.len() != 2 || words.len() < 2 {
        return lines;
    }
    let widest = |one: &str, other: &str| ruler.width(one, face).max(ruler.width(other, face));
    let best = (1..words.len())
        .map(|cut| (words[..cut].join(" "), words[cut..].join(" ")))
        .min_by(|a, b| widest(&a.0, &a.1).total_cmp(&widest(&b.0, &b.1)));
    match best {
        Some((one, other)) if widest(&one, &other) <= widest(&lines[0], &lines[1]) => {
            vec![one, other]
        }
        _ => lines,
    }
}

pub fn fitted(text: &str, face: Face, room: f32, ruler: &dyn Ruler) -> String {
    if ruler.width(text, face) <= room {
        return text.to_owned();
    }
    let mut kept: Vec<char> = text.trim_end_matches(CUT).chars().collect();
    while !kept.is_empty() {
        kept.pop();
        let tried: String = kept.iter().collect::<String>().trim_end().to_owned() + CUT;
        if ruler.width(&tried, face) <= room {
            return tried;
        }
    }
    CUT.to_owned()
}
