use std::collections::HashSet;

use ade_core::{
    MOST_COPIES, ProjectId, QueueTaskId, QueuedTask, TaskPlace, began_its_copy, copies_held,
};
use ade_words as say;

use super::words::in_short;
use crate::cockpit::CockpitState;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Room {
    OfARow,
    OfATooltip,
}

enum Copies<'a> {
    SomeAreFree,
    WaitForALook(Vec<&'a QueuedTask>),
    AreAllInUse,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum Held {
    InSlot(u8),
    By(QueueTaskId),
}

fn copy_of(task: &QueuedTask, state: &CockpitState) -> Option<Held> {
    match state.session(task.session_id?) {
        Some(session) => session.slot.map(Held::InSlot),
        None => task.got_a_copy().then_some(Held::By(task.id)),
    }
}

fn of(project: ProjectId, state: &CockpitState) -> Copies<'_> {
    let known = state.queue().tasks().iter().chain(state.ways().tasks());
    let own = known.map(|task| &**task);
    let own: Vec<&QueuedTask> = own.filter(|task| task.project_id == project).collect();
    let held = copies_held(&own, |task| copy_of(task, state)).remove(&project);
    if held.unwrap_or_default() < usize::from(MOST_COPIES) {
        return Copies::SomeAreFree;
    }
    let comes_to =
        |task: &&&QueuedTask| matches!(task.place, TaskPlace::SameCopy(_)) && !task.step.is_over();
    let followers = own.iter().filter(comes_to);
    let awaited: HashSet<QueueTaskId> = followers
        .map(|task| began_its_copy(task, &own).id)
        .collect();
    let gives_back = |task: &&QueuedTask| {
        let has_ended = task.step.is_over() && task.holds_its_copy();
        has_ended && !awaited.contains(&task.id) && copy_of(task, state).is_some()
    };
    let ended: Vec<&QueuedTask> = own.iter().copied().filter(gives_back).collect();
    match ended.is_empty() {
        true => Copies::AreAllInUse,
        false => Copies::WaitForALook(ended),
    }
}

fn until_one_is_seen(ended: &[&QueuedTask], copies: String) -> String {
    let first = ended.first().map(|task| task.name()).unwrap_or_default();
    let name = in_short(first);
    match ended.len().saturating_sub(1) {
        0 => say::queue::no_copy_until_seen(copies, name),
        more => say::queue::no_copy_until_one_seen(copies, name, more),
    }
}

