use ade_core::OwnKeys;
use gpui_kit::{Action, App, KeyBinding, Keystroke, OperatingSystem};

use super::refused::{Refusal, has, is_a_key, keys_of_fields, only_key, refusal, same, typed};
use super::{Quit, commands, every_command, the_palette, usual_bindings};
use crate::prefs;

const OURS: &str = "usta::";

pub(super) fn name_of(action: &dyn Action) -> &'static str {
    let name = action.name();
    name.strip_prefix(OURS).unwrap_or(name)
}

struct Place {
    name: &'static str,
    action: fn() -> Box<dyn Action>,
    usual: Vec<Keystroke>,
    keys: Vec<Keystroke>,
}

pub struct Layout {
    places: Vec<Place>,
    kept: Vec<Keystroke>,
    of_fields: Vec<Keystroke>,
    others: Vec<KeyBinding>,
    os: OperatingSystem,
    unread: usize,
}

fn alike(some: &[Keystroke], others: &[Keystroke]) -> bool {
    some.len() == others.len() && some.iter().zip(others).all(|(one, other)| same(one, other))
}

fn is_behind_a_door(name: &str) -> bool {
    let mut all = every_command().into_iter();
    all.any(|command| command.name() == name) && !commands().iter().any(|it| it.name() == name)
}

fn places(usual: &[KeyBinding]) -> Vec<Place> {
    let everywhere = |name: &str| -> Vec<Keystroke> {
        let bindings = usual.iter().filter(|binding| binding.predicate().is_none());
        bindings
            .filter(|binding| name_of(binding.action()) == name)
            .filter_map(only_key)
            .collect()
    };
    let commands = [the_palette()].into_iter().chain(commands());
    commands
        .map(|command| {
            let usual = everywhere(command.name());
            Place {
                name: command.name(),
                action: command.action,
                keys: usual.clone(),
                usual,
            }
        })
        .filter(|place| place.name != name_of(&Quit))
        .collect()
}

impl Layout {
    pub fn in_force(cx: &App) -> Self {
        Self::of(&prefs::read(cx).keys, cx)
    }

    pub fn of(own: &OwnKeys, cx: &App) -> Self {
        let usual = usual_bindings();
        let places = places(&usual);
        let is_a_place = |binding: &KeyBinding| {
            let name = name_of(binding.action());
            binding.predicate().is_none() && places.iter().any(|place| place.name == name)
        };
        let others: Vec<KeyBinding> = usual
            .into_iter()
            .filter(|binding| !is_a_place(binding))
            .collect();
        let everywhere = others.iter().filter(|other| other.predicate().is_none());
        let mut layout = Self {
            kept: everywhere.filter_map(only_key).collect(),
            places,
            of_fields: keys_of_fields(cx),
            others,
            os: cx.platform_info().os,
            unread: 0,
        };
        layout.take(own);
        layout
    }

    fn take(&mut self, own: &OwnKeys) {
        let mut taken: Vec<Keystroke> = Vec::new();
        let mut chosen: Vec<(&str, Vec<Keystroke>)> = Vec::new();
        for (name, written) in own.written() {
            if is_behind_a_door(name) {
                continue;
            }
            let is_known = self.places.iter().any(|place| place.name == name);
            let keys = written.filter(|_| is_known).and_then(|it| self.read(&it));
            match keys.filter(|keys| !keys.iter().any(|key| has(&taken, key))) {
                Some(keys) => {
                    taken.extend(keys.iter().cloned());
                    chosen.push((name, keys));
                }
                None => self.unread += 1,
            }
        }
        for place in &mut self.places {
            let own = chosen.iter().find(|(name, _)| *name == place.name);
            match own {
                Some((_, keys)) => place.keys.clone_from(keys),
                None => place.keys.retain(|key| !has(&taken, key)),
            }
        }
    }

    fn read(&self, written: &[&str]) -> Option<Vec<Keystroke>> {
        let keys = written.iter().map(|key| {
            let key = Keystroke::parse_with_os(key, self.os).ok()?;
            (is_a_key(&key) && self.refusal(&key).is_none()).then_some(key)
        });
        keys.collect()
    }

    fn place(&self, name: &str) -> Option<&Place> {
        self.places.iter().find(|place| place.name == name)
    }

    pub fn unread(&self) -> usize {
        self.unread
    }

    pub fn is_movable(&self, name: &str) -> bool {
        self.place(name).is_some()
    }

    pub fn first_key(&self, name: &str) -> Option<&Keystroke> {
        self.place(name)?.keys.first()
    }

    pub fn kept_key(&self, name: &str) -> Option<Keystroke> {
        let mut others = self.others.iter();
        only_key(others.find(|other| name_of(other.action()) == name)?)
    }

