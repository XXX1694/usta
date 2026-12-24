use std::time::Instant;

use gpui_kit::Global;

use super::Toast;
use crate::motion::turned_at;
use crate::tokens::motion::LEAVES;

pub(super) const SHOWN: usize = 3;
const KEPT: usize = 12;

#[derive(Clone)]
pub(super) struct Item {
    pub(super) id: u64,
    pub(super) place: u64,
    pub(super) toast: Toast,
    came: Option<Instant>,
    left: Option<Instant>,
}

#[derive(Default)]
pub(super) struct Stack {
    items: Vec<Item>,
    next: u64,
}

impl Global for Stack {}

impl Item {
    pub(super) fn stays(&self) -> bool {
        self.left.is_none()
    }

    pub(super) fn since(&self) -> Option<Instant> {
        self.left.or(self.came)
    }
}

impl Stack {
    pub(super) fn push(&mut self, toast: Toast, now: Instant) -> u64 {
        self.next += 1;
        let id = self.next;
        let same =
            |item: &&mut Item| item.stays() && toast.key.is_some() && item.toast.key == toast.key;
        if let Some(known) = self.items.iter_mut().find(same) {
            (known.id, known.toast) = (id, toast);
            return id;
        }
        self.items.insert(
            0,
            Item {
                id,
                place: id,
                toast,
                came: None,
                left: None,
            },
        );
        self.items.truncate(KEPT);
        self.let_them_in(now);
        id
    }

    pub(super) fn dismiss(&mut self, gone: impl Fn(u64, &Toast) -> bool, now: Instant) -> bool {
        let mut found = false;
        for item in &mut self.items {
            if item.stays() && gone(item.id, &item.toast) {
                item.left = Some(turned_at(false, item.came, now));
                found = true;
            }
        }
        self.items
            .retain(|item| item.stays() || item.came.is_some());
        self.let_them_in(now);
        found
    }

    pub(super) fn sweep(&mut self, now: Instant) {
        self.items
            .retain(|item| item.left.is_none_or(|left| now < left + LEAVES));
    }

    fn let_them_in(&mut self, now: Instant) {
        let staying = self.items.iter_mut().filter(|item| item.stays());
        for (place, item) in staying.enumerate() {
            match place < SHOWN {
                true => _ = item.came.get_or_insert(now),
                false => item.came = None,
            }
        }
    }

    pub(super) fn shown(&self) -> impl Iterator<Item = &Item> {
        self.items.iter().filter(|item| item.stays()).take(SHOWN)
    }

    pub(super) fn drawn(&self) -> Vec<Item> {
        let staying = self.shown().map(|item| item.place).collect::<Vec<_>>();
        let is_drawn = |item: &&Item| !item.stays() || staying.contains(&item.place);
        self.items.iter().filter(is_drawn).cloned().collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn messages(items: &[Item]) -> Vec<(&str, bool)> {
        let items = items.iter();
        items
            .map(|item| (item.toast.message.as_ref(), item.stays()))
            .collect()
    }

    #[test]
    fn one_that_leaves_keeps_its_place_until_it_is_gone() {
        let start = Instant::now();
        let mut stack = Stack::default();
        for text in ["one", "two", "three", "four"] {
            stack.push(Toast::error(text), start);
        }
        assert!(stack.dismiss(|id, _| id == 3, start));
        let drawn = stack.drawn();
        let expected = [
            ("four", true),
            ("three", false),
            ("two", true),
            ("one", true),
        ];
        assert_eq!(messages(&drawn), expected);
        assert!(!stack.dismiss(|id, _| id == 3, start), "it leaves once");
        stack.sweep(start + LEAVES);
        assert_eq!(stack.drawn().len(), 3);
    }

    #[test]
    fn news_of_the_same_thing_take_the_same_place() {
        let start = Instant::now();
        let mut stack = Stack::default();
        stack.push(Toast::info("saving").key("save"), start);
        stack.push(Toast::error("other"), start);
        let place = stack.drawn()[1].place;
        let id = stack.push(Toast::info("saved").key("save"), start);
        let drawn = stack.drawn();
        assert_eq!(messages(&drawn), [("other", true), ("saved", true)]);
        assert_eq!((drawn[1].place, drawn[1].id), (place, id));
    }

    #[test]
    fn who_waited_below_comes_when_there_is_room() {
        let start = Instant::now();
        let later = start + LEAVES;
        let mut stack = Stack::default();
        for text in ["one", "two", "three", "four"] {
            stack.push(Toast::error(text), start);
        }
        assert_eq!(stack.shown().count(), SHOWN);
        stack.dismiss(|_, toast| toast.message.as_ref() == "four", later);
        let last = stack.shown().last();
        assert_eq!(last.and_then(Item::since), Some(later), "it comes only now");
    }
}
