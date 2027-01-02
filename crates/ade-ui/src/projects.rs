mod adding;
mod moving;

use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::sync::Arc;

use ade_core::{Project, ProjectId};
use ade_git::FolderCommand;
use ade_project::{Concern, Ground, ProjectError, concern};
use ade_words as say;
use gpui_kit::component::WindowExt as _;
use gpui_kit::{App, AppContext as _, Entity, PathPromptOptions, Task, Window};

use crate::cockpit::{Cockpit, Farewell};
use crate::demo;
use crate::dialogs::{Question, Weight, ask, ask_with_another_way};
use crate::fault::{Fault, Goes, Mend, Stranger, about_concern, about_place, ask_to_trust};
use crate::toasts::{self, Toast};

pub(crate) use adding::adds;
pub(crate) use moving::find_again;
pub use moving::move_to;

pub type Then = Rc<dyn Fn(ProjectId, &mut Window, &mut App)>;

fn removal_note(running: usize) -> String {
    let note = say::projects::its_sessions_and_their();
    match running {
        0 => note.to_owned(),
        running => format!("{} {note}", say::quit::terminals_still_run(running)),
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
    choose_a_folder(
        say::projects::add_project(),
        window,
        cx,
        move |root, window, cx| {
            bring(&cockpit, root, then, window, cx).detach();
        },
    );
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
    brings: Vec<FolderCommand>,
}

#[derive(Clone)]
struct Comes {
    project: Project,
    ground: Option<Ground>,
    brings: Vec<FolderCommand>,
}

impl Seen {
    fn at(root: &Path) -> Self {
        let ground = ade_project::look(root);
        let is_there = !ground.as_ref().is_some_and(Ground::is_out_of_reach);
        Self {
            project: ade_project::profile(root),
            brings: match is_there {
                true => ade_git::untrusted_commands(root),
                false => Vec::new(),
            },
            ground,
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

fn why_not_added(error: &ProjectError) -> String {
    let ProjectError::NotAFolder(path) = error else {
        return say::fault::usta_cannot_read_the_folder().to_owned();
    };
    let name = path.file_name().unwrap_or(path.as_os_str());
    say::fault::is_not_a_folder(name.to_string_lossy())
}

fn not_added(error: &ProjectError, window: &mut Window, cx: &mut App) {
    tracing::warn!(%error, "a folder was not added");
    let toast = Toast::error(why_not_added(error))
        .title(say::projects::folder_was_not_added())
        .key(say::projects::folder_was_not_added());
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
    let comes = Comes {
        project,
        ground: seen.ground,
        brings: seen.brings,
    };
    let Some(doubt) = doubt else {
        return settle(cockpit, comes, then, window, cx);
    };
    let outer = known
        .iter()
        .find(|known| doubt == Concern::Inside(known.root.clone()));
    let name = outer.map_or("", |outer| outer.name.as_str());
    let fault = about_concern(&doubt, name);
    let question = Question {
        title: fault.headline().to_owned().into(),
        note: fault.advice().to_owned().into(),
        answer: if outer.is_some() {
            say::projects::add_project()
        } else {
            say::projects::choose_another_folder_dots()
        },
        weight: Weight::Usual,
    };
    let owner = cockpit.clone();
    let settled = {
        let (owner, then) = (owner.clone(), Rc::clone(&then));
        move |window: &mut Window, cx: &mut App| {
            settle(&owner, comes.clone(), Rc::clone(&then), window, cx);
        }
    };
    let choose = move |window: &mut Window, cx: &mut App| {
        pick_for(&owner, Rc::clone(&then), window, cx);
    };
    match doubt {
        Concern::WholeMac => ask(question, window, cx, choose),
        Concern::Home | Concern::Shelf => {
            ask_with_another_way(
                question,
                say::projects::add_it_anyway(),
                window,
                cx,
                choose,
                settled,
            );
        }
        Concern::Inside(_) => ask(question, window, cx, settled),
    }
}

fn settle(cockpit: &Entity<Cockpit>, comes: Comes, then: Then, window: &mut Window, cx: &mut App) {
    let (root, brings) = (comes.project.root.clone(), comes.brings.clone());
    let owner = cockpit.clone();
    let enters: Goes = Rc::new(move |window, cx| {
        enter(&owner, comes.clone(), &then, window, cx);
    });
    if brings.is_empty() {
        return enters(window, cx);
    }
    let stranger = Stranger {
        root,
        brings,
        without_git: Some(Rc::clone(&enters)),
    };
    ask_to_trust(cockpit, stranger, window, cx, enters);
}

fn enter(cockpit: &Entity<Cockpit>, comes: Comes, then: &Then, window: &mut Window, cx: &mut App) {
    let Comes {
        project, ground, ..
    } = comes;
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
        answer: mend
            .as_ref()
            .map_or(say::projects::choose_another_folder_dots(), Mend::label),
        weight: Weight::Usual,
    };
    let (owner, chooser) = (cockpit.clone(), cockpit.clone());
    let choose = move |window: &mut Window, cx: &mut App| {
        pick_for(&chooser, Rc::clone(&then), window, cx);
    };
    match mend {
        Some(mend) => ask_with_another_way(
            question,
            say::projects::choose_another_folder_dots(),
            window,
            cx,
            move |window, cx| mend.run(&owner, window, cx),
            choose,
        ),
        None => ask(question, window, cx, choose),
    }
}

pub fn told_before_removal(
    cockpit: &Entity<Cockpit>,
    project: ProjectId,
    farewell: Farewell,
    cx: &App,
) -> String {
    let view = cockpit.read(cx);
    let terminals = view.terminals().read(cx);
    let running = view
        .state()
        .sessions()
        .iter()
        .filter(|session| session.project_id == Some(project))
        .map(|session| terminals.running_in(session.id, cx))
        .sum::<usize>();
    format!("{} {}", removal_note(running), farewell.told_of_one())
}

pub fn confirm_removal(
    cockpit: &Entity<Cockpit>,
    project: ProjectId,
    window: &mut Window,
    cx: &mut App,
) {
    let looked = cockpit.read(cx).what_removing_does(project, cx);
    let cockpit = cockpit.clone();
    let asks = window.spawn(cx, async move |cx| {
        let farewell = looked.await;
        cx.update(|window, cx| {
            let known = cockpit.read(cx).state().project(project);
            let Some(name) = known.map(|project| project.name.clone()) else {
                return;
            };
            let asks_about_a_line = farewell.asks_about_a_line();
            let question = Question {
                title: say::projects::remove_from_usta(name).into(),
                note: told_before_removal(&cockpit, project, farewell, cx).into(),
                answer: say::projects::remove_project(),
                weight: Weight::Destructive,
            };
            let other = cockpit.clone();
            let removes = move |_: &mut Window, cx: &mut App| {
                cockpit.update(cx, |cockpit, cx| cockpit.remove_project(project, cx));
            };
            if !asks_about_a_line {
                return ask(question, window, cx, removes);
            }
            let with_the_line = say::settings::with_the_line();
            ask_with_another_way(
                question,
                with_the_line,
                window,
                cx,
                removes,
                move |_, cx| {
                    other.update(cx, |cockpit, cx| {
                        cockpit.remove_project_and_its_unmarked_line(project, cx);
                    });
                },
            );
        })
        .ok();
    });
    asks.detach();
}
