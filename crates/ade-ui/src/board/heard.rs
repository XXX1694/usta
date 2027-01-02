use std::cmp::Reverse;
use std::sync::Arc;

use ade_board::{LaneIs, LaneState, RunState};
use ade_words::{self as say, Tongue, said_in};

use super::words::the_rest_of;

const BETWEEN: &str = ", ";
const WEB: &str = "web";

#[derive(Default)]
pub(super) struct Heard(Option<(Arc<RunState>, Tongue, Arc<RunState>)>);

impl Heard {
    pub(super) fn of(&mut self, run: &Arc<RunState>) -> Arc<RunState> {
        let tongue = say::tongue();
        if tongue == Tongue::English {
            return Arc::clone(run);
        }
        let known = self.0.as_ref();
        let known = known.filter(|(of, spoken, _)| Arc::ptr_eq(of, run) && *spoken == tongue);
        if let Some((_, _, told)) = known {
            return Arc::clone(told);
        }
        let told = Arc::new(in_this_tongue(run));
        self.0 = Some((Arc::clone(run), tongue, Arc::clone(&told)));
        told
    }
}

pub(super) fn variant(words: &str) -> String {
    let words = words.split(BETWEEN).map(say::again);
    words.collect::<Vec<_>>().join(BETWEEN)
}

fn device<'a>(lane: &LaneState, name: &'a str) -> &'a str {
    match (lane.platform.as_str(), name) {
        (WEB, page) if page == said_in(Tongue::English, say::board::web_page) => {
            say::board::web_page()
        }
        _ => name,
    }
}

fn name_of(lane: &LaneState) -> String {
    let own = format!("{BETWEEN}{}", lane.variant);
    match lane.name.strip_suffix(&own) {
        Some(name) => format!("{}{BETWEEN}{}", device(lane, name), variant(&lane.variant)),
        None => device(lane, &lane.name).to_owned(),
    }
}

fn in_this_tongue(run: &RunState) -> RunState {
    let mut names: Vec<(&str, String)> = run
        .lanes
        .iter()
        .map(|lane| (lane.name.as_str(), name_of(lane)))
        .collect();
    names.sort_by_key(|(was, _)| Reverse(was.len()));
    let again = |text: &str| {
        let told = say::again(text).into_owned();
        names
            .iter()
            .fold(told, |told, (was, name)| told.replace(was, name))
    };
    let mut told = run.clone();
    told.conclusion = again(the_rest_of(run));
    for step in &mut told.steps {
        *step = again(step);
    }
    for difference in &mut told.differences {
        difference.words = again(&difference.words);
    }
    for lane in &mut told.lanes {
        lane.name = name_of(lane);
        lane.variant = variant(&lane.variant);
        lane.unseen = lane.unseen.as_deref().map(again);
        if let LaneIs::Waiting { why } | LaneIs::Failed { why, .. } = &mut lane.state {
            *why = again(why);
        }
        for step in &mut lane.steps {
            step.why = step.why.as_deref().map(again);
        }
    }
    told
}

#[cfg(test)]
mod tests {
    use ade_board::{Difference, DifferenceIs, RunIs, StepState};
    use ade_words::here;

    use super::*;
    use crate::board::words::{for_the_agent, lane_says};

    fn run() -> Arc<RunState> {
        let why = "looked for the button \"Pay\", the screen shows \"Cart\"";
        let lane = |name: &str, variant: &str, state: LaneIs| LaneState {
            name: name.to_owned(),
            variant: variant.to_owned(),
            state,
            steps: vec![StepState {
                why: Some(why.to_owned()),
                ..StepState::default()
            }],
            ..LaneState::default()
        };
        let failed = LaneIs::Failed {
            step: Some(0),
            why: why.to_owned(),
        };
        let waits = LaneIs::Waiting {
            why: "Waits: the Mac is short of memory.".to_owned(),
        };
        Arc::new(RunState {
            scenario: "Buy a ticket".to_owned(),
            is: RunIs::Failed,
            steps: vec!["Tap the button \"Pay\"".to_owned()],
            lanes: vec![
                lane("Pixel 9, dark", "dark", failed),
                lane("iPhone 17", "", waits),
            ],
            differences: vec![Difference {
                step: 0,
                lane: 0,
                is: DifferenceIs::Text,
                words: "Pixel 9, dark shows no text, the other \"Pay\".".to_owned(),
            }],
            conclusion: format!(
                "Buy a ticket passed on 0 of 2 lanes. Pixel 9, dark failed at step 1 (Tap the \
                 button \"Pay\"): {why}. Only this device fails."
            ),
            ..RunState::default()
        })
    }

    #[test]
    fn a_web_page_is_called_in_the_tongue_of_the_person_and_so_is_its_variant() {
        let page = |name: &str, variant: &str| LaneState {
            name: name.to_owned(),
            platform: "web".to_owned(),
            variant: variant.to_owned(),
            ..LaneState::default()
        };
        let run = RunState {
            lanes: vec![page("Web page", ""), page("Web page, dark", "dark")],
            differences: vec![Difference {
                step: 0,
                lane: 1,
                is: DifferenceIs::Text,
                words: "Web page, dark shows no text, the other \"Pay\".".to_owned(),
            }],
            ..RunState::default()
        };
        let _here = here(Tongue::Russian);
        let told = Heard::default().of(&Arc::new(run));
        assert_eq!(told.lanes[0].name, "Веб-страница");
        assert_eq!(told.lanes[1].name, "Веб-страница, тёмная");
        assert!(
            told.differences[0]
                .words
                .starts_with("Веб-страница, тёмная:"),
            "{}",
            told.differences[0].words
        );
    }

    #[test]
    fn the_same_run_is_english_for_the_agent_and_russian_for_a_person() {
        let run = run();
        let mut heard = Heard::default();
        assert!(Arc::ptr_eq(&heard.of(&run), &run));

        let _here = here(Tongue::Russian);
        let told = heard.of(&run);

        assert_eq!(told.steps, ["Нажать: кнопка «Pay»"]);
        assert_eq!(told.lanes[0].name, "Pixel 9, тёмная");
        assert_eq!(
            told.conclusion,
            "Pixel 9, тёмная, не вышло на шаге 1 (Нажать: кнопка «Pay»): не нашлось: кнопка \
             «Pay». На экране есть: «Cart». Не проходит только это устройство."
        );
        assert_eq!(
            told.differences[0].words,
            "Pixel 9, тёмная: без текста, а на другой «Pay»."
        );
        let waits = lane_says(&told, &told.lanes[1], false).1;
        assert_eq!(waits, "Маку не хватает памяти");
        assert!(for_the_agent(&run).starts_with(&run.conclusion));
        assert!(
            Arc::ptr_eq(&heard.of(&run), &told),
            "told once, not on each frame"
        );
    }
}
