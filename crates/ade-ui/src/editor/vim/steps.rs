use std::mem;
use std::path::Path;

use gpui_kit::component::input::{EditorState, Redo, Rope, Undo};
use gpui_kit::{Context, Entity, Window};

use super::stands;
use crate::editor::page::CodePage;

const MOST_STOPS: usize = 200;
const MOST_STEPS: usize = 500;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Way {
    Back,
    Again,
}

#[derive(Debug, Default)]
pub(super) struct Stops {
    before: Vec<Rope>,
    after: Vec<Rope>,
}

struct Walk {
    way: Way,
    goal: Option<Rope>,
    stood: Rope,
    steps: usize,
}

impl Way {
    fn opposite(self) -> Self {
        match self {
            Way::Back => Way::Again,
            Way::Again => Way::Back,
        }
    }

    fn goes(self, window: &mut Window, cx: &mut Context<CodePage>) {
        match self {
            Way::Back => window.dispatch_action(Box::new(Undo), cx),
            Way::Again => window.dispatch_action(Box::new(Redo), cx),
        }
    }
}

impl Stops {
    pub(super) fn begins(&mut self, text: Rope) {
        if let Some(at) = self.before.iter().position(|known| *known == text) {
            self.before.truncate(at);
        }
        self.before.push(text);
        if self.before.len() > MOST_STOPS {
            self.before.remove(0);
        }
        self.after.clear();
    }

    fn goal(&mut self, way: Way, times: usize, now: &Rope) -> Option<Rope> {
        let (from, to) = match way {
            Way::Back => (&mut self.before, &mut self.after),
            Way::Again => (&mut self.after, &mut self.before),
        };
        let (mut goal, mut stands) = (None, now.clone());
        for _ in 0..times {
            while from.pop_if(|known| *known == stands).is_some() {}
            let Some(next) = from.pop() else {
                break;
            };
            to.push(mem::replace(&mut stands, next.clone()));
            goal = Some(next);
        }
        goal
    }
}

impl CodePage {
    pub(super) fn walks_the_steps(
        &mut self,
        (way, times): (Way, usize),
        field: &Entity<EditorState>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let stood = field.read(cx).text().clone();
        let path = self.path_in_front().map(Path::to_owned);
        let (Some(pilot), Some(path)) = (&mut self.pilot, path) else {
            return;
        };
        let goal = pilot.stops_in(&path).goal(way, times, &stood);
        if goal.is_none() {
            for _ in 1..times {
                way.goes(window, cx);
            }
        }
        let walk = Walk {
            way,
            goal,
            stood,
            steps: 0,
        };
        self.takes_a_step(walk, field.clone(), window, cx);
    }

    fn takes_a_step(
        &self,
        walk: Walk,
        field: Entity<EditorState>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        walk.way.goes(window, cx);
        let page = cx.weak_entity();
        window.defer(cx, move |window, cx| {
            page.update(cx, |page, cx| page.has_stepped(walk, field, window, cx))
                .ok();
        });
    }

    fn has_stepped(
        &mut self,
        mut walk: Walk,
        field: Entity<EditorState>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let now = field.read(cx).text().clone();
        let is_there = walk.goal.as_ref().is_none_or(|goal| *goal == now);
        if is_there {
            return self.stands_after_a_walk(&field, cx);
        }
        let has_moved = now != walk.stood;
        walk.steps += usize::from(has_moved);
        if has_moved && walk.steps < MOST_STEPS {
            walk.stood = now;
            return self.takes_a_step(walk, field, window, cx);
        }
        for _ in 1..walk.steps {
            walk.way.opposite().goes(window, cx);
        }
        let page = cx.weak_entity();
        window.defer(cx, move |_, cx| {
            page.update(cx, |page, cx| page.stands_after_a_walk(&field, cx))
                .ok();
        });
    }

    fn stands_after_a_walk(&mut self, field: &Entity<EditorState>, cx: &mut Context<Self>) {
        let start = field.update(cx, |field, cx| {
            let start = field.selected_range().start;
            field.set_selected_range(start..start, cx);
            start
        });
        let path = self.path_in_front().map(Path::to_owned);
        if let (Some(pilot), Some(path)) = (&mut self.pilot, path) {
            pilot.vim.is_moved(start..start, start);
            pilot.left = Some(stands(field.read(cx), &path));
        }
        self.lights_what_vim_found(field, cx);
        cx.notify();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn goes(stops: &mut Stops, way: Way, times: usize, now: &str) -> Option<String> {
        let goal = stops.goal(way, times, &Rope::from(now));
        goal.map(|goal| goal.to_string())
    }

    #[test]
    fn a_command_and_what_was_typed_after_it_are_one_step() {
        let mut stops = Stops::default();
        for text in ["one", "two", "three"] {
            stops.begins(Rope::from(text));
        }
        let told = |text: &str| Some(text.to_owned());
        assert_eq!(goes(&mut stops, Way::Back, 1, "four"), told("three"));
        assert_eq!(goes(&mut stops, Way::Back, 2, "three"), told("one"));
        assert_eq!(goes(&mut stops, Way::Back, 1, "one"), None);
        assert_eq!(goes(&mut stops, Way::Again, 1, "one"), told("two"));
        assert_eq!(goes(&mut stops, Way::Again, 9, "two"), told("four"));
        assert_eq!(goes(&mut stops, Way::Again, 1, "four"), None);
    }

    #[test]
    fn a_new_command_forgets_what_was_undone() {
        let mut stops = Stops::default();
        for text in ["one", "two", "one", "one"] {
            stops.begins(Rope::from(text));
        }
        assert_eq!(goes(&mut stops, Way::Back, 5, "three"), Some("one".into()));
        assert_eq!(goes(&mut stops, Way::Back, 1, "one"), None);
        stops.begins(Rope::from("one"));
        assert_eq!(goes(&mut stops, Way::Again, 1, "one"), None);
    }
}
