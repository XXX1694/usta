use std::collections::HashMap;

use super::text::{Said, Text};
use super::{About, Clash, Spot};

const SHORTEST: usize = 30;

pub fn twice(texts: &[&Text]) -> Vec<Clash> {
    let mut first: HashMap<String, (usize, &Said)> = HashMap::new();
    let mut pairs: Vec<((usize, usize), Clash)> = Vec::new();
    for (at, text) in texts.iter().enumerate() {
        for said in &text.said {
            let Some(line) = plain(said) else {
                continue;
            };
            let Some((before, known)) = first.get(&line) else {
                first.insert(line, (at, said));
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
                        spots: vec![
                            Spot::of(texts[*before].source, known.number, known.text),
                            Spot::of(text.source, said.number, said.text),
                        ],
                    },
                )),
            }
        }
    }
    pairs.into_iter().map(|(_, clash)| clash).collect()
}

fn plain(said: &Said) -> Option<String> {
    if said.is_code || said.is_heading() || said.text.len() < SHORTEST {
        return None;
    }
    let line = said.text.trim_start();
    let line = line.trim_start_matches(['-', '*', '+', '>']).trim_start();
    if line.starts_with('@') {
        return None;
    }
    let words: Vec<&str> = line.split_whitespace().collect();
    let line = words.join(" ");
    let letters = line.chars().filter(|letter| letter.is_alphabetic());
    let is_a_sentence = letters.count() * 2 >= SHORTEST && line.chars().count() >= SHORTEST;
    is_a_sentence.then_some(line)
}
