use ade_words::{self as say, Tongue, said_in, tongue};

use super::called::{Named, at};
use crate::toil::Toil;

const INTO: &str = "into ";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tense {
    Asked,
    Running,
    Done,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Verb {
    Start,
    Stop,
    Open,
    Read,
    Tap,
    Type,
    Press,
    Swipe,
    TapThrough,
    Begin,
    Check,
    Miss,
    Finish,
    Take,
    Save,
    LookAt,
    LookFor,
    Tell,
    Draw,
    Use,
    Watch,
    WriteTo,
    Offer,
    Install,
    Change,
    Record,
}

impl Verb {
    fn said(self, tense: Tense) -> &'static str {
        match (self, tense) {
            (Self::Start, Tense::Asked) => say::deeds::start_asked(),
            (Self::Stop, Tense::Asked) => say::deeds::stop_asked(),
            (Self::Open, Tense::Asked) => say::deeds::open_asked(),
            (Self::Read, Tense::Asked) => say::deeds::read_asked(),
            (Self::Tap, Tense::Asked) => say::deeds::tap_asked(),
            (Self::Type, Tense::Asked) => say::deeds::type_asked(),
            (Self::Press, Tense::Asked) => say::deeds::press_asked(),
            (Self::Swipe, Tense::Asked) => say::deeds::swipe_asked(),
            (Self::TapThrough, Tense::Asked) => say::deeds::tap_through_asked(),
            (Self::Begin, Tense::Asked) => say::deeds::begin_asked(),
            (Self::Check, Tense::Asked) => say::deeds::check_asked(),
            (Self::Miss, Tense::Asked) => say::deeds::miss_asked(),
            (Self::Finish, Tense::Asked) => say::deeds::finish_asked(),
            (Self::Take, Tense::Asked) => say::deeds::take_asked(),
            (Self::Save, Tense::Asked) => say::deeds::save_asked(),
            (Self::LookAt, Tense::Asked) => say::deeds::look_at_asked(),
            (Self::LookFor, Tense::Asked) => say::deeds::look_for_asked(),
            (Self::Tell, Tense::Asked) => say::deeds::tell_asked(),
            (Self::Draw, Tense::Asked) => say::deeds::draw_asked(),
            (Self::Use, Tense::Asked) => say::deeds::employ_asked(),
            (Self::Watch, Tense::Asked) => say::deeds::watch_asked(),
            (Self::WriteTo, Tense::Asked) => say::deeds::write_to_asked(),
            (Self::Offer, Tense::Asked) => say::deeds::offer_asked(),
            (Self::Install, Tense::Asked) => say::deeds::install_asked(),
            (Self::Change, Tense::Asked) => say::deeds::change_asked(),
            (Self::Record, Tense::Asked) => say::deeds::record_asked(),
            (Self::Start, Tense::Running) => say::deeds::start_running(),
            (Self::Stop, Tense::Running) => say::deeds::stop_running(),
            (Self::Open, Tense::Running) => say::deeds::open_running(),
            (Self::Read, Tense::Running) => say::deeds::read_running(),
            (Self::Tap, Tense::Running) => say::deeds::tap_running(),
            (Self::Type, Tense::Running) => say::deeds::type_running(),
            (Self::Press, Tense::Running) => say::deeds::press_running(),
            (Self::Swipe, Tense::Running) => say::deeds::swipe_running(),
            (Self::TapThrough, Tense::Running) => say::deeds::tap_through_running(),
            (Self::Begin, Tense::Running) => say::deeds::begin_running(),
            (Self::Check, Tense::Running) => say::deeds::check_running(),
            (Self::Miss, Tense::Running) => say::deeds::miss_running(),
            (Self::Finish, Tense::Running) => say::deeds::finish_running(),
            (Self::Take, Tense::Running) => say::deeds::take_running(),
            (Self::Save, Tense::Running) => say::deeds::save_running(),
            (Self::LookAt, Tense::Running) => say::deeds::look_at_running(),
            (Self::LookFor, Tense::Running) => say::deeds::look_for_running(),
            (Self::Tell, Tense::Running) => say::deeds::tell_running(),
            (Self::Draw, Tense::Running) => say::deeds::draw_running(),
            (Self::Use, Tense::Running) => say::deeds::employ_running(),
            (Self::Watch, Tense::Running) => say::deeds::watch_running(),
            (Self::WriteTo, Tense::Running) => say::deeds::write_to_running(),
            (Self::Offer, Tense::Running) => say::deeds::offer_running(),
            (Self::Install, Tense::Running) => say::deeds::install_running(),
            (Self::Change, Tense::Running) => say::deeds::change_running(),
            (Self::Record, Tense::Running) => say::deeds::record_running(),
            (Self::Start, Tense::Done) => say::deeds::start_done(),
            (Self::Stop, Tense::Done) => say::deeds::stop_done(),
            (Self::Open, Tense::Done) => say::deeds::open_done(),
            (Self::Read, Tense::Done) => say::deeds::read_done(),
            (Self::Tap, Tense::Done) => say::deeds::tap_done(),
            (Self::Type, Tense::Done) => say::deeds::type_done(),
            (Self::Press, Tense::Done) => say::deeds::press_done(),
            (Self::Swipe, Tense::Done) => say::deeds::swipe_done(),
            (Self::TapThrough, Tense::Done) => say::deeds::tap_through_done(),
            (Self::Begin, Tense::Done) => say::deeds::begin_done(),
            (Self::Check, Tense::Done) => say::deeds::check_done(),
            (Self::Miss, Tense::Done) => say::deeds::miss_done(),
            (Self::Finish, Tense::Done) => say::deeds::finish_done(),
            (Self::Take, Tense::Done) => say::deeds::take_done(),
            (Self::Save, Tense::Done) => say::deeds::save_done(),
            (Self::LookAt, Tense::Done) => say::deeds::look_at_done(),
            (Self::LookFor, Tense::Done) => say::deeds::look_for_done(),
            (Self::Tell, Tense::Done) => say::deeds::tell_done(),
            (Self::Draw, Tense::Done) => say::deeds::draw_done(),
            (Self::Use, Tense::Done) => say::deeds::employ_done(),
            (Self::Watch, Tense::Done) => say::deeds::watch_done(),
            (Self::WriteTo, Tense::Done) => say::deeds::write_to_done(),
            (Self::Offer, Tense::Done) => say::deeds::offer_done(),
            (Self::Install, Tense::Done) => say::deeds::install_done(),
            (Self::Change, Tense::Done) => say::deeds::change_done(),
            (Self::Record, Tense::Done) => say::deeds::record_done(),
        }
    }

    fn written(self, tense: Tense) -> &'static str {
        said_in(Tongue::English, || self.said(tense))
    }
}

