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
}
