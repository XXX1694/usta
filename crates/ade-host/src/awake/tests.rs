use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

use ade_core::{LidGuard, TaskSession};
use tokio::time::advance;

use super::lid::tests::Pretended;
use super::*;

#[derive(Default)]
struct Told {
    kept: usize,
    is_held: bool,
    refuses: bool,
}

#[derive(Clone)]
struct Stand {
    told: Arc<Mutex<Told>>,
    power: Arc<Mutex<Power>>,
}

impl Stand {
    fn with(percent: u8, is_plugged: bool) -> Self {
        Self {
            told: Arc::default(),
            power: Arc::new(Mutex::new(Power {
                is_plugged,
                percent: Some(percent),
            })),
        }
    }

    fn is(&self, percent: u8, is_plugged: bool) {
        *self.power.lock().unwrap() = Power {
            is_plugged,
            percent: Some(percent),
        };
    }

    fn is_held(&self) -> bool {
        self.told.lock().unwrap().is_held
    }
}

impl Door for Stand {
    fn power(&self) -> Power {
        *self.power.lock().unwrap()
    }

    fn keeps(&mut self) -> bool {
        let mut told = self.told.lock().unwrap();
        told.kept += 1;
        told.is_held = !told.refuses;
        told.is_held
    }

    fn lets_go(&mut self) {
        self.told.lock().unwrap().is_held = false;
    }
}

async fn passes(seconds: u64) {
    for _ in 0..seconds {
        advance(Duration::from_secs(1)).await;
        for _ in 0..4 {
            tokio::task::yield_now().await;
        }
    }
}

#[tokio::test(start_paused = true)]
async fn a_mac_stays_awake_while_somebody_works_and_a_minute_longer() {
    let stand = Stand::with(80, true);
    let (need, wanted) = watch::channel(Need::Nothing);
    let awake = keeps_awake(wanted, stand.clone());
    passes(5).await;
    assert!(!stand.is_held());
    need.send_replace(Need::Works);
    passes(1).await;
    assert!(stand.is_held());
    passes(11 * 60).await;
    assert!(stand.is_held());
    let kept = stand.told.lock().unwrap().kept;
    assert_eq!(kept, 3, "it is kept anew before the time is over");
    need.send_replace(Need::Nothing);
    passes(55).await;
    assert!(stand.is_held(), "the next turn may begin at once");
    passes(10).await;
    assert!(!stand.is_held());
    assert!(!awake.stands.borrow().is_kept);
}

#[tokio::test(start_paused = true)]
async fn a_battery_that_runs_low_lets_the_mac_sleep_until_there_is_enough() {
    let stand = Stand::with(40, false);
    let (_need, wanted) = watch::channel(Need::Works);
    let awake = keeps_awake(wanted, stand.clone());
    passes(1).await;
    assert!(stand.is_held(), "a battery is no reason to sleep");
    stand.is(19, false);
    passes(61).await;
    assert!(!stand.is_held());
    assert!(awake.stands.borrow().is_low);
    stand.is(23, false);
    passes(61).await;
    assert!(!stand.is_held(), "it does not go to and fro at the bound");
    stand.is(25, false);
    passes(61).await;
    assert!(stand.is_held());
    stand.is(10, false);
    passes(61).await;
    assert!(!stand.is_held());
    stand.is(10, true);
    passes(61).await;
    assert!(stand.is_held(), "the power is back");
    assert!(!awake.stands.borrow().is_low);
}

#[tokio::test(start_paused = true)]
async fn waiting_for_a_limit_keeps_only_a_mac_that_is_plugged_in() {
    let stand = Stand::with(90, false);
    let (_need, wanted) = watch::channel(Need::OnlyWhenPlugged);
    let _awake = keeps_awake(wanted, stand.clone());
    passes(5).await;
    assert!(!stand.is_held());
    stand.is(90, true);
    passes(61).await;
    assert!(stand.is_held());
}

