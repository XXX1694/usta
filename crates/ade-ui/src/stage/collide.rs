use std::path::PathBuf;

use ade_core::TaskSession;
use ade_git::Met;
use gpui_kit::Context;

use crate::cockpit::{Between, Cockpit};

const FILES: [(&str, u32); 2] = [
    ("lib/expenses/expense_form.dart", 2),
    ("lib/split/split.dart", 0),
];

pub(super) fn set(cockpit: &mut Cockpit, cx: &mut Context<Cockpit>) {
    let is_a_copy = |session: &&TaskSession| session.slot.is_some() && session.is_active();
    let sessions = cockpit.state().sessions().iter();
    let copies: Vec<&TaskSession> = sessions.map(|it| &**it).filter(is_a_copy).collect();
    let pair = copies.iter().enumerate().find_map(|(at, one)| {
        let mut others = copies[at + 1..].iter();
        let other = others.find(|other| other.project_id == one.project_id)?;
        Some([one, other].map(|session| session.project_root.clone()))
    });
    let Some(roots): Option<[PathBuf; 2]> = pair else {
        return;
    };
    let files = FILES.map(|(path, places)| Met {
        path: path.to_owned(),
        places,
    });
    let found = Between {
        roots,
        files: files.to_vec(),
    };
    cockpit.show_collisions(vec![found], cx);
}
