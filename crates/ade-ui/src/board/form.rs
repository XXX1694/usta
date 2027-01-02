use std::collections::BTreeMap;
use std::path::PathBuf;

use ade_board::{Kept, Limit, Order, Platform, Scenario, Variant};
use ade_core::{ProjectId, SessionId};
use ade_mcp::Listed;
use ade_words as say;
use gpui_kit::component::input::{InputEvent, InputState};
use gpui_kit::prelude::*;
use gpui_kit::{App, Context, Entity, ScrollHandle, Subscription, Window};

use super::desk::{Desk, Place};
use super::unread::Unread;
use super::variants::capital;
use crate::cockpit::{CenterView, Cockpit};

pub(super) const MOST_VARIANTS: usize = 6;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Wish {
    pub project: Option<ProjectId>,
    pub scenario: Option<String>,
}

#[derive(Clone, Debug, PartialEq)]
pub(super) struct Home {
    pub session: Option<SessionId>,
    pub project: ProjectId,
    pub name: String,
    pub root: PathBuf,
}

pub struct StartForm {
    pub(super) cockpit: Entity<Cockpit>,
    pub(super) desk: Entity<Desk>,
    pub(super) scroll: ScrollHandle,
    pub(super) variants: Vec<Variant>,
    secrets: BTreeMap<String, Entity<InputState>>,
    scenario: Option<String>,
    devices: Option<Vec<String>>,
    seen_for: Option<PathBuf>,
    _subscriptions: [Subscription; 2],
}

pub(super) fn platform_of(device: &Listed) -> Option<Platform> {
    Platform::of_device(&device.id)
}

pub(super) fn name_of(device: &Listed) -> &str {
    match platform_of(device) {
        Some(Platform::Web) => say::board::web_page(),
        _ => &device.name,
    }
}

pub(super) fn offered(devices: &[Listed]) -> Vec<&Listed> {
    let is_the_same = |one: &Listed, other: &Listed| {
        platform_of(one) == platform_of(other) && one.name == other.name && one.id != other.id
    };
    devices
        .iter()
        .filter(|device| {
            device.is_on
                || !devices
                    .iter()
                    .any(|other| other.is_on && is_the_same(device, other))
        })
        .collect()
}

pub(super) fn at_once(platforms: &[(Platform, usize)], limit: Limit) -> usize {
    let mut going = Vec::new();
    for (platform, variants) in platforms {
        let own = if *platform == Platform::Web {
            *variants
        } else {
            1
        };
        for _ in 0..own {
            if limit.holds(&going, *platform) {
                going.push(*platform);
            }
        }
    }
    going.len()
}

impl StartForm {
    pub fn new(cockpit: Entity<Cockpit>, cx: &mut Context<Self>) -> Self {
        let desk = cockpit.read(cx).desk().clone();
        let subscriptions = [
            cx.observe(&cockpit, |this, _, cx| this.follow(cx)),
            cx.observe(&desk, |this, _, cx| this.follow(cx)),
        ];
        Self {
            cockpit,
            desk,
            scroll: ScrollHandle::new(),
            variants: vec![Variant::default()],
            secrets: BTreeMap::new(),
            scenario: None,
            devices: None,
            seen_for: None,
            _subscriptions: subscriptions,
        }
    }

    pub(super) fn home(&self, cx: &App) -> Option<Home> {
        let view = self.cockpit.read(cx);
        let state = view.state();
        let wished = self.desk.read(cx).wish().project;
        let session = view.selected_session();
        let session = session.filter(|session| {
            wished.is_none_or(|wished| session.project_id == Some(wished)) && session.is_active()
        });
        let project = wished
            .or_else(|| session.and_then(|session| session.project_id))
            .or_else(|| state.projects().first().map(|project| project.id))?;
        let project = state.project(project)?;
        let root = session.map_or(&project.root, |session| &session.project_root);
        Some(Home {
            session: session.map(|session| session.id),
            project: project.id,
            name: project.name.clone(),
            root: root.clone(),
        })
    }

