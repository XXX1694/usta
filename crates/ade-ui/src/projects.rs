use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::sync::Arc;

use ade_core::{Project, ProjectId};
use ade_project::{Concern, Ground, ProjectError, concern};
use gpui_kit::component::WindowExt as _;
use gpui_kit::{App, AppContext as _, Entity, PathPromptOptions, Task, Window};

use crate::cockpit::Cockpit;
use crate::demo;
use crate::dialogs::{Question, Weight, ask, ask_with_another_way};
use crate::fault::{Fault, Mend, about_concern, about_place};
use crate::toasts::{self, Toast};

pub type Then = Rc<dyn Fn(ProjectId, &mut Window, &mut App)>;

const ADD: &str = "Add project";
const ADD_ANYWAY: &str = "Add it anyway";
const CHOOSE_ANOTHER: &str = "Choose another folder…";
const HERE: &str = "It is here";
const NOT_ADDED: &str = "The folder was not added";
const NOT_MOVED: &str = "The project stays as it was";
const TAKEN: &str = "That folder is already another project here.";
const REMOVE: &str = "Remove project";
const REMOVE_NOTE: &str =
    "Its sessions and their history are deleted from Usta. The files on disk stay.";

fn removal_note(running: usize) -> String {
    match running {
        0 => REMOVE_NOTE.to_owned(),
        1 => format!("One terminal is still running and will be stopped. {REMOVE_NOTE}"),
        many => format!("{many} terminals are still running and will be stopped. {REMOVE_NOTE}"),
    }
}

fn choose_a_folder(
    prompt: &'static str,
    window: &mut Window,
    cx: &mut App,
    then: impl FnOnce(PathBuf, &mut Window, &mut App) + 'static,
) {
    let chosen = cx.prompt_for_paths(PathPromptOptions {
        files: false,
        directories: true,
        multiple: false,
        prompt: Some(prompt.into()),
    });
    window
        .spawn(cx, async move |cx| {
            let Ok(Ok(Some(paths))) = chosen.await else {
                return;
            };
            let Some(root) = paths.into_iter().next() else {
                return;
            };
            cx.update(|window, cx| then(root, window, cx)).ok();
        })
        .detach();
}

pub fn pick(
    cockpit: &Entity<Cockpit>,
    window: &mut Window,
    cx: &mut App,
    then: impl Fn(ProjectId, &mut Window, &mut App) + 'static,
) {
    pick_for(cockpit, Rc::new(then), window, cx);
}

fn pick_for(cockpit: &Entity<Cockpit>, then: Then, window: &mut Window, cx: &mut App) {
    if demo::refuses(window, cx) {
        return;
    }
    let cockpit = cockpit.clone();
    choose_a_folder(ADD, window, cx, move |root, window, cx| {
        bring(&cockpit, root, then, window, cx).detach();
    });
}

fn begins(cockpit: &Entity<Cockpit>, project: ProjectId, window: &mut Window, cx: &mut App) {
    cockpit.update(cx, |cockpit, cx| {
        cockpit.choose_first_project(project, cx);
        cockpit.begin_when_ready(window, cx);
    });
}

pub fn pick_to_begin(cockpit: &Entity<Cockpit>, window: &mut Window, cx: &mut App) {
    let arriving = cockpit.read(cx).is_arriving();
    let known: Vec<ProjectId> = ids_of(cockpit, cx);
    let chooser = cockpit.clone();
    pick(cockpit, window, cx, move |project, window, cx| {
        if arriving {
            begins(&chooser, project, window, cx);
        } else if known.contains(&project) {
            chooser.update(cx, |cockpit, cx| cockpit.open_project(project, cx));
        }
    });
}

fn ids_of(cockpit: &Entity<Cockpit>, cx: &App) -> Vec<ProjectId> {
    let state = cockpit.read(cx).state();
    state.projects().iter().map(|project| project.id).collect()
}

pub fn begin(cockpit: &Entity<Cockpit>, root: PathBuf, window: &mut Window, cx: &mut App) {
    if demo::refuses(window, cx) {
        return;
    }
    let chooser = cockpit.clone();
    let then: Then = Rc::new(move |project, window, cx| begins(&chooser, project, window, cx));
    bring(cockpit, root, then, window, cx).detach();
}

struct Seen {
    project: Result<Project, ProjectError>,
    ground: Option<Ground>,
}

impl Seen {
    fn at(root: &Path) -> Self {
        Self {
            project: ade_project::profile(root),
            ground: ade_project::look(root),
        }
    }
}

pub fn add(
    cockpit: &Entity<Cockpit>,
    root: PathBuf,
    window: &mut Window,
    cx: &mut App,
) -> Task<()> {
    let detect = cx.background_spawn(async move { ade_project::profile(&root) });
    let cockpit = cockpit.clone();
    window.spawn(cx, async move |cx| {
        let detected = detect.await;
        cx.update(|window, cx| match detected {
            Ok(project) => {
                cockpit.update(cx, |cockpit, cx| cockpit.register_project(project, cx));
            }
            Err(error) => not_added(&error, window, cx),
        })
        .ok();
    })
}

pub fn bring(
    cockpit: &Entity<Cockpit>,
    root: PathBuf,
    then: Then,
    window: &mut Window,
    cx: &mut App,
) -> Task<()> {
    let folder = root.clone();
    let seen = cx.background_spawn(async move { Seen::at(&folder) });
    let cockpit = cockpit.clone();
    window.spawn(cx, async move |cx| {
        let seen = seen.await;
        cx.update(|window, cx| admit(&cockpit, &root, seen, then, window, cx))
            .ok();
    })
}