pub(super) fn awaited(task: &QueuedTask, state: &CockpitState, room: Room) -> String {
    let (most, written) = (usize::from(MOST_COPIES), MOST_COPIES.to_string());
    match (of(task.project_id, state), room) {
        (Copies::SomeAreFree, _) => say::queue::no_space_yet().to_owned(),
        (Copies::WaitForALook(_), Room::OfARow) => say::queue::no_copy_yet_short(most),
        (Copies::WaitForALook(ended), Room::OfATooltip) => until_one_is_seen(&ended, written),
        (Copies::AreAllInUse, Room::OfARow) => say::queue::copies_in_use_short(most),
        (Copies::AreAllInUse, Room::OfATooltip) => say::queue::copies_in_use(written),
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use ade_core::{
        BusEvent, QueueDraft, QueueReason, QueueStep, TaskPlace, TaskSession, VariantDraft,
        VariantGroup, VariantGroupId, VariantsDraft, time,
    };
    use ade_words::{Tongue, said_in};

    use super::*;
    use crate::queue::{reason, whole_reason};

    const DISK: &str = "needs 15 GB free on this Mac";
    const LOOK: &str = "all 12 copies taken: look at ended tasks";
    const UNTIL_SEEN: &str =
        "needs a free copy: all 12 are taken until you look at a task that has ended";

    fn task_of(project: ProjectId, step: QueueStep) -> QueuedTask {
        let draft = QueueDraft::new(project, "Trip export");
        let mut task = QueuedTask::new(draft, 0, time::now());
        task.step = step;
        task
    }

    fn told(task: &QueuedTask) -> BusEvent {
        BusEvent::QueueTask(Arc::new(task.clone()))
    }

    fn in_a_copy(task: &mut QueuedTask, slot: Option<u8>) -> BusEvent {
        let mut session = TaskSession::new("Trip export", "", "/work/harbor");
        (session.project_id, session.slot) = (Some(task.project_id), slot);
        task.session_id = Some(session.id);
        BusEvent::Session(Arc::new(session))
    }

    fn holding(project: ProjectId, step: QueueStep, slot: u8) -> [BusEvent; 2] {
        let mut task = task_of(project, step);
        [in_a_copy(&mut task, Some(slot)), told(&task)]
    }

    fn eleven(project: ProjectId) -> CockpitState {
        let most = MOST_COPIES - 1;
        CockpitState::after((0..most).flat_map(|slot| holding(project, QueueStep::Done, slot)))
    }

    fn hears(state: &mut CockpitState, events: impl IntoIterator<Item = BusEvent>) {
        for event in events {
            state.apply(&event, &mut Vec::new());
        }
    }

    fn says(state: &CockpitState, project: ProjectId) -> String {
        let mut waiting = task_of(project, QueueStep::Waiting);
        waiting.reason = Some(QueueReason::NoSpace);
        said_in(Tongue::English, || reason(&waiting, state))
    }

    fn says_in_full(state: &CockpitState, project: ProjectId, tongue: Tongue) -> [String; 2] {
        let mut waiting = task_of(project, QueueStep::Waiting);
        waiting.reason = Some(QueueReason::NoSpace);
        let said = |all: fn(&QueuedTask, &CockpitState) -> String| {
            said_in(tongue, || all(&waiting, state))
        };
        [said(reason), said(whole_reason)]
    }

    #[test]
    fn a_task_that_waits_for_a_copy_says_so_and_not_that_the_disk_is_full() {
        let project = ProjectId::new();
        let mut state = eleven(project);
        assert_eq!(says(&state, project), DISK);

        let mut last = task_of(project, QueueStep::Done);
        let session = in_a_copy(&mut last, Some(11));
        hears(&mut state, [session, told(&last)]);
        let whole = format!("{UNTIL_SEEN}: “Trip export” or 11 more");
        let english = says_in_full(&state, project, Tongue::English);
        assert_eq!(english, [LOOK.to_owned(), whole]);

        last.seen_at = Some(time::now());
        hears(&mut state, [told(&last)]);
        assert_eq!(says(&state, project), DISK);
    }

    fn ended_as(project: ProjectId, name: &str, slot: u8) -> [BusEvent; 2] {
        let draft = QueueDraft::new(project, name);
        let mut task = QueuedTask::new(draft, u32::from(slot), time::now());
        task.step = QueueStep::Done;
        [in_a_copy(&mut task, Some(slot)), told(&task)]
    }

    #[test]
    fn the_whole_reason_names_the_ended_task_whose_copy_a_look_gives_back() {
        let project = ProjectId::new();
        let at_work = |slots: std::ops::Range<u8>| {
            slots.flat_map(move |slot| holding(project, QueueStep::Asked, slot))
        };
        let whole = |state: &CockpitState, tongue| says_in_full(state, project, tongue)[1].clone();

        let mut one = CockpitState::after(at_work(1..MOST_COPIES));
        hears(&mut one, ended_as(project, "Receipts of the year", 0));
        assert_eq!(
            whole(&one, Tongue::English),
            format!("{UNTIL_SEEN}: “Receipts of the year”")
        );
        for tongue in Tongue::ALL {
            let said = whole(&one, tongue);
            assert!(said.contains("Receipts of the year"), "{tongue:?}: {said}");
        }

        let mut two = CockpitState::after(at_work(2..MOST_COPIES));
        hears(&mut two, ended_as(project, "Receipts of the year", 0));
        let long = "Trip export with one row for every expense of the journey";
        hears(&mut two, ended_as(project, long, 1));
        assert_eq!(
            whole(&two, Tongue::English),
            format!("{UNTIL_SEEN}: “Receipts of the year” or 1 more")
        );

        let mut cut = CockpitState::after(at_work(1..MOST_COPIES));
        hears(&mut cut, ended_as(project, long, 0));
        assert_eq!(
            whole(&cut, Tongue::English),
            format!("{UNTIL_SEEN}: “Trip export with one row for every expen…”")
        );
    }

    #[test]
    fn an_ended_task_that_a_follower_still_comes_to_is_not_named() {
        let project = ProjectId::new();
        let at_work = (1..MOST_COPIES).flat_map(|slot| holding(project, QueueStep::Asked, slot));
        let mut state = CockpitState::after(at_work);
        let draft = QueueDraft::new(project, "Owner of a copy");
        let mut owner = QueuedTask::new(draft, 0, time::now());
        owner.step = QueueStep::Done;
        let its_copy = in_a_copy(&mut owner, Some(0));
        let mut follower = task_of(project, QueueStep::Waiting);
        follower.place = TaskPlace::SameCopy(owner.id);
        hears(&mut state, [its_copy, told(&owner), told(&follower)]);
        let in_use = [
            "all 12 copies are in use",
            "needs a free copy: all 12 are held by tasks that have not ended",
        ];
        assert_eq!(
            says_in_full(&state, project, Tongue::English),
            in_use,
            "a look at the owner gives no copy back while its follower comes"
        );

        hears(&mut state, ended_as(project, "Receipts of the year", 12));
        let named = format!("{UNTIL_SEEN}: “Receipts of the year”");
        assert_eq!(
            says_in_full(&state, project, Tongue::English),
            [LOOK.to_owned(), named],
            "only who gives a copy back is named and counted"
        );
    }

    #[test]
    fn a_task_that_failed_before_it_got_a_copy_is_not_counted_as_one() {
        let project = ProjectId::new();
        let text = || "the branch exists".to_owned();
        for why in [
            QueueReason::NoSpace,
            QueueReason::Copy(text()),
            QueueReason::Hooks(text()),
        ] {
            let mut state = eleven(project);
            let mut failed = task_of(project, QueueStep::Failed);
            failed.session_id = Some(ade_core::SessionId::new());
            failed.reason = Some(why.clone());
            hears(&mut state, [told(&failed)]);
            assert_eq!(says(&state, project), DISK, "{why:?}");
        }
        let mut state = eleven(project);
        let mut set_up = task_of(project, QueueStep::Failed);
        set_up.reason = Some(QueueReason::Setup(text()));
        let session = in_a_copy(&mut set_up, Some(11));
        hears(&mut state, [session, told(&set_up)]);
        assert_eq!(says(&state, project), LOOK, "its copy was made");
    }

    #[test]
    fn the_copies_of_variants_are_counted_with_those_of_the_queue() {
        let project = ProjectId::new();
        let slots = 0..MOST_COPIES - 4;
        let mut state =
            CockpitState::after(slots.flat_map(|slot| holding(project, QueueStep::Done, slot)));
        let each = [(); 4].map(|()| VariantDraft::default());
        let draft = VariantsDraft::new(project, "Fix the rounding", each);
        let base = ("7c2e91a".to_owned(), None);
        let id = VariantGroupId::new();
        let (mut group, tasks) = VariantGroup::of(id, &draft, base, 20, time::now());
        group.has_copies = true;
        let sessions: Vec<_> = group.variants.iter().map(|it| it.session).collect();
        hears(&mut state, [BusEvent::Variants(Arc::new(group))]);
        for ((mut task, session), slot) in tasks.into_iter().zip(sessions).zip(MOST_COPIES - 4..) {
            let mut own = TaskSession::new("Fix the rounding", "", "/work/harbor");
            (own.id, own.project_id, own.slot) = (session, Some(project), Some(slot));
            (task.step, task.session_id) = (QueueStep::Working, Some(session));
            hears(&mut state, [BusEvent::Session(Arc::new(own)), told(&task)]);
        }
        assert!(state.queue().tasks().iter().all(|task| task.step.is_over()));
        assert_eq!(says(&state, project), LOOK);
    }

    #[test]
    fn a_copy_is_counted_by_its_session_and_by_its_task_when_the_session_went() {
        let project = ProjectId::new();
        let mut state = eleven(project);
        let mut preparing = task_of(project, QueueStep::Preparing);
        preparing.session_id = Some(ade_core::SessionId::new());
        hears(&mut state, [told(&preparing)]);
        assert_eq!(says(&state, project), DISK, "its copy is not made yet");
        let setting_up = in_a_copy(&mut preparing, Some(11));
        hears(&mut state, [setting_up, told(&preparing)]);
        let in_use = "all 12 copies are in use";
        assert_ne!(says(&state, project), DISK, "its copy is being set up");

        let ended = (0..MOST_COPIES).map(|_| {
            let mut task = task_of(project, QueueStep::Done);
            task.session_id = Some(ade_core::SessionId::new());
            told(&task)
        });
        assert_eq!(says(&CockpitState::after(ended), project), LOOK);

        let at_work = (0..MOST_COPIES).flat_map(|slot| {
            let step = [QueueStep::Asked, QueueStep::Limited][usize::from(slot % 2)];
            holding(project, step, slot)
        });
        let state = CockpitState::after(at_work);
        assert_eq!(says(&state, project), in_use);
        for tongue in Tongue::ALL {
            let [short, whole] = says_in_full(&state, project, tongue);
            assert!(
                short.contains("12") && whole.contains("12"),
                "{short} {whole}"
            );
            assert!(short.chars().count() < whole.chars().count(), "{tongue:?}");
        }
    }

    #[test]
    fn only_copies_of_the_same_project_that_were_made_are_counted() {
        let (project, other) = (ProjectId::new(), ProjectId::new());
        let mut state = eleven(project);
        let owner = state.queue().tasks()[0].id;
        let mut follower = task_of(project, QueueStep::Done);
        follower.place = TaskPlace::SameCopy(owner);
        let beside = in_a_copy(&mut follower, None);
        let mut in_the_main = task_of(project, QueueStep::Done);
        in_the_main.place = TaskPlace::Main;
        let main = in_a_copy(&mut in_the_main, None);
        let never_began = task_of(project, QueueStep::Skipped);
        let mut seen = task_of(project, QueueStep::Done);
        seen.seen_at = Some(time::now());
        let looked_at = in_a_copy(&mut seen, Some(11));
        hears(&mut state, [beside, main, looked_at]);
        hears(&mut state, holding(other, QueueStep::Done, 11));
        let tasks = [follower, in_the_main, never_began, seen];
        hears(&mut state, tasks.iter().map(told));
        assert_eq!(says(&state, project), DISK);
    }
}