#[tokio::test(start_paused = true)]
async fn a_mac_that_does_not_let_itself_be_kept_is_told() {
    let stand = Stand::with(90, true);
    stand.told.lock().unwrap().refuses = true;
    let (_need, wanted) = watch::channel(Need::Works);
    let awake = keeps_awake(wanted, stand.clone());
    passes(1).await;
    let told = *awake.stands.borrow();
    assert!(told.is_refused && !told.is_kept, "{told:?}");
    stand.told.lock().unwrap().refuses = false;
    passes(5 * 60 + 1).await;
    assert!(awake.stands.borrow().is_kept, "it is asked again");
}

#[tokio::test(start_paused = true)]
async fn who_works_is_heard_from_the_sessions() {
    let bus = EventBus::default();
    let need = who_works(&bus, |_| false);
    let mut one = TaskSession::new("one", "", "/work/shop");
    let two = TaskSession::new("two", "", "/work/shop");
    one.agent_status = AgentStatus::Working;
    bus.publish_session(two.clone());
    bus.publish_session(one.clone());
    passes(1).await;
    assert_eq!(*need.borrow(), Need::Works);
    one.agent_status = AgentStatus::NeedsYou;
    bus.publish_session(one.clone());
    passes(1).await;
    assert_eq!(*need.borrow(), Need::Nothing, "it waits for a person");
    one.agent_status = AgentStatus::Working;
    bus.publish_session(one.clone());
    bus.publish(BusEvent::SessionDeleted(one.id));
    passes(1).await;
    assert_eq!(*need.borrow(), Need::Nothing);
}

#[tokio::test(start_paused = true)]
async fn the_agents_and_the_queue_keep_the_mac_awake_together() {
    let (agents, queue) = (
        watch::Sender::new(Need::Nothing),
        watch::Sender::new(Need::OnlyWhenPlugged),
    );
    let need = who_needs_more(agents.subscribe(), queue.subscribe());
    passes(1).await;
    assert_eq!(*need.borrow(), Need::OnlyWhenPlugged);
    agents.send_replace(Need::Works);
    passes(1).await;
    assert_eq!(*need.borrow(), Need::Works);
    queue.send_replace(Need::Nothing);
    passes(1).await;
    assert_eq!(*need.borrow(), Need::Works, "an agent is still at work");
    agents.send_replace(Need::Nothing);
    passes(1).await;
    assert_eq!(*need.borrow(), Need::Nothing);
}

#[tokio::test(start_paused = true)]
async fn an_agent_that_fell_alone_does_not_keep_the_mac_awake() {
    let bus = EventBus::default();
    let fell = Arc::<AtomicBool>::default();
    let asked = Arc::clone(&fell);
    let need = who_works(&bus, move |_| asked.load(Ordering::SeqCst));
    let mut one = TaskSession::new("one", "", "/work/shop");
    one.agent_status = AgentStatus::Working;
    bus.publish_session(one);
    passes(5).await;
    assert_eq!(*need.borrow(), Need::Works);
    fell.store(true, Ordering::SeqCst);
    passes(5).await;
    assert_eq!(*need.borrow(), Need::Nothing);
}

fn closed(lid: &Pretended, folder: &tempfile::TempDir) -> (watch::Sender<bool>, Option<Closed>) {
    let (turns, is_wanted) = watch::channel(false);
    let lid = lid.kept_in(folder.path());
    (turns, Some(Closed { lid, is_wanted }))
}

