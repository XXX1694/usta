use super::source::{Owner, Sort, Source};
use super::sources::Knowledge;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Shares {
    pub ours: usize,
    pub plugins: usize,
    pub usta: usize,
    pub rest: usize,
}

impl Shares {
    pub fn whole(&self) -> usize {
        self.ours + self.plugins + self.usta + self.rest
    }
}

impl Knowledge {
    pub fn shares(&self, first_request: Option<usize>) -> Shares {
        let ours = self.share(|source| source.owner.is_written_here());
        let plugins = self.share(|source| matches!(source.owner, Owner::Plugin(_)));
        let usta = self.share(|source| source.owner == Owner::Usta);
        let known = ours + plugins + usta;
        Shares {
            ours,
            plugins,
            usta,
            rest: first_request.map_or(0, |whole| whole.saturating_sub(known)),
        }
    }

    fn share(&self, counts: impl Fn(&Source) -> bool) -> usize {
        let is_skill = |source: &Source| source.sort == Sort::Skill;
        let others = self.weighed(|source| counts(source) && !is_skill(source));
        let skills = self.weighed(|source| counts(source) && is_skill(source));
        let whole = self.weighed(is_skill);
        others + skills * whole.min(self.most_for_skills) / whole.max(1)
    }
}
