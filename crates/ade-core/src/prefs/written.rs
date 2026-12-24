use serde_json::{Map, Value};

use super::Prefs;

type Written = Map<String, Value>;

#[derive(Clone, Debug, Default)]
pub struct NotUnderstood(Written);

impl PartialEq for NotUnderstood {
    fn eq(&self, _: &Self) -> bool {
        true
    }
}

impl NotUnderstood {
    pub fn names(&self) -> impl Iterator<Item = &str> {
        self.0.keys().map(String::as_str)
    }
}

fn told(prefs: &Prefs) -> Written {
    match serde_json::to_value(prefs) {
        Ok(Value::Object(told)) => told,
        _ => Written::new(),
    }
}

pub(super) fn left_out(file: Written) -> NotUnderstood {
    let usual = told(&Prefs::default());
    let strange = file.into_iter().filter(|(name, value)| {
        let Some(usual) = usual.get(name) else {
            return true;
        };
        let alone = Value::Object(Written::from_iter([(name.clone(), value.clone())]));
        let read = serde_json::from_value::<Prefs>(alone).map(|prefs| told(&prefs));
        let is_dropped = read.is_ok_and(|read| read.get(name) == Some(usual));
        is_dropped && !value.is_null() && value != usual
    });
    NotUnderstood(strange.collect())
}

pub(super) fn whole(prefs: &Prefs) -> Written {
    let mut told = told(prefs);
    for (name, value) in &prefs.not_understood.0 {
        told.insert(name.clone(), value.clone());
    }
    told
}

impl Prefs {
    pub fn forget_what_was_chosen_since(&mut self, before: &Prefs) {
        let (was, is) = (told(before), told(self));
        self.not_understood
            .0
            .retain(|name, _| was.get(name) == is.get(name));
    }
}
