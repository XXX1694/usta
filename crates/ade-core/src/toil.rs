const READS: [&str; 12] = [
    "Reading",
    "Searching",
    "Looking",
    "Checking",
    "Reviewing",
    "Comparing",
    "Exploring",
    "Finding",
    "Opening",
    "Walking",
    "Inspecting",
    "Fetching",
];
const WRITES: [&str; 11] = [
    "Editing",
    "Writing",
    "Working",
    "Adding",
    "Fixing",
    "Creating",
    "Updating",
    "Moving",
    "Renaming",
    "Replacing",
    "Removing",
];

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Toil {
    #[default]
    Thinks,
    Reads,
    Writes,
    Checks,
    Waits,
}

impl Toil {
    pub fn of(activity: Option<&str>) -> Self {
        let Some(verb) = activity.and_then(|said| said.split_whitespace().next()) else {
            return Toil::Thinks;
        };
        if READS.contains(&verb) {
            Toil::Reads
        } else if WRITES.contains(&verb) {
            Toil::Writes
        } else {
            Toil::Thinks
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::deeds;
    use crate::fact::Fact;
    use ade_words::Told;

    #[test]
    fn the_first_word_tells_what_the_agent_does() {
        for (said, toil) in [
            ("Reading split_sheet.dart", Toil::Reads),
            ("Searching the project", Toil::Reads),
            ("Searching the web", Toil::Reads),
            ("Editing auth_bloc.dart", Toil::Writes),
            ("Writing the PaymentsList test", Toil::Writes),
            ("Working on AuthBloc", Toil::Writes),
            ("Running flutter test", Toil::Thinks),
            ("Two subagents share the phone", Toil::Thinks),
            ("", Toil::Thinks),
        ] {
            assert_eq!(Toil::of(Some(said)), toil, "{said}");
        }
        assert_eq!(Toil::of(None), Toil::Thinks);
    }

    fn drawn(toil: Toil) -> Toil {
        match toil {
            Toil::Checks | Toil::Waits => Toil::Thinks,
            toil => toil,
        }
    }

    #[test]
    fn a_fact_is_drawn_as_its_sentence_was() {
        for (key, _) in Told::ENGLISH {
            let part = |name: &str| match name {
                "n" | "tries" => Some("2".to_owned()),
                _ => Some("harbor".to_owned()),
            };
            let fact = Fact::Told(Told::of(key, part).unwrap());
            let said = fact.in_english();
            assert_eq!(drawn(fact.toil()), Toil::of(Some(&said)), "{said}");
        }
        for tool in deeds::tools() {
            let named = Some("harbor".to_owned());
            let fact = Fact::Deed { tool, named };
            let said = fact.in_english();
            assert_eq!(drawn(fact.toil()), Toil::of(Some(&said)), "{said}");
        }
        let checks = Told::Checking {
            name: "tests".to_owned(),
        };
        assert_eq!(Fact::Told(checks).toil(), Toil::Checks);
        let waits = Told::SubagentsWorking { n: 3 };
        assert_eq!(Fact::Told(waits).toil(), Toil::Waits);
    }
}
