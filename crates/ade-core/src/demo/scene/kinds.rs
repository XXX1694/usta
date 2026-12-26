use super::Scene;

impl Scene {
    pub fn is_home(self) -> bool {
        matches!(
            self,
            Scene::Home
                | Scene::HomeAway
                | Scene::Collide
                | Scene::Queue
                | Scene::Morning
                | Scene::VariantsHome
        )
    }

    pub fn has_a_collision(self) -> bool {
        self == Scene::Collide
    }

    pub fn has_real_files(self) -> bool {
        matches!(
            self,
            Scene::Saves | Scene::SavesPr | Scene::Parted | Scene::PartedHere
        )
    }

    pub fn has_a_phone(self) -> bool {
        matches!(self, Scene::Preview | Scene::PreviewPair | Scene::Phones)
    }

    pub fn has_a_team(self) -> bool {
        matches!(
            self,
            Scene::Team | Scene::TeamOne | Scene::TeamNamed | Scene::TeamLong | Scene::TeamCrowd
        )
    }

    pub fn is_after_an_absence(self) -> bool {
        matches!(self, Scene::HomeAway | Scene::Morning)
    }

    pub(super) fn has_points(self) -> bool {
        matches!(self, Scene::Return | Scene::ReturnBusy)
    }

    pub fn seeks_when_it_broke(self) -> bool {
        matches!(
            self,
            Scene::Broke | Scene::BrokeSeeks | Scene::BrokeFound | Scene::BrokeUnsteady
        )
    }

    pub fn has_a_board(self) -> bool {
        matches!(self, Scene::Board | Scene::BoardReport)
    }

    pub fn has_a_pr(self) -> bool {
        matches!(
            self,
            Scene::PrFailed
                | Scene::PrGreen
                | Scene::PrTalk
                | Scene::PrMerged
                | Scene::PrForm
                | Scene::PrWayIn
                | Scene::PrMends
                | Scene::PrStopped
                | Scene::Road
                | Scene::SavesPr
        )
    }
}
