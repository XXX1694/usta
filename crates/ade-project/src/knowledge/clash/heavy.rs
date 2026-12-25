use super::super::memory::left_out;
use super::super::source::{Sort, Source};
use super::super::sources::Knowledge;
use super::{About, Clash, Spot};

const MOST_LINES: usize = 200;
const MOST_LETTERS: usize = 40_000;
const MOST_FOR_AGENTS: usize = 15_000;

pub fn heavy(known: &Knowledge) -> Vec<Clash> {
    let mut found: Vec<Clash> = known
        .of(Sort::Rules)
        .filter(|source| source.is_there_from_the_start() && source.file.is_some())
        .filter_map(long)
        .collect();
    let at_start = |sort: Sort| {
        let mut listed: Vec<&Source> = known
            .of(sort)
            .filter(|source| source.is_there_from_the_start())
            .collect();
        listed.sort_by_key(|source| std::cmp::Reverse(source.tokens));
        listed
    };
    for index in at_start(Sort::Memory) {
        let left_out = index.file.as_deref().map_or(0, left_out);
        if left_out > 0 {
            found.push(Clash {
                about: About::LongMemory { left_out },
                spots: vec![Spot::whole(index)],
            });
        }
    }
    let skills = at_start(Sort::Skill);
    let tokens = whole(&skills);
    if tokens > known.most_for_skills {
        found.push(Clash {
            about: About::ManySkills {
                tokens,
                most: known.most_for_skills,
            },
            spots: heaviest(&skills),
        });
    }
    let agents = at_start(Sort::Agent);
    let tokens = whole(&agents);
    if tokens >= MOST_FOR_AGENTS {
        found.push(Clash {
            about: About::ManyAgents {
                tokens,
                most: MOST_FOR_AGENTS,
            },
            spots: heaviest(&agents),
        });
    }
    found
}

fn long(source: &Source) -> Option<Clash> {
    let about = if source.letters >= MOST_LETTERS {
        About::ManyLetters {
            letters: source.letters,
            advice: MOST_LETTERS,
        }
    } else if source.lines >= MOST_LINES {
        About::ManyLines {
            lines: source.lines,
            advice: MOST_LINES,
        }
    } else {
        return None;
    };
    Some(Clash {
        about,
        spots: vec![Spot::whole(source)],
    })
}

fn whole(listed: &[&Source]) -> usize {
    listed.iter().filter_map(|source| source.tokens).sum()
}

fn heaviest(listed: &[&Source]) -> Vec<Spot> {
    listed
        .iter()
        .take(2)
        .map(|source| Spot::whole(source))
        .collect()
}
