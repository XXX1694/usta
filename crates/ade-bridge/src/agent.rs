use crate::event::Common;

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub(crate) enum Agent {
    Main,
    Sub(String),
}

impl Agent {
    pub(crate) fn of(common: &Common) -> Self {
        common
            .agent_id
            .clone()
            .filter(|id| !id.is_empty())
            .map_or(Agent::Main, Agent::Sub)
    }

    pub(crate) fn is_main(&self) -> bool {
        *self == Agent::Main
    }
}

#[derive(Clone, Copy, Debug)]
pub(crate) enum Whose<'a> {
    Only(&'a Agent),
    Everyone,
}

impl Whose<'_> {
    pub(crate) fn covers(self, agent: &Agent) -> bool {
        match self {
            Whose::Only(one) => one == agent,
            Whose::Everyone => true,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_an_agent_id_makes_a_subagent() {
        let mut common = Common {
            agent_type: Some("reviewer".to_owned()),
            ..Common::default()
        };
        assert_eq!(Agent::of(&common), Agent::Main);
        common.agent_id = Some(String::new());
        assert_eq!(Agent::of(&common), Agent::Main);
        common.agent_id = Some("a1".to_owned());
        assert_eq!(Agent::of(&common), Agent::Sub("a1".to_owned()));
    }
}
