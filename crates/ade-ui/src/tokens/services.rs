use std::time::Duration;

use super::scale::{Size, at};

pub const NAME: Size = at(104.);
<<<<<<< HEAD
pub const STATE: Size = at(72.);
pub const COUNT: Size = at(36.);
=======
>>>>>>> super/services-give
pub const LIST_SHARE: f32 = 0.4;
pub const MOST_GIVEN: usize = 300;
pub const GIVEN_STANDS: Duration = Duration::from_millis(600);
pub const LAST_LINES_COME: Duration = Duration::from_secs(1);
pub const ASKS_BEAT: Duration = Duration::from_millis(500);
pub const LOG_BEAT: Duration = Duration::from_millis(100);
pub const DOCKER_STARTS: Duration = Duration::from_secs(90);
