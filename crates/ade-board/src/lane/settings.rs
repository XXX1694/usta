use super::Player;
use crate::seat::Doing;

impl<'a> Player<'a> {
    fn app(&self) -> Result<&'a str, String> {
        let platform = self.script.platform;
        let app = self.script.scenario.apps.get(&platform);
        app.map(String::as_str).ok_or_else(|| {
            format!(
                "the scenario names no app for {0}: add {0} under [apps]",
                platform.word()
            )
        })
    }

    pub fn prepare(&mut self) -> Result<(), String> {
        let app = self.app()?;
        self.seat.quit_app(app)?;
        for setting in self.script.variant.before_the_app() {
            self.stopped()?;
            let before = self
                .seat
                .set(&setting, app)
                .map_err(|why| format!("the {} could not be set: {why}", setting.name()))?;
            self.changed.push(before);
        }
        self.stopped()?;
        self.seat.act(&Doing::Open(app))?;
        self.settle()?;
        if let Some(setting) = self.script.variant.after_the_app() {
            let before = self
                .seat
                .set(&setting, app)
                .map_err(|why| format!("the {} could not be set: {why}", setting.name()))?;
            self.changed.push(before);
            self.settle()?;
        }
        Ok(())
    }

    pub fn put_back(&mut self) -> Vec<String> {
        let mut left = Vec::new();
        while let Some(before) = self.changed.pop() {
            if let Err(why) = self.seat.put_back(&before) {
                let was = if before.was().is_empty() {
                    "it was not set before".to_owned()
                } else {
                    format!("it was {}", before.said())
                };
                left.push(format!(
                    "The {} could not be put back ({why}), {was}.",
                    before.setting
                ));
            }
        }
        left
    }
}
