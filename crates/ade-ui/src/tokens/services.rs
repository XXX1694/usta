use std::time::Duration;

use super::scale::{Size, at};

pub const NAME: Size = at(92.);
pub const STATE: Size = at(80.);
pub const COUNT: Size = at(36.);
pub const ACT: Size = at(76.);
pub const LIST_LEAST: Size = at(64.);
pub const LOG_LEAST: Size = at(96.);
pub const MOST_GIVEN: usize = 300;
pub const GIVEN_STANDS: Duration = Duration::from_millis(600);
pub const LAST_LINES_COME: Duration = Duration::from_secs(1);
pub const ASKS_BEAT: Duration = Duration::from_millis(500);
pub const SHELL_IS_KNOWN_FOR: Duration = Duration::from_secs(60);
pub const ANSWER_COMES: Duration = Duration::from_secs(20);
pub const LOG_BEAT: Duration = Duration::from_millis(100);
pub const DOCKER_STARTS: Duration = Duration::from_secs(90);
