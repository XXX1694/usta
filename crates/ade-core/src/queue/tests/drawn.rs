use std::collections::BTreeSet;

use super::*;

const NIGHT: &str = include_str!("../../../../../docs/NIGHT.md");

fn drawn() -> BTreeSet<(String, String)> {
    let mut drawings = NIGHT.split("```mermaid").skip(1);
    let steps = drawings.next().unwrap().split("```").next().unwrap();
    let arrows = steps.lines().filter_map(|line| line.split_once(" --> "));
    let arrows = arrows.map(|(from, rest)| (from.trim(), rest.split(':').next().unwrap()));
    let own = arrows.filter(|(from, to)| *from != "[*]" && *to != "[*]");
    own.map(|(from, to)| (from.to_owned(), to.to_owned()))
        .collect()
}

#[test]
fn the_drawing_of_a_night_has_every_way_a_task_can_go_and_no_other() {
    let mut gone = BTreeSet::new();
    for seed in 0..3_000 {
        let mut dice = Dice(seed);
        let mut task = waiting();
        for _ in 0..120 {
            let mut news = every_news(time::now());
            let news = news.swap_remove(dice.throws(news.len())).1;
            let Ok(moved) = task.meets(news, time::now()) else {
                continue;
            };
            if moved.task.step != task.step {
                gone.insert((format!("{:?}", task.step), format!("{:?}", moved.task.step)));
            }
            task = moved.task;
        }
    }
    let drawn = drawn();
    let not_drawn: Vec<_> = gone.difference(&drawn).collect();
    let never_gone: Vec<_> = drawn.difference(&gone).collect();
    assert!(not_drawn.is_empty(), "docs/NIGHT.md lacks {not_drawn:?}");
    assert!(never_gone.is_empty(), "no task goes {never_gone:?}");
}
