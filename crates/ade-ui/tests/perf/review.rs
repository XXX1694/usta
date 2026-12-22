use ade_core::{AgentKind, Project, SessionId};
use ade_ui::cockpit::{Choices, Cockpit, PanelTab};
use ade_ui::{Shell, ids};
use gpui_kit::{Entity, TestAppContext, VisualTestContext};

use super::{FRAMES, Frames, memory, wheel, within_budget};
use crate::support::repo::{Repo, lines};
use crate::support::{cockpit, open, use_plain_shell, wait_until};

const REVIEWED_FILES: usize = 40;
const FILE_LINES: usize = 400;

pub struct Review<'a> {
    pub shell: Entity<Shell>,
    pub cockpit: Entity<Cockpit>,
    pub session: SessionId,
    _repo: Repo,
    pub cx: &'a mut VisualTestContext,
}

pub fn review(cx: &mut TestAppContext) -> Review<'_> {
    let (shell, cx) = open(cx, None);
    use_plain_shell(&shell, cx);
    let repo = Repo::new();
    let file = |at: usize| format!("src/module_{at}.txt");
    for at in 0..REVIEWED_FILES {
        repo.write(&file(at), &lines(FILE_LINES));
    }
    repo.commit_all("modules");
    let cockpit = cockpit(&shell, cx);
    let session = cx.update(|window, cx| {
        cockpit.update(cx, |cockpit, cx| {
            let project = cockpit.register_project(Project::new("harbor", &repo.root), cx);
            let session = cockpit
                .start_session(project, Choices::default().of(AgentKind::Shell), window, cx)
                .expect("the project exists, so the session starts");
            cockpit.show_panel(PanelTab::Changes, cx);
            session
        })
    });
    let rewritten: String = (1..=FILE_LINES)
        .map(|line| {
            if (100..220).contains(&line) {
                format!("changed line {line}\n")
            } else {
                format!("line {line}\n")
            }
        })
        .collect();
    for at in 0..REVIEWED_FILES {
        repo.write(&file(at), &rewritten);
    }
    let changed = |cx: &mut VisualTestContext| {
        cockpit.read_with(cx, |cockpit, _| {
            let session = cockpit.state().session(session)?;
            Some(cockpit.git_of(session)?.files.len())
        })
    };
    wait_until(cx, "the review of every file", |cx| {
        changed(cx) == Some(REVIEWED_FILES)
    });
    Review {
        shell,
        cockpit,
        session,
        _repo: repo,
        cx,
    }
}

#[gpui_kit::test]
#[ignore = "a measurement: cargo test -p ade-ui --release --test perf -- --ignored --nocapture"]
fn a_large_review_is_drawn_within_the_frame_budget(cx: &mut TestAppContext) {
    let Review {
        cockpit,
        session,
        _repo: _kept,
        cx,
        ..
    } = review(cx);
    let shown: usize = cockpit.read_with(cx, |cockpit, _| {
        let session = cockpit.state().session(session).unwrap();
        let view = cockpit.git_of(session).unwrap();
        view.files
            .iter()
            .flat_map(|file| &file.hunks)
            .map(|hunk| hunk.lines.len())
            .sum()
    });
    println!("PERF review files={REVIEWED_FILES} diff_lines={shown}");

    let mut redraw = Frames::new("review_40_files_redraw");
    for _ in 0..FRAMES {
        redraw.frame(cx, |cx| cockpit.update(cx, |_, cx| cx.notify()));
    }
    within_budget(redraw.report(), "a large review");

    let mut scroll = Frames::new("review_40_files_scroll_240_px_a_frame");
    for at in 0..FRAMES {
        let by = if at < FRAMES / 2 { -240. } else { 240. };
        scroll.frame(cx, |cx| wheel(cx, ids::CHANGES_SCROLL, by));
    }
    within_budget(scroll.report(), "a scrolled large review");
    memory("a_review_of_40_files");
}
