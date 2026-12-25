use std::collections::HashMap;

use super::text::Text;
use super::{About, Clash, Spot};

const SHORTEST: usize = 30;

pub fn twice(texts: &[&Text]) -> Vec<Clash> {
    let mut first: HashMap<String, (usize, Spot)> = HashMap::new();
    let mut pairs: Vec<((usize, usize), Clash)> = Vec::new();
    for (at, text) in texts.iter().enumerate() {
        for said in text.said() {
            let Some(line) = plain(said.text).filter(|_| !said.is_code && !said.is_heading())
            else {
                continue;
            };
            let spot = Spot::of(text.source, said.number, said.text);
            let Some((before, known)) = first.get(&line) else {
                first.insert(line, (at, spot));
                continue;
            };
            if *before == at {
                continue;
            }
            let pair = (*before, at);
            match pairs.iter_mut().find(|(known, _)| *known == pair) {
                Some((_, clash)) => {
                    if let About::Twice { more } = &mut clash.about {
                        *more += 1;
                    }
                }
                None => pairs.push((
                    pair,
                    Clash {
                        about: About::Twice { more: 0 },
                        spots: vec![known.clone(), spot],
                    },
                )),
            }
        }
    }
    pairs.into_iter().map(|(_, clash)| clash).collect()
}

fn plain(line: &str) -> Option<String> {
    let line = line.trim_start().trim_start_matches(['-', '*', '+', '>']);
    let words: Vec<&str> = line.split_whitespace().collect();
    let line = words.join(" ");
    let letters = line.chars().filter(|letter| letter.is_alphabetic()).count();
    let is_a_sentence = line.chars().count() >= SHORTEST && letters * 2 >= SHORTEST;
    (is_a_sentence && !line.starts_with('@')).then_some(line)
}
