use ade_core::forge::PrId;
use ade_words as say;

use super::next::Other;
use crate::cockpit::GitView;
use crate::forge::PrOther;
use crate::publish::Sends;
use crate::turning::{Deed, Stage};

impl Other {
    pub(super) fn stands_alone(self, view: &GitView) -> bool {
        match self {
            Other::Push => false,
            Other::Terminal => true,
            _ => view.files.is_empty(),
        }
    }

    pub(super) fn label(
        self,
        sends: &Sends,
        base: &str,
        pr: Option<&PrId>,
        (told, resolves): (Option<&str>, &str),
    ) -> String {
        let server = pr.map_or("", |pr| pr.repo.kind.name());
        let said = match self {
            Other::Push => Deed::sending(sends.is_to_github).word(Stage::Rests),
            Other::OpenPr => say::acts::open_pr(),
            Other::OpenThere => say::pr::open_there_dots(),
            Other::Merge => return say::next::merge_here(base),
            Other::AddServer => say::next::add_a_server(),
            Other::Terminal => say::next::open_terminal(),
            Other::AskToResolve => return resolves.to_owned(),
            Other::GiveUpMerge => say::code::give_up_dots(),
            Other::DiscardAll => say::next::discard_all(),
            Other::Pr(PrOther::OpenPage) => return say::pr::open_page(server),
            Other::Pr(PrOther::RunAgain) => say::pr::run_again(),
            Other::Pr(PrOther::MergeAnyway) => say::pr::merge_anyway(),
            Other::Pr(PrOther::DeleteTheBranch) => say::pr::delete_the_branch(),
            Other::Pr(PrOther::CloseTheIssue) => say::issue::close_dots(),
            Other::Pr(PrOther::WriteToTheIssue) => match told {
                Some(when) => return say::issue::write_again(when),
                None => say::issue::write_there(),
            },
            Other::Pr(PrOther::StopFixing) => say::pr::stop_fixing(),
            Other::Pr(PrOther::AskToResolve) => return resolves.to_owned(),
        };
        said.to_owned()
    }
}