#[tokio::test(start_paused = true)]
async fn the_lid_is_held_only_with_the_switch_and_while_the_mac_is_kept_awake() {
    let (stand, lid) = (Stand::with(80, true), Pretended::mac());
    let folder = tempfile::tempdir().unwrap();
    let (turns, closed) = closed(&lid, &folder);
    let (need, wanted) = watch::channel(Need::Works);
    let awake = keeps_awake_closed(wanted, stand.clone(), closed);
    passes(1).await;
    assert!(stand.is_held());
    assert_eq!(awake.stands.borrow().lid, LidHold::Rests);
    assert_eq!(lid.was_asked(), 0, "nobody switched it on");

    turns.send(true).unwrap();
    passes(1).await;
    assert_eq!(awake.stands.borrow().lid, LidHold::Holds);
    assert_eq!(lid.heard(), [false]);

    need.send(Need::Nothing).unwrap();
    passes(59).await;
    assert_eq!(lid.heard(), [false], "a minute is given to the next one");
    passes(2).await;
    assert_eq!(awake.stands.borrow().lid, LidHold::Rests);
    assert_eq!(lid.heard(), [false, true]);

    need.send(Need::Works).unwrap();
    passes(1).await;
    assert_eq!(lid.heard(), [false, true, false]);
    turns.send(false).unwrap();
    passes(1).await;
    assert!(stand.is_held(), "the agents still work");
    assert_eq!(awake.stands.borrow().lid, LidHold::Rests);
    assert_eq!(lid.heard(), [false, true, false, true]);
}

#[tokio::test(start_paused = true)]
async fn a_held_lid_is_asked_for_anew_four_times_a_minute() {
    let (stand, lid) = (Stand::with(80, true), Pretended::mac());
    let folder = tempfile::tempdir().unwrap();
    let (turns, closed) = closed(&lid, &folder);
    turns.send(true).unwrap();
    let (_need, wanted) = watch::channel(Need::Works);
    let awake = keeps_awake_closed(wanted, stand, closed);
    passes(1).await;
    let at_first = lid.was_asked();
    assert!(at_first >= 1);
    lid.is(|told| told.brings_no_sleep = false);
    passes(16).await;
    assert!(
        lid.brings_no_sleep(),
        "macOS took it back and was asked again"
    );
    passes(45).await;
    let asked = lid.was_asked() - at_first;
    assert!((4..=5).contains(&asked), "asked {asked} times in a minute");
    assert_eq!(awake.stands.borrow().lid, LidHold::Holds);
    assert_eq!(lid.heard(), [false]);
}

#[tokio::test(start_paused = true)]
async fn power_heat_a_display_and_a_low_battery_leave_the_lid_to_macos_within_a_minute() {
    let (stand, lid) = (Stand::with(80, true), Pretended::mac());
    let folder = tempfile::tempdir().unwrap();
    let (turns, closed) = closed(&lid, &folder);
    turns.send(true).unwrap();
    let (_need, wanted) = watch::channel(Need::Works);
    let awake = keeps_awake_closed(wanted, stand.clone(), closed);
    passes(1).await;
    assert_eq!(awake.stands.borrow().lid, LidHold::Holds);

    lid.is(|told| told.mac.is_plugged = Some(false));
    passes(16).await;
    assert_eq!(
        awake.stands.borrow().lid,
        LidHold::HeldBack(LidGuard::Power)
    );
    assert_eq!(lid.heard(), [false, true]);
    assert!(
        stand.is_held(),
        "on battery the agents go on with the lid open"
    );

    lid.is(|told| told.mac.is_plugged = Some(true));
    passes(16).await;
    assert_eq!(lid.heard(), [false, true, false]);
    lid.is(|told| told.mac.is_hot = None);
    passes(16).await;
    assert_eq!(awake.stands.borrow().lid, LidHold::Unread(LidGuard::Heat));
    assert_eq!(lid.heard(), [false, true, false, true]);

    lid.is(|told| told.mac.is_hot = Some(false));
    passes(16).await;
    assert_eq!(lid.heard(), [false, true, false, true, false]);
    lid.is(|told| told.mac.has_another_display = Some(true));
    passes(61).await;
    let beside = LidHold::HeldBack(LidGuard::Display);
    assert_eq!(awake.stands.borrow().lid, beside);
    assert_eq!(lid.heard().len(), 5, "beside a display nothing is asked");

    lid.is(|told| told.mac.has_another_display = Some(false));
    stand.is(10, false);
    passes(61).await;
    assert!(!stand.is_held());
    assert_eq!(awake.stands.borrow().lid, LidHold::Rests);
    assert_eq!(lid.heard(), [false, true, false, true, false, true]);

    drop(awake);
    passes(1).await;
    assert_eq!(lid.heard().len(), 6, "a host that leaves has nothing left");
}