    fn follow(&mut self, cx: &mut Context<Self>) {
        let is_seen = self.cockpit.read(cx).view() == CenterView::Board
            && *self.desk.read(cx).place() == Place::Start;
        if !is_seen {
            self.seen_for = None;
            self.forget_the_secrets();
            return;
        }
        let Some(home) = self.home(cx) else {
            cx.notify();
            return;
        };
        if self.seen_for.as_ref() != Some(&home.root) {
            self.seen_for = Some(home.root.clone());
            self.devices = None;
            let wished = self.desk.read(cx).wish().scenario.clone();
            self.scenario = wished.or(self.scenario.take());
            let desk = self.desk.clone();
            cx.defer(move |cx| {
                desk.update(cx, |desk, cx| desk.look_around(home.root, cx));
            });
        }
        cx.notify();
    }

    pub(super) fn kept<'a>(&self, cx: &'a App) -> Option<&'a Result<Vec<Kept>, Unread>> {
        self.desk.read(cx).saved(&self.home(cx)?.root)
    }

    pub(super) fn usable<'a>(&self, cx: &'a App) -> Vec<(&'a str, &'a Scenario)> {
        let kept = self.kept(cx).and_then(|kept| kept.as_ref().ok());
        kept.into_iter()
            .flatten()
            .filter_map(|kept| Some((kept.file.as_str(), kept.scenario.as_ref().ok()?)))
            .collect()
    }

    pub(super) fn chosen<'a>(&self, cx: &'a App) -> Option<(&'a str, &'a Scenario)> {
        let usable = self.usable(cx);
        let wanted = self.scenario.as_deref();
        let named = |(file, scenario): &&(&str, &Scenario)| {
            wanted.is_some_and(|wanted| *file == wanted || scenario.name == wanted)
        };
        usable.iter().find(named).or(usable.first()).copied()
    }

    pub fn choose(&mut self, file: &str, cx: &mut Context<Self>) {
        self.scenario = Some(file.to_owned());
        cx.notify();
    }

    pub(super) fn ask_for_secrets(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let wanted: Vec<String> = self
            .chosen(cx)
            .map(|(_, scenario)| scenario.placeholders())
            .into_iter()
            .flatten()
            .map(str::to_owned)
            .collect();
        self.secrets.retain(|name, _| wanted.contains(name));
        for name in wanted {
            if self.secrets.contains_key(&name) {
                continue;
            }
            let input = cx.new(|cx| InputState::new(window, cx).masked(true));
            cx.subscribe(&input, |_, _, event: &InputEvent, cx| {
                if matches!(event, InputEvent::Change) {
                    cx.notify();
                }
            })
            .detach();
            self.secrets.insert(name, input);
        }
    }

    fn forget_the_secrets(&mut self) {
        self.secrets.clear();
    }

    pub fn secrets(&self) -> &BTreeMap<String, Entity<InputState>> {
        &self.secrets
    }

    pub(super) fn plays_on(&self, device: &Listed, cx: &App) -> bool {
        let platform = platform_of(device);
        let has_an_app = |(_, scenario): (&str, &Scenario)| {
            platform.is_some_and(|platform| scenario.apps.contains_key(&platform))
        };
        device.ready && self.chosen(cx).is_some_and(has_an_app)
    }

    pub(super) fn picked<'a>(&self, cx: &'a App) -> Vec<&'a Listed> {
        let Some(devices) = self.desk.read(cx).devices() else {
            return Vec::new();
        };
        let able = offered(devices)
            .into_iter()
            .filter(|device| self.plays_on(device, cx));
        match &self.devices {
            Some(picked) => able.filter(|device| picked.contains(&device.id)).collect(),
            None => {
                let able: Vec<&Listed> = able.collect();
                let without_waiting: Vec<&Listed> = able
                    .iter()
                    .copied()
                    .filter(|it| it.is_on || platform_of(it) == Some(Platform::Web))
                    .collect();
                if without_waiting.is_empty() {
                    able.into_iter().take(1).collect()
                } else {
                    without_waiting
                }
            }
        }
    }

    pub fn pick(&mut self, device: &str, wanted: bool, cx: &mut Context<Self>) {
        let mut picked: Vec<String> = self.picked(cx).iter().map(|it| it.id.clone()).collect();
        picked.retain(|known| known != device);
        if wanted {
            picked.push(device.to_owned());
        }
        self.devices = Some(picked);
        cx.notify();
    }

    pub fn add_variant(&mut self, variant: Variant, cx: &mut Context<Self>) {
        if self.variants.len() < MOST_VARIANTS {
            self.variants.push(variant);
            cx.notify();
        }
    }

    pub fn change_variant(
        &mut self,
        at: usize,
        change: impl FnOnce(&mut Variant),
        cx: &mut Context<Self>,
    ) {
        if let Some(variant) = self.variants.get_mut(at) {
            change(variant);
            cx.notify();
        }
    }

    pub(super) fn drop_variant(&mut self, at: usize, cx: &mut Context<Self>) {
        if self.variants.len() > 1 && at < self.variants.len() {
            self.variants.remove(at);
            cx.notify();
        }
    }

    fn different_variants(&self) -> Vec<Variant> {
        let mut different: Vec<Variant> = Vec::new();
        for variant in &self.variants {
            if !different.contains(variant) {
                different.push(variant.clone());
            }
        }
        different
    }

    pub(super) fn count(&self, cx: &App) -> (usize, usize) {
        let variants = self.different_variants().len();
        let picked = self.picked(cx);
        let platforms: Vec<(Platform, usize)> = picked
            .iter()
            .filter_map(|device| Some((platform_of(device)?, variants)))
            .collect();
        let limit = self.desk.read(cx).limit();
        (picked.len() * variants, at_once(&platforms, limit))
    }

    pub fn lacks(&self, cx: &App) -> Option<String> {
        if self.chosen(cx).is_none() {
            return Some(say::board::choose_scenario().to_owned());
        }
        if self.picked(cx).is_empty() {
            return Some(say::board::choose_device().to_owned());
        }
        self.empty_secret(cx)
            .map(|name| say::board::fill_in(capital(name)))
    }

    pub(super) fn empty_secret(&self, cx: &App) -> Option<&String> {
        if self.chosen(cx).is_none() || self.picked(cx).is_empty() {
            return None;
        }
        let mut secrets = self.secrets.iter();
        let empty = secrets.find(|(_, input)| input.read(cx).value().is_empty());
        empty.map(|(name, _)| name)
    }

    pub fn start(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.lacks(cx).is_some() {
            return;
        }
        let Some((scenario, home)) = self
            .chosen(cx)
            .map(|(_, scenario)| scenario.clone())
            .zip(self.home(cx))
        else {
            return;
        };
        let values = self
            .secrets
            .iter()
            .map(|(name, input)| (name.clone(), input.read(cx).value().to_string()))
            .collect();
        let order = Order {
            scenario,
            owner: home.session.map(|id| id.to_string()).unwrap_or_default(),
            devices: self.picked(cx).iter().map(|it| it.id.clone()).collect(),
            variants: self.different_variants(),
            values,
        };
        for input in self.secrets.values() {
            input.update(cx, |input, cx| input.set_value("", window, cx));
        }
        self.desk.update(cx, |desk, cx| desk.start(order, cx));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_running_emulator_is_not_offered_a_second_time_as_one_that_is_off() {
        let on = Listed::ready("android:emulator-5554", "").named("Pixel 9 Pro");
        let devices = [
            on.already_on(),
            Listed::ready("android:Pixel_9_Pro", "").named("Pixel 9 Pro"),
            Listed::ready("ios:A", "").named("Pixel 9 Pro"),
        ];
        let ids: Vec<&str> = offered(&devices).iter().map(|it| it.id.as_str()).collect();
        assert_eq!(ids, ["android:emulator-5554", "ios:A"]);
    }

    #[test]
    fn a_phone_takes_its_variants_one_by_one_and_pages_run_side_by_side() {
        let roomy = Limit {
            gigabytes: 200.0,
            cores: 60.0,
        };
        let both = [(Platform::Ios, 3), (Platform::Web, 3)];
        assert_eq!(at_once(&both, roomy), 4);
        let small = Limit {
            gigabytes: 1.0,
            cores: 1.0,
        };
        assert_eq!(at_once(&both, small), 1);
    }
}
