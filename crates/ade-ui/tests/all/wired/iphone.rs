use std::fs;

use ade_core::Surface;
use ade_devices::phones::{Roll, Way};
use ade_ui::ids;
use gpui_kit::test::TestWindowExt;
use gpui_kit::{TestAppContext, VisualTestContext};

use super::desk::{Desk, FLUTTER, IPHONE, OTHER_IPHONE, desk, roll};
use crate::support::settings::click;
use crate::support::{frame, wait_until};

const LISTED: &str = r#"{"result":{"devices":[{"identifier":"one",
    "connectionProperties":{"pairingState":"paired","transportType":"TRANSPORT",
        "tunnelState":"connected"},
    "deviceProperties":{"name":"Test phone","osVersionNumber":"18.2",
        "developerModeStatus":"enabled","ddiServicesAvailable":true},
    "hardwareProperties":{"udid":"00008120-000A1C2E3F40001E","deviceType":"iPhone",
        "marketingName":"iPhone 15"}}]}}"#;

fn plugs_in(desk: &Desk, transport: &str) {
    let listed = LISTED.replace("TRANSPORT", transport);
    fs::write(desk.home.path().join("iphones"), listed).unwrap();
}

fn records_a_picture(desk: &Desk) {
    let (width, height): (u32, u32) = (90, 195);
    let length = width * 4 * height;
    let head = [1, width, height, width * 4, length];
    let mut bytes: Vec<u8> = head.into_iter().flat_map(u32::to_le_bytes).collect();
    bytes.resize(bytes.len() + length as usize, 120);
    fs::write(desk.home.path().join("shot"), bytes).unwrap();
}

fn stands(id: &'static str, cx: &mut VisualTestContext) -> bool {
    frame(cx);
    cx.update(|window, _| window.try_find(id).is_some())
}

fn over_wifi() -> Roll {
    let mut roll = roll();
    roll.phones[4].way = Way::Wifi;
    roll
}

#[gpui_kit::test]
fn a_chosen_iphone_stands_live_and_a_press_keeps_a_picture(cx: &mut TestAppContext) {
    let (desk, cx) = desk(FLUTTER, cx);
    plugs_in(&desk, "wired");
    records_a_picture(&desk);
    desk.shows(Surface::IosSim, cx);
    assert!(!stands(ids::PREVIEW_STILL, cx));
    click(ids::phone_choice(IPHONE), cx);
    wait_until(cx, "the screen of the iPhone", |cx| {
        stands(ids::PREVIEW_FRAME, cx)
    });
    assert!(
        !stands(ids::PREVIEW_POINT, cx),
        "its elements cannot be read"
    );
    click(ids::PREVIEW_STILL, cx);
    let captures = desk.home.path().join("captures");
    let captures = captures.join(desk.session.to_string());
    wait_until(cx, "the picture on the disk", |_| {
        fs::read_dir(&captures).is_ok_and(|kept| kept.count() == 1)
    });
    let kept = fs::read_dir(&captures).unwrap().next().unwrap().unwrap();
    let kept = kept.file_name().to_string_lossy().into_owned();
    assert!(kept.ends_with("-still.png"), "{kept}");
    desk.chooses(None, cx);
    wait_until(cx, "the iPhone to be let go", |cx| {
        !stands(ids::PREVIEW_FRAME, cx)
    });
    assert!(!stands(ids::PREVIEW_STILL, cx));
}

#[gpui_kit::test]
fn an_iphone_over_wifi_says_why_and_comes_with_the_cable(cx: &mut TestAppContext) {
    let (desk, cx) = desk(FLUTTER, cx);
    plugs_in(&desk, "localNetwork");
    records_a_picture(&desk);
    desk.cockpit
        .update(cx, |cockpit, cx| cockpit.use_phones(over_wifi(), cx));
    desk.shows(Surface::IosSim, cx);
    desk.chooses(Some((IPHONE, "Test phone")), cx);
    wait_until(cx, "the reason", |cx| stands(ids::PREVIEW_NO_PICTURE, cx));
    let why = desk.cockpit.read_with(cx, |cockpit, _| {
        cockpit.why_no_picture(desk.session).map(str::to_owned)
    });
    assert!(why.is_some_and(|why| why.contains("only over a cable")));
    desk.runs(cx);
    wait_until(cx, "the run without a picture", |cx| {
        desk.printed(cx).contains("still here")
    });

    plugs_in(&desk, "wired");
    desk.cockpit
        .update(cx, |cockpit, cx| cockpit.use_phones(roll(), cx));
    wait_until(cx, "the screen of the iPhone", |cx| {
        stands(ids::PREVIEW_FRAME, cx)
    });
}

#[gpui_kit::test]
fn the_iphone_chosen_last_comes_when_the_first_was_still_on_its_way(cx: &mut TestAppContext) {
    let (desk, cx) = desk(FLUTTER, cx);
    let (first, second) = ("00008120-000A1C2E3F40001E", "00008120-000B2D3F4A51002F");
    let one = LISTED.replace("TRANSPORT", "wired");
    let device = one.split_once("[").unwrap().1.rsplit_once("]").unwrap().0;
    let other = device
        .replace(first, second)
        .replace("Test phone", "Another");
    let other = other.replace("\"one\"", "\"two\"");
    let both = format!("{{\"result\":{{\"devices\":[{device},{other}]}}}}");
    fs::write(desk.home.path().join("iphones"), both).unwrap();
    records_a_picture(&desk);
    let mut phones = roll();
    let mut another = phones.phones[4].clone();
    another.serial = second.to_owned();
    another.name = "Another".to_owned();
    phones.phones.push(another);
    desk.cockpit
        .update(cx, |cockpit, cx| cockpit.use_phones(phones, cx));
    desk.shows(Surface::IosSim, cx);
    cx.update(|window, cx| {
        desk.cockpit.update(cx, |cockpit, cx| {
            for (device, name) in [(IPHONE, "Test phone"), (OTHER_IPHONE, "Another")] {
                let device = Some((device.to_owned(), name.to_owned()));
                cockpit.choose_device(desk.session, device, window, cx);
            }
        });
    });
    wait_until(cx, "the screen of the second iPhone", |cx| {
        stands(ids::PREVIEW_FRAME, cx)
    });
}