pub struct Deed {
    pub tool: &'static str,
    pub step: &'static str,
    verb: Verb,
    unnamed: fn() -> &'static str,
}

const fn deed(
    (tool, step): (&'static str, &'static str),
    verb: Verb,
    unnamed: fn() -> &'static str,
) -> Deed {
    Deed {
        tool,
        step,
        verb,
        unnamed,
    }
}

pub const OURS: [Deed; 33] = [
    deed(("report_progress", ""), Verb::Tell, say::deeds::how_it_goes),
    deed(("list_devices", ""), Verb::LookFor, say::deeds::devices),
    deed(
        ("device_start", "device_start"),
        Verb::Start,
        say::deeds::a_device,
    ),
    deed(
        ("device_stop", "device_stop"),
        Verb::Stop,
        say::deeds::the_device,
    ),
    deed(("open_app", "open_app"), Verb::Open, say::deeds::an_app),
    deed(
        ("get_accessibility_tree", "read_screen"),
        Verb::Read,
        say::deeds::the_screen,
    ),
    deed(("device_tap", "tap"), Verb::Tap, say::deeds::the_screen),
    deed(("device_type", "type"), Verb::Type, say::deeds::some_text),
    deed(("device_key", "key"), Verb::Press, say::deeds::a_key),
    deed(
        ("device_swipe", "swipe"),
        Verb::Swipe,
        say::deeds::the_screen,
    ),
    deed(
        ("device_steps", "steps"),
        Verb::TapThrough,
        say::deeds::the_app,
    ),
    deed(
        ("verify_begin", "verify_begin"),
        Verb::Begin,
        say::deeds::the_app,
    ),
    deed(
        ("verify_check", "check_passed"),
        Verb::Check,
        say::deeds::the_screen,
    ),
    deed(
        ("verify_finish", "verify_finish"),
        Verb::Finish,
        say::deeds::the_check,
    ),
    deed(
        ("device_screenshot", "screenshot"),
        Verb::Take,
        say::deeds::a_screenshot,
    ),
    deed(("web_console", ""), Verb::Read, say::deeds::the_console),
    deed(("scenario_save", ""), Verb::Save, say::deeds::the_scenario),
    deed(
        ("scenario_list", ""),
        Verb::LookAt,
        say::deeds::the_scenarios,
    ),
    deed(
        ("scenario_run", "scenario_run"),
        Verb::Start,
        say::deeds::a_scenario,
    ),
    deed(
        ("scenario_result", ""),
        Verb::LookAt,
        say::deeds::the_result,
    ),
    deed(("scenario_stop", ""), Verb::Stop, say::deeds::the_scenario),
    deed(
        ("device_logs", "device_logs"),
        Verb::Read,
        say::deeds::the_log_of_a_phone,
    ),
    deed(
        ("device_install", "device_install"),
        Verb::Install,
        say::deeds::the_app_onto_a_phone,
    ),
    deed(
        ("device_run", "device_run"),
        Verb::Start,
        say::deeds::the_app_on_a_phone,
    ),
    deed(
        ("device_app", "device_app"),
        Verb::Change,
        say::deeds::the_app_on_a_phone,
    ),
    deed(
        ("device_link", "device_link"),
        Verb::Open,
        say::deeds::a_link_on_a_phone,
    ),
    deed(
        ("device_get", "device_get"),
        Verb::Save,
        say::deeds::a_file_from_a_phone,
    ),
    deed(
        ("device_put", "device_put"),
        Verb::Save,
        say::deeds::a_file_onto_a_phone,
    ),
    deed(
        ("device_record", "device_record"),
        Verb::Record,
        say::deeds::the_screen_of_a_phone,
    ),
    deed(("draw_diagram", ""), Verb::Draw, say::deeds::a_diagram),
    deed(("draw_chart", ""), Verb::Draw, say::deeds::a_chart),
    deed(("draw_picture", ""), Verb::Draw, say::deeds::a_picture),
    deed(("suggest_rule", ""), Verb::Offer, say::deeds::a_rule),
];

