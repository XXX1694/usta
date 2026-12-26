use std::sync::{Arc, Barrier};
use std::time::Duration;

#[derive(Clone, Default)]
pub struct Traits {
    pub sign_in: Option<&'static str>,
    pub total: Option<&'static str>,
    pub lacks: Option<&'static str>,
    pub slow: Duration,
    pub refuses: Option<&'static str>,
    pub keeps: Option<&'static str>,
    pub breaks: bool,
    pub crashes: bool,
    pub will_not_start: bool,
    pub meets: Option<Arc<Barrier>>,
    pub paints: Option<[u8; 3]>,
    pub ticks: bool,
    pub restless: bool,
    pub wide: u32,
    pub mood: &'static str,
    pub hides_the_button: bool,
    pub button_of_a_browser: bool,
}
