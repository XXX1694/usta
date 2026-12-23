use std::path::PathBuf;
use std::time::Duration;

use ade_core::{Project, ProjectId};
use ade_project::{Concern, concern};
use gpui_kit::{App, AppContext as _, Entity, Task, Window};

use super::{CHOOSE_ANOTHER, NOT_ADDED, Seen, choose_a_folder, not_added};
use crate::cockpit::Cockpit;
use crate::dialogs::{Question, Weight, ask, ask_with_another_way};
use crate::fault::{about_concern, about_place};
use crate::toasts::{self, Toast};

const PATIENCE: Duration = Duration::from_secs(2);
const HERE: &str = "It is here";
const SAME: &str = "It is the same";
const UNPROVEN: &str =
    "Nothing in this folder tells Usta so. The sessions of the project go along with it.";
const NOT_MOVED: &str = "The project stays as it was";
const TAKEN: &str = "That folder is already another project here.";

pub(crate) fn find_again(
    cockpit: &Entity<Cockpit>,
    project: ProjectId,
    window: &mut Window,
    cx: &mut App,
) {
    let cockpit = cockpit.clone();
    choose_a_folder(HERE, window, cx, move |root, window, cx| {
        move_to(&cockpit, project, root, window, cx).detach();
    });
}

pub fn move_to(
    cockpit: &Entity<Cockpit>,
    project: ProjectId,
    root: PathBuf,
    window: &mut Window,
    cx: &mut App,
) -> Task<()> {
    let folder = root.clone();
    let seen = cx.background_spawn(async move {
        let seen = Seen::at(&folder);
        (seen, ade_project::identity(&folder))
    });
    let old = cockpit.read(cx).root_in_reach(project);
    let mut left = cx.background_spawn(async move { ade_project::identity(&old?) });
    let cockpit = cockpit.clone();
    window.spawn(cx, async move |cx| {
        let (seen, identity) = seen.await;
        let limit = cx.background_executor().timer(PATIENCE);
        let left = tokio::select! {
            left = &mut left => left,
            () = limit => None,
        };
        let old_stands = left.is_some() && left != identity;
        cx.update(|window, cx| {
            let is_known = cockpit.read(cx).was_seen_as(project, identity);
            let found = match (seen.ground, seen.project) {
                (Some(ground), _) if ground.is_out_of_reach() => {
                    let fault = about_place(&ground, &root);
                    let toast = Toast::error(fault.advice().to_owned())
                        .title(fault.headline().to_owned())
                        .key(NOT_ADDED);
                    return toasts::push(toast, window, cx);
                }
                (_, Err(error)) => return not_added(&error, window, cx),
                (_, Ok(found)) => found,
            };
            let doubt = doubt_about(&cockpit, project, &found, is_known, cx);
            let step = Step {
                project,
                found,
                old_stands,
            };
            match doubt {
                Some(doubt) => ask_before_moving(&cockpit, step, doubt, window, cx),
                None => move_there(&cockpit, step, window, cx),
            }
        })
        .ok();
    })
}

#[derive(Clone)]
struct Step {
    project: ProjectId,
    found: Project,
    old_stands: bool,
}

struct Doubt {
    title: String,
    note: String,
    may_be_meant: bool,
}

fn doubt_about(
    cockpit: &Entity<Cockpit>,
    project: ProjectId,
    found: &Project,
    is_known: bool,
    cx: &App,
) -> Option<Doubt> {
    let state = cockpit.read(cx).state();
    let known = state.project(project)?;
    if state.project_at(&found.root).is_some() {
        return None;
    }
    let others = || state.projects().iter().filter(|other| other.id != project);
    let home = std::env::home_dir().and_then(|home| home.canonicalize().ok());
    let roots = others().map(|other| other.root.as_path());
    if let Some(concern) = concern(&found.root, home.as_deref(), roots) {
        let outer = others().find(|other| concern == Concern::Inside(other.root.clone()));
        let fault = about_concern(&concern, outer.map_or("", |outer| outer.name.as_str()));
        return Some(Doubt {
            title: fault.headline().to_owned(),
            note: fault.advice().to_owned(),
            may_be_meant: outer.is_some(),
        });
    }
    (!is_known).then(|| Doubt {
        title: format!("Is “{}” the same project as {}?", found.name, known.name),
        note: UNPROVEN.to_owned(),
        may_be_meant: true,
    })
}

fn ask_before_moving(
    cockpit: &Entity<Cockpit>,
    step: Step,
    doubt: Doubt,
    window: &mut Window,
    cx: &mut App,
) {
    let question = Question {
        title: doubt.title.into(),
        note: doubt.note.into(),
        answer: if doubt.may_be_meant {
            SAME
        } else {
            CHOOSE_ANOTHER
        },
        weight: Weight::Usual,
    };
    let (owner, chooser, project) = (cockpit.clone(), cockpit.clone(), step.project);
    let choose = move |window: &mut Window, cx: &mut App| {
        find_again(&chooser, project, window, cx);
    };
    if !doubt.may_be_meant {
        return ask(question, window, cx, choose);
    }
    let settled = move |window: &mut Window, cx: &mut App| {
        move_there(&owner, step.clone(), window, cx);
    };
    ask_with_another_way(question, CHOOSE_ANOTHER, window, cx, settled, choose);
}

fn move_there(cockpit: &Entity<Cockpit>, step: Step, window: &mut Window, cx: &mut App) {
    if !cockpit.update(cx, |cockpit, cx| {
        cockpit.rehouse(step.project, step.found, step.old_stands, cx)
    }) {
        toasts::push(
            Toast::error(TAKEN).title(NOT_MOVED).key(NOT_ADDED),
            window,
            cx,
        );
    }
}
