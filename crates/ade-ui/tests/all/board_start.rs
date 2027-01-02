use std::fs;
use std::path::Path;
use std::sync::Arc;
use std::time::{Duration, Instant};

use crate::support::agent::written;
use crate::support::board::{click, company, desk, says, sees};
use crate::support::{cockpit, feed, frame, open, open_session, session, wait_until};
use ade_board::{LaneIs, RunIs, RunState};
use ade_core::{AgentStatus, BusEvent, Project, Surface};
use ade_devices::Beats;
use ade_mcp::Toolbox;
use ade_ui::board::Place;
use ade_ui::cockpit::CenterView;
use ade_ui::project::ProjectTab;
use ade_ui::{Shell, ids};
use gpui_kit::test::TestWindowExt;
use gpui_kit::{Entity, TestAppContext, VisualTestContext, px, size};

const PASSWORD: &str = "lighthouse-26";
const A_MOMENT: Duration = Duration::from_millis(20);
const SCENARIO: &str = include_str!("../../../ade-mcp/assets/add-an-expense.toml");

struct Harbor<'a> {
    shell: Entity<Shell>,
    toolbox: Toolbox,
    project: Project,
    session: ade_core::SessionId,
    home: tempfile::TempDir,
    cx: &'a mut VisualTestContext,
}

fn harbor<'a>(cx: &'a mut TestAppContext, scenario: Option<&str>) -> Harbor<'a> {
    harbor_in_time(cx, scenario, Beats::default())
}

fn harbor_in_time<'a>(
    cx: &'a mut TestAppContext,
    scenario: Option<&str>,
    beats: Beats,
) -> Harbor<'a> {
    let (shell, cx) = open(cx, None);
    cx.executor().allow_parking();
    cx.simulate_resize(size(px(1440.), px(944.)));
    let home = tempfile::tempdir().unwrap();
    let root = home.path().join("harbor_app");
    let shelf = root.join(".ade/scenarios");
    fs::create_dir_all(&shelf).unwrap();
    if let Some(text) = scenario {
        fs::write(shelf.join("add-an-expense.toml"), text).unwrap();
    }
    let project = Project::new("harbor_app", &root).with_surfaces([Surface::IosSim]);
    let resting = session(&project, "Add an expense", AgentStatus::Idle);
    let id = resting.id;
    feed(
        &shell,
        cx,
        vec![
            BusEvent::Project(Arc::new(project.clone())),
            BusEvent::Session(Arc::new(resting)),
        ],
    );
    let toolbox = company(&home.path().join("data"), beats);
    cockpit(&shell, cx).update(cx, |cockpit, cx| {
        cockpit.use_tools(toolbox.clone(), None, cx);
    });
    open_session(&shell, cx, id);
    Harbor {
        shell,
        toolbox,
        project,
        session: id,
        home,
        cx,
    }
}

impl Harbor<'_> {
    fn open_the_form(&mut self) {
        cockpit(&self.shell, self.cx).update(self.cx, |cockpit, cx| cockpit.open_board(cx));
        let desk = desk(&self.shell, self.cx);
        wait_until(self.cx, "the devices", |cx| {
            desk.read_with(cx, |desk, _| desk.devices().is_some())
        });
    }

    fn type_the_password(&mut self) {
        let field = ids::board_secret("password");
        self.cx.update(|window, cx| {
            window.click(field, cx);
            window.input(PASSWORD, cx);
        });
        frame(self.cx);
    }

    fn run(&mut self) -> Option<Arc<RunState>> {
        desk(&self.shell, self.cx).read_with(self.cx, |desk, _| desk.shown())
    }

    fn data(&self) -> std::path::PathBuf {
        self.home.path().join("data")
    }
}

impl Drop for Harbor<'_> {
    fn drop(&mut self) {
        self.toolbox.close_all();
    }
}

fn is_written_somewhere(folder: &Path, secret: &str) -> bool {
    let mut folders = vec![folder.to_path_buf()];
    while let Some(folder) = folders.pop() {
        for entry in fs::read_dir(&folder).into_iter().flatten().flatten() {
            let path = entry.path();
            if path.is_dir() {
                folders.push(path);
            } else if fs::read(&path).is_ok_and(|bytes| {
                bytes
                    .windows(secret.len())
                    .any(|it| it == secret.as_bytes())
            }) {
                return true;
            }
        }
    }
    false
}

