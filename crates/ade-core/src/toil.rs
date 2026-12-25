#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Toil {
    #[default]
    Thinks,
    Reads,
    Writes,
    Checks,
    Waits,
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fact::Fact;

    #[test]
    fn a_fact_tells_what_the_agent_does() {
        for (said, toil) in [
            ("Reading split_sheet.dart", Some(Toil::Reads)),
            ("Searching the project", Some(Toil::Reads)),
            ("Searching the web", Some(Toil::Reads)),
            ("Editing auth_bloc.dart", Some(Toil::Writes)),
            ("Writing the PaymentsList test", Some(Toil::Writes)),
            ("Updating tasks", Some(Toil::Writes)),
            ("Checking: tests", Some(Toil::Checks)),
            ("3 subagents working", Some(Toil::Waits)),
            ("Running flutter test", Some(Toil::Checks)),
            ("Running npm install", Some(Toil::Thinks)),
            ("Opening Harbor on Pixel 9 Pro", Some(Toil::Reads)),
            ("Drawing a diagram", Some(Toil::Thinks)),
            ("Walking through sign-in on the phone", Some(Toil::Reads)),
            ("Two subagents share the phone", None),
            ("", None),
        ] {
            assert_eq!(Fact::recalled(said).map(|fact| fact.toil()), toil, "{said}");
        }
        for (tool, toil) in [
            ("mcp__usta__get_accessibility_tree", Toil::Reads),
            ("mcp__usta__verify_check", Toil::Checks),
            ("SendMessage", Toil::Writes),
            ("mcp__usta__device_tap", Toil::Thinks),
            ("nothing_known", Toil::Thinks),
        ] {
            assert_eq!(crate::deeds::toil(tool), toil, "{tool}");
        }
    }
}
