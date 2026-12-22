#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::sync::Arc;
use std::time::{Duration, Instant};

use ade_core::{BusRecv, EventBus, SessionId};
use ade_devices::DEMO_PHONE;
use ade_mcp::{DemoMachine, Toolbox};

#[test]
fn the_demo_phone_reaches_the_preview_like_any_device_and_says_nothing_in_the_chat() {
    let home = tempfile::tempdir().unwrap();
    let bus = EventBus::new(64);
    let mut heard = bus.subscribe();
    let toolbox = Toolbox::on(bus.clone(), home.path(), Arc::new(DemoMachine));
    let session = SessionId::new();
    toolbox.hand_over(session, DEMO_PHONE).unwrap();
    toolbox.hand_over(session, DEMO_PHONE).unwrap();
    assert!(toolbox.hand_over(session, "ios:another").is_err());

    let screens = toolbox.viewport(session).screens();
    assert_eq!(screens.len(), 1);
    let phone = &screens[0];
    assert_eq!(phone.platform(), "ios");
    assert!(phone.frames().latest().is_none(), "nobody looks yet");
    phone.watch(true);
    let deadline = Instant::now() + Duration::from_secs(5);
    while phone.frames().latest().is_none() {
        assert!(Instant::now() < deadline, "no picture came");
        std::thread::sleep(Duration::from_millis(10));
    }
    let first = phone.frames().latest().unwrap();
    phone.touch((0.5, 0.79)).unwrap();
    assert_ne!(phone.frames().latest().unwrap(), first);
    assert!(!matches!(heard.try_recv(), Some(BusRecv::Event(_))));

    for _ in 0..3 {
        toolbox.hand_over(SessionId::new(), DEMO_PHONE).unwrap();
    }
    assert!(toolbox.hand_over(SessionId::new(), DEMO_PHONE).is_err());
}