    pub fn spelled(&self, key: &Keystroke) -> String {
        key.unparse(self.os)
    }

    pub fn is_changed(&self, name: &str) -> bool {
        let place = self.place(name);
        place.is_some_and(|place| !alike(&place.keys, &place.usual))
    }

    pub fn changed(&self) -> usize {
        let changed = self.places.iter();
        changed.filter(|it| !alike(&it.keys, &it.usual)).count()
    }

    pub fn refusal(&self, key: &Keystroke) -> Option<Refusal> {
        refusal(key, &self.of_fields).or_else(|| has(&self.kept, key).then_some(Refusal::OfUsta))
    }

    pub fn owner(&self, key: &Keystroke, besides: &str) -> Option<&'static str> {
        let mut others = self.places.iter().filter(|place| place.name != besides);
        others
            .find(|place| has(&place.keys, key))
            .map(|place| place.name)
    }

    fn write(&self, own: &mut OwnKeys, place: &Place, keys: &[Keystroke]) {
        if alike(keys, &place.usual) {
            return own.forget(place.name);
        }
        let keys = keys.iter().map(|key| key.unparse(self.os));
        own.choose(place.name, keys.collect());
    }

    pub fn given(&self, own: &OwnKeys, name: &str, key: &Keystroke) -> OwnKeys {
        let mut own = own.clone();
        let Some(place) = self.place(name) else {
            return own;
        };
        let beside = place.keys.iter().skip(1).filter(|held| !same(held, key));
        let keys: Vec<Keystroke> = [key].into_iter().chain(beside).cloned().collect();
        self.write(&mut own, place, &keys);
        let was = self.owner(key, name).and_then(|owner| self.place(owner));
        if let Some(was) = was.filter(|was| own.holds(was.name)) {
            let left: Vec<Keystroke> = was
                .keys
                .iter()
                .filter(|it| !same(it, key))
                .cloned()
                .collect();
            self.write(&mut own, was, &left);
        }
        own
    }

    pub fn emptied(&self, own: &OwnKeys, name: &str) -> OwnKeys {
        let mut own = own.clone();
        if let Some(place) = self.place(name) {
            self.write(&mut own, place, &[]);
        }
        own
    }

    pub fn restored(&self, own: &OwnKeys, name: &str) -> OwnKeys {
        let mut own = own.clone();
        let Some(back) = self.place(name) else {
            return own;
        };
        own.forget(name);
        for place in self.places.iter().filter(|it| it.name != name) {
            let left = place.keys.iter().filter(|key| !has(&back.usual, key));
            let left: Vec<Keystroke> = left.cloned().collect();
            if !own.holds(place.name) || left.len() == place.keys.len() {
                continue;
            }
            match left.is_empty() {
                true => own.forget(place.name),
                false => self.write(&mut own, place, &left),
            }
        }
        own
    }

    pub(super) fn bindings(&self, cx: &App) -> Vec<KeyBinding> {
        let bound = |key: &Keystroke, action: Box<dyn Action>| {
            KeyBinding::load(&key.unparse(self.os), action, None, false, None, cx).ok()
        };
        let twin_of = |other: &KeyBinding| {
            let key = only_key(other)?;
            let twin = Some(typed(&key)).filter(|twin| *twin != key)?;
            let (action, place) = (other.action().boxed_clone(), other.predicate());
            KeyBinding::load(&twin.unparse(self.os), action, place, false, None, cx).ok()
        };
        let mut all: Vec<KeyBinding> = Vec::new();
        for place in &self.places {
            let twins = place.keys.iter().map(typed);
            let twins = twins.filter(|twin| !place.keys.contains(twin));
            let keys = place.keys.iter().cloned().chain(twins);
            let keys = keys.chain(place.keys.first().cloned());
            all.extend(keys.filter_map(|key| bound(&key, (place.action)())));
        }
        for other in &self.others {
            all.extend(twin_of(other));
            all.push(other.clone());
        }
        all
    }
}

fn is_the_same(one: &KeyBinding, other: &KeyBinding) -> bool {
    one.action().name() == other.action().name()
        && one.keystrokes() == other.keystrokes()
        && one.predicate() == other.predicate()
}

pub(super) fn of_others(ours: &[KeyBinding], cx: &App) -> Vec<KeyBinding> {
    let keymap = cx.key_bindings();
    let keymap = keymap.borrow();
    let is_ours = |binding: &KeyBinding| {
        binding.action().name().starts_with(OURS)
            || ours.iter().any(|own| is_the_same(own, binding))
    };
    let others = keymap.bindings().filter(|binding| !is_ours(binding));
    others.cloned().collect()
}