fn not_added(error: &ProjectError, window: &mut Window, cx: &mut App) {
    let toast = Toast::error(error.to_string())
        .title(NOT_ADDED)
        .key(NOT_ADDED);
    toasts::push(toast, window, cx);
}

fn admit(
    cockpit: &Entity<Cockpit>,
    root: &Path,
    seen: Seen,
    then: Then,
    window: &mut Window,
    cx: &mut App,
) {
    if let Some(ground) = seen
        .ground
        .as_ref()
        .filter(|ground| ground.is_out_of_reach())
    {
        return refuse(cockpit, about_place(ground, root), then, window, cx);
    }
    let project = match seen.project {
        Ok(project) => project,
        Err(error) => return not_added(&error, window, cx),
    };
    let state = cockpit.read(cx).state();
    let is_new = state.project_at(&project.root).is_none();
    let known: Vec<Arc<Project>> = state.projects().to_vec();
    let home = std::env::home_dir().and_then(|home| home.canonicalize().ok());
    let roots = known.iter().map(|project| project.root.as_path());
    let doubt = concern(&project.root, home.as_deref(), roots).filter(|_| is_new);
    let Some(doubt) = doubt else {
        return settle(cockpit, project, seen.ground, &then, window, cx);
    };
    let outer = known
        .iter()
        .find(|known| doubt == Concern::Inside(known.root.clone()));
    let name = outer.map_or("", |outer| outer.name.as_str());
    let fault = about_concern(&doubt, name);
    let question = Question {
        title: fault.headline().to_owned().into(),
        note: fault.advice().to_owned().into(),
        answer: if outer.is_some() { ADD } else { CHOOSE_ANOTHER },
        weight: Weight::Usual,
    };
    let (owner, ground) = (cockpit.clone(), seen.ground);
    let settled = {
        let (owner, then) = (owner.clone(), Rc::clone(&then));
        move |window: &mut Window, cx: &mut App| {
            settle(&owner, project.clone(), ground.clone(), &then, window, cx);
        }
    };
    let choose = move |window: &mut Window, cx: &mut App| {
        pick_for(&owner, Rc::clone(&then), window, cx);
    };
    match doubt {
        Concern::WholeMac => ask(question, window, cx, choose),
        Concern::Home | Concern::Shelf => {
            ask_with_another_way(question, ADD_ANYWAY, window, cx, choose, settled);
        }
        Concern::Inside(_) => ask(question, window, cx, settled),
    }
}

fn settle(
    cockpit: &Entity<Cockpit>,
    project: Project,
    ground: Option<Ground>,
    then: &Then,
    window: &mut Window,
    cx: &mut App,
) {
    let is_deaf = ground.as_ref().is_some_and(Ground::keeps_usta_deaf);
    let id = cockpit.update(cx, |cockpit, cx| {
        let id = cockpit.register_project(project, cx);
        cockpit.learn_ground(id, ground, cx);
        id
    });
    if is_deaf {
        window.close_all_dialogs(cx);
        cockpit.update(cx, |cockpit, cx| cockpit.open_project(id, cx));
    } else {
        then(id, window, cx);
    }
}

fn refuse(cockpit: &Entity<Cockpit>, fault: Fault, then: Then, window: &mut Window, cx: &mut App) {
    let mend = fault.main.clone();
    let question = Question {
        title: fault.headline().to_owned().into(),
        note: fault.advice().to_owned().into(),
        answer: mend.as_ref().map_or(CHOOSE_ANOTHER, Mend::label),
        weight: Weight::Usual,
    };
    let (owner, chooser) = (cockpit.clone(), cockpit.clone());
    let choose = move |window: &mut Window, cx: &mut App| {
        pick_for(&chooser, Rc::clone(&then), window, cx);
    };
    match mend {
        Some(mend) => ask_with_another_way(
            question,
            CHOOSE_ANOTHER,
            window,
            cx,
            move |window, cx| mend.run(&owner, window, cx),
            choose,
        ),
        None => ask(question, window, cx, choose),
    }
}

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
    let seen = cx.background_spawn(async move { Seen::at(&folder) });
    let cockpit = cockpit.clone();
    window.spawn(cx, async move |cx| {
        let seen = seen.await;
        cx.update(|window, cx| {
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
            if !cockpit.update(cx, |cockpit, cx| cockpit.rehouse(project, found, cx)) {
                toasts::push(
                    Toast::error(TAKEN).title(NOT_MOVED).key(NOT_ADDED),
                    window,
                    cx,
                );
            }
        })
        .ok();
    })
}

pub fn confirm_removal(
    cockpit: &Entity<Cockpit>,
    project: ProjectId,
    window: &mut Window,
    cx: &mut App,
) {
    let view = cockpit.read(cx);
    let Some(name) = view
        .state()
        .project(project)
        .map(|project| project.name.clone())
    else {
        return;
    };
    let terminals = view.terminals().read(cx);
    let running = view
        .state()
        .sessions()
        .iter()
        .filter(|session| session.project_id == Some(project))
        .map(|session| terminals.running_in(session.id, cx))
        .sum::<usize>();
    let question = Question {
        title: format!("Remove {name} from Usta?").into(),
        note: removal_note(running).into(),
        answer: REMOVE,
        weight: Weight::Destructive,
    };
    let cockpit = cockpit.clone();
    ask(question, window, cx, move |_, cx| {
        cockpit.update(cx, |cockpit, cx| cockpit.remove_project(project, cx));
    });
}
