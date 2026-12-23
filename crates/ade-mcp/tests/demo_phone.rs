#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::sync::Arc;
use std::time::{Duration, Instant};

use ade_core::{BusRecv, EventBus, SessionId};
use ade_devices::DEMO_PHONE;
use ade_devices::live::{Act, Pace, Phase, Place, Touch};
use ade_mcp::{DemoMachine, Toolbox};

#[test]
fn the_demo_phone_reaches_the_preview_like_any_device_and_says_nothing_in_the_chat() {
    let home = tempfile::tempdir().unwrap();
    let bus = EventBus::new(64);
    let mut heard = bus.subscribe();
    let toolbox = Toolbox::on(bus.clone(), home.path(), Arc::new(DemoMachine::default()));
    let session = SessionId::new();
    toolbox.hand_over(session, DEMO_PHONE).unwrap();
    toolbox.hand_over(session, DEMO_PHONE).unwrap();
    assert!(toolbox.hand_over(session, "ios:another").is_err());

    let screens = toolbox.viewport(session).screens();
    assert_eq!(screens.len(), 1);
    let phone = &screens[0];
    assert_eq!(phone.platform(), "ios");
    let pictures = phone.live().pictures();
    let number = || pictures.borrow().as_ref().map(|picture| picture.number);
    assert_eq!(number(), None, "nobody looks yet");
    phone.live().pace(Pace::Full);
    let wait_past = |known: Option<u64>| {
        let deadline = Instant::now() + Duration::from_secs(5);
        while number() == known {
            assert!(Instant::now() < deadline, "no picture came");
            std::thread::sleep(Duration::from_millis(10));
        }
    };
    wait_past(None);
    let first = number();
    for phase in [Phase::Down, Phase::Up] {
        let touch = Touch::one(phase, Place::new(0.5, 0.79));
        phone.live().hand().send(Act::Touch(touch));
    }
    wait_past(first);
    assert!(!matches!(heard.try_recv(), Some(BusRecv::Event(_))));

    for _ in 0..3 {
        toolbox.hand_over(SessionId::new(), DEMO_PHONE).unwrap();
    }
    assert!(toolbox.hand_over(SessionId::new(), DEMO_PHONE).is_err());
}
