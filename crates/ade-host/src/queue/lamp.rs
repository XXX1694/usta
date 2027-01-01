use super::drive::Drive;

impl Drive {
    pub(super) fn hears_of_the_lamp(&self, is_wanted: bool) {
        let tell = &self.grounds.lamp;
        tell.send_if_modified(|known| std::mem::replace(known, is_wanted) != is_wanted);
    }

    pub(super) fn wants_the_lamp_as_before(&self) {
        let was_wanted = self.outfit.as_ref().is_some_and(|outfit| outfit.menu_bar);
        self.hears_of_the_lamp(was_wanted);
    }
}