#[gpui_kit::test]
fn a_run_is_put_together_started_and_told_and_the_secret_is_kept_nowhere(cx: &mut TestAppContext) {
    let mut harbor = harbor(cx, Some(SCENARIO));
    harbor.open_the_form();
    let cx = &mut *harbor.cx;
    assert!(says(cx, "An expense in another currency can be added"));
    assert!(says(cx, "9 steps · iOS, Android, web"));
    assert!(says(cx, "Started for the run, then shut down"));
    assert!(says(cx, "Fill in “Password”"));
    click(cx, ids::BOARD_START);
    assert!(harbor.run().is_none(), "it needs the password first");
    harbor.type_the_password();
    let cx = &mut *harbor.cx;
    assert!(!says(cx, PASSWORD), "it is typed hidden");
    assert!(says(cx, "Run on 2 lanes"), "what is on, and a page");
    click(cx, ids::board_device("android:harbor-pixel"));
    assert!(says(cx, "Run on 3 lanes"));
    click(cx, ids::BOARD_ADD_VARIANT);
    assert!(says(cx, "Run on 6 lanes"));
    assert!(says(cx, "3 at once, the rest waits"));
    click(cx, ids::BOARD_START);
    let desk = desk(&harbor.shell, cx);
    wait_until(cx, "the run", |cx| {
        desk.read_with(cx, |desk, _| desk.shown().is_some())
    });
    let run = harbor.run().unwrap();
    assert_eq!(run.lanes.len(), 6);
    assert_eq!(run.owner, harbor.session.to_string());
    let cx = &mut *harbor.cx;
    let page = harbor.shell.read_with(cx, |shell, _| shell.board().clone());
    wait_until(cx, "a live screen", |cx| {
        page.read_with(cx, |page, _| page.screens().count() > 0)
    });
    wait_until(cx, "the end", |cx| {
        desk.read_with(cx, |desk, _| {
            desk.shown().is_some_and(|run| run.is != RunIs::Going)
        })
    });
    assert_eq!(page.read_with(cx, |page, _| page.screens().count()), 0);
    let form = page.read_with(cx, |page, _| page.form().clone());
    let left = form.read_with(cx, |form, _| form.secrets().len());
    assert_eq!(left, 0, "the form forgot it");
    let data = harbor.data();
    assert!(data.join("reports").is_dir());
    assert!(!is_written_somewhere(&data, PASSWORD));
}

#[gpui_kit::test]
fn a_lane_and_a_run_are_stopped_from_the_board(cx: &mut TestAppContext) {
    let mut harbor = harbor(cx, Some(SCENARIO));
    harbor.open_the_form();
    harbor.type_the_password();
    let cx = &mut *harbor.cx;
    click(cx, ids::BOARD_START);
    let desk = desk(&harbor.shell, cx);
    wait_until(cx, "the first steps", |cx| {
        let run = desk.read_with(cx, |desk, _| desk.shown());
        run.is_some_and(|run| {
            let plays = |state: &LaneIs| matches!(state, LaneIs::Playing { .. });
            run.lanes.iter().all(|lane| plays(&lane.state))
        })
    });
    click(cx, ids::board_lane_tool(1, "stop"));
    wait_until(cx, "the lane to stop", |cx| {
        let run = desk.read_with(cx, |desk, _| desk.shown()).unwrap();
        run.lanes[1].state == LaneIs::Stopped
    });
    let run = harbor.run().unwrap();
    assert!(!matches!(run.lanes[0].state, LaneIs::Stopped));
    let cx = &mut *harbor.cx;
    if run.is == RunIs::Going {
        click(cx, ids::BOARD_STOP);
    }
    wait_until(cx, "the end", |cx| {
        desk.read_with(cx, |desk, _| {
            desk.shown().is_some_and(|run| run.is != RunIs::Going)
        })
    });
}

#[gpui_kit::test]
fn a_lane_is_taken_over_and_given_back(cx: &mut TestAppContext) {
    let beats = Beats::by_hand();
    let mut harbor = harbor_in_time(cx, Some(SCENARIO), beats.clone());
    harbor.open_the_form();
    harbor.type_the_password();
    let cx = &mut *harbor.cx;
    click(cx, ids::BOARD_START);
    wait_until(cx, "a screen that can be taken", |cx| {
        beats.advance(Duration::from_millis(20));
        sees(cx, ids::board_lane_tool(0, "hold"))
    });
    click(cx, ids::board_lane_tool(0, "hold"));
    assert!(says(cx, "Yours, the lane waits"));
    click(cx, ids::board_lane_tool(0, "hold"));
    assert!(!says(cx, "Yours, the lane waits"));
    beats.end();
}