pub(super) const FAILED_CHECK: Deed = deed(("", "check_failed"), Verb::Miss, say::deeds::it_itself);

pub(super) const CLAUDES: [Deed; 9] = [
    deed(("WebFetch", ""), Verb::Read, say::deeds::a_page),
    deed(("Skill", ""), Verb::Use, say::deeds::a_skill),
    deed(("SlashCommand", ""), Verb::Use, say::deeds::a_command),
    deed(("KillShell", ""), Verb::Stop, say::deeds::a_command),
    deed(("TaskStop", ""), Verb::Stop, say::deeds::a_task),
    deed(("BashOutput", ""), Verb::Read, say::deeds::the_output),
    deed(("TaskOutput", ""), Verb::Read, say::deeds::the_output),
    deed(("Monitor", ""), Verb::Watch, say::deeds::a_watched_command),
    deed(
        ("SendMessage", ""),
        Verb::WriteTo,
        say::deeds::an_agent_to_write_to,
    ),
];

type Word = fn() -> &'static str;

const DEVICES: &[Word] = &[
    say::deeds::a_web_page,
    say::deeds::the_web_page,
    say::deeds::an_ios_simulator,
    say::deeds::an_android_emulator,
];

const APPS: &[Word] = &[
    say::deeds::settings_app,
    say::deeds::messages_app,
    say::deeds::photos_app,
    say::deeds::the_home_screen,
];

const WAYS: &[Word] = &[
    say::deeds::up,
    say::deeds::down,
    say::deeds::left,
    say::deeds::right,
];

const SECRETS: &[Word] = &[say::deeds::a_hidden_password];

impl Deed {
    pub(super) fn toil(&self) -> Toil {
        match self.verb {
            Verb::Read | Verb::LookAt | Verb::LookFor | Verb::Open | Verb::Check => Toil::Reads,
            Verb::WriteTo => Toil::Writes,
            _ => Toil::Thinks,
        }
    }

    fn own_words(&self) -> &'static [Word] {
        match self.verb {
            Verb::Start | Verb::Stop => DEVICES,
            Verb::Open | Verb::TapThrough => APPS,
            Verb::Swipe => WAYS,
            Verb::Type => SECRETS,
            _ => &[],
        }
    }

    fn shown<'a>(&self, named: &'a str) -> &'a str {
        let mut own = self.own_words().iter();
        let known = own.find(|word| said_in(Tongue::English, **word) == named);
        known.map_or(named, |word| word())
    }

    pub fn say(&self, tense: Tense, named: Option<&str>) -> String {
        self.say_at(tense, named, None)
    }

    pub(super) fn say_of(&self, tense: Tense, named: &Named) -> String {
        if tongue() == Tongue::English {
            return self.say(tense, Some(&named.said));
        }
        let (what, device) = named.apart();
        match what.strip_prefix(INTO).filter(|_| self.verb == Verb::Type) {
            Some(field) => {
                let into = say::deeds::into_a_field(field);
                at(
                    &say::deeds::with_a_thing(self.verb.said(tense), into),
                    device,
                )
            }
            None => self.say_at(tense, Some(what), device),
        }
    }

    fn say_at(&self, tense: Tense, named: Option<&str>, device: Option<&str>) -> String {
        let named = named.map(str::trim).filter(|named| !named.is_empty());
        let named = named.filter(|named| *named != said_in(Tongue::English, self.unnamed));
        let verb = self.verb.said(tense);
        match named {
            Some(named) => at(&say::deeds::with_a_name(verb, self.shown(named)), device),
            None => at(&say::deeds::with_a_thing(verb, (self.unnamed)()), device),
        }
    }

    pub(super) fn does_now<'a>(&self, running: &'a str) -> Option<Option<&'a str>> {
        let verb = self.verb.written(Tense::Running);
        let named = running.strip_prefix(verb)?.strip_prefix(' ')?;
        let unnamed = said_in(Tongue::English, self.unnamed);
        Some((named != unnamed).then_some(named))
    }

    pub(super) fn named_in<'a>(&self, said: &'a str) -> Option<&'a str> {
        let tenses = [Tense::Running, Tense::Done, Tense::Asked].into_iter();
        let mut verbs = tenses.map(|tense| self.verb.written(tense));
        verbs.find_map(|verb| said.strip_prefix(verb)?.strip_prefix(' '))
    }
}