#[gpui_kit::test]
fn a_lane_keeps_its_own_last_screen_when_its_phone_is_with_the_next_lane(cx: &mut TestAppContext) {
    let beats = Beats::by_hand();
    let mut harbor = harbor_in_time(cx, Some(SCENARIO), beats.clone());
    harbor.open_the_form();
    harbor.type_the_password();
    let cx = &mut *harbor.cx;
    click(cx, ids::BOARD_ADD_VARIANT);
    let page = harbor.shell.read_with(cx, |shell, _| shell.board().clone());
    click(cx, ids::BOARD_START);
    let desk = desk(&harbor.shell, cx);
    wait_until(cx, "a picture of the first lane", |cx| {
        beats.advance(A_MOMENT);
        let run = desk.read_with(cx, |desk, _| desk.shown());
        let plays = run.is_some_and(|run| matches!(run.lanes[0].state, LaneIs::Playing { .. }));
        plays
            && page.read_with(cx, |page, cx| {
                let screen = page.screens().next();
                screen.is_some_and(|screen| screen.read(cx).last_picture().is_some())
            })
    });

    let engine = harbor.toolbox.board().state();
    let lane = |at: usize| engine.borrow().runs[0].lanes[at].state.clone();
    let until = |what: &str, is: &dyn Fn() -> bool| {
        let begun = Instant::now();
        while !is() {
            assert!(begun.elapsed() < Duration::from_secs(60), "{what}");
            beats.advance(A_MOMENT);
            std::thread::sleep(Duration::from_millis(1));
        }
        Instant::now()
    };
    let ended = until("the first lane goes on for ever", &|| {
        !matches!(lane(0), LaneIs::Playing { .. })
    });
    until(
        "the second lane does not get far",
        &|| matches!(lane(1), LaneIs::Playing { step } if step > 1),
    );
    frame(cx);
    assert_eq!(harbor.run().unwrap().is, RunIs::Going, "the clock stands");
    let cx = &mut *harbor.cx;

    let last = page.read_with(cx, |page, _| page.last_picture(0).cloned());
    let taken = last.expect("the lane had a picture").taken();
    let late = taken.saturating_duration_since(ended);
    assert_eq!(late, Duration::ZERO, "it shows the screen of another lane");
    beats.end();
}

#[gpui_kit::test]
fn a_project_without_scenarios_offers_one_action(cx: &mut TestAppContext) {
    let harbor = harbor(cx, None);
    let cx = &mut *harbor.cx;
    cockpit(&harbor.shell, cx).update(cx, |cockpit, cx| cockpit.open_board(cx));
    wait_until(cx, "the empty shelf", |cx| says(cx, "No scenarios yet"));
    assert!(!sees(cx, ids::BOARD_START));
    click(cx, ids::BOARD_NEW_SCENARIO);
    let view = cockpit(&harbor.shell, cx).read_with(cx, |cockpit, _| cockpit.view());
    assert_eq!(view, CenterView::Session);
    assert!(written(&harbor.shell, cx).contains("scenario_save"));
}

#[gpui_kit::test]
fn the_project_page_lists_its_scenarios_and_runs_one(cx: &mut TestAppContext) {
    let harbor = harbor(cx, Some(SCENARIO));
    let shelf = harbor.project.root.join(".ade/scenarios");
    fs::write(shelf.join("broken.toml"), "version = 1\nname = 3\n").unwrap();
    let cx = &mut *harbor.cx;
    cockpit(&harbor.shell, cx).update(cx, |cockpit, cx| {
        cockpit.open_project(harbor.project.id, cx);
    });
    let project = harbor
        .shell
        .read_with(cx, |shell, _| shell.project().clone());
    project.update(cx, |project, cx| project.show(ProjectTab::Scenarios, cx));
    wait_until(cx, "the scenarios", |cx| {
        sees(cx, ids::scenario("add-an-expense"))
    });
    assert!(sees(cx, ids::scenario("broken")), "a broken file is told");
    assert!(!sees(cx, ids::scenario_run("broken")));
    click(cx, ids::scenario_run("add-an-expense"));
    let desk = desk(&harbor.shell, cx);
    assert_eq!(
        desk.read_with(cx, |desk, _| desk.place().clone()),
        Place::Start
    );
    wait_until(cx, "the form", |cx| says(cx, "New run"));
}
