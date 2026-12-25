use ade_core::TerminalId;
use ade_host::wire::{ToHost, ToWindow, WireError};
use ade_host::{Frame, LONGEST};
use serde_json::json;

use crate::window::{Room, Window};

#[tokio::test]
async fn a_frame_too_long_is_not_read_and_not_written() {
    let mut head = u32::try_from(LONGEST + 1).unwrap().to_be_bytes().to_vec();
    head.push(5);
    assert!(Frame::read(&mut head.as_slice()).await.is_err());
    let frame = Frame::new(5, &[&vec![0; LONGEST + 1]]);
    assert!(frame.bytes().is_err());
    assert!(Frame::read(&mut [].as_slice()).await.unwrap().is_none());
    assert!(
        Frame::read(&mut [0, 0, 0, 9, 1, 2].as_slice())
            .await
            .is_err()
    );
}

#[test]
fn the_first_words_never_change() {
    let hello = json!({ "protocol": { "major": 1, "minor": 0 }, "build": "0.6.0", "mood": 1 });
    let hello = Frame::new(1, &[&serde_json::to_vec(&hello).unwrap()]);
    let Ok(Some(ToHost::Hello(read))) = ToHost::read(&hello) else {
        panic!("a hello is always read");
    };
    assert_eq!((read.build.as_str(), read.protocol.major), ("0.6.0", 1));

    let challenge = Frame::new(64, &[b"{\"number\":\"7f\"}"]);
    let Ok(Some(ToWindow::Challenge(read))) = ToWindow::read(&challenge) else {
        panic!("a number is always read");
    };
    assert_eq!(read.number, "7f");
    let hello = json!({ "protocol": { "major": 1, "minor": 0 }, "build": "x", "number": "7f" });
    let hello = Frame::new(1, &[&serde_json::to_vec(&hello).unwrap()]);
    assert!(matches!(ToHost::read(&hello), Ok(Some(ToHost::Hello(it))) if it.number == "7f"));

    let terminal = TerminalId::from_u128(7);
    let mut body = 7_u128.to_be_bytes().to_vec();
    body.extend_from_slice(b"ls\r");
    let input = ToHost::Input(terminal, b"ls\r".to_vec());
    assert_eq!(input.frame().unwrap(), Frame::new(5, &[&body]));

    let mut body = 7_u128.to_be_bytes().to_vec();
    body.extend_from_slice(&9_u64.to_be_bytes());
    body.extend_from_slice(b"hi");
    let output = ToWindow::Output(terminal, 9, b"hi".to_vec());
    assert_eq!(output.frame().unwrap(), Frame::new(67, &[&body]));
    assert_eq!(
        ToWindow::read(&Frame::new(67, &[&body])).unwrap(),
        Some(output)
    );

    let stop = Frame::new(10, &[b"\"now\""]);
    assert!(matches!(ToHost::read(&stop), Ok(Some(ToHost::Stop(_)))));
    assert!(matches!(
        ToHost::read(&Frame::new(5, &[b"short"])),
        Err(WireError::Short(5))
    ));
}

#[tokio::test]
async fn a_word_of_a_newer_window_is_passed_over_and_a_broken_one_is_refused() {
    let room = Room::new();
    let mut window = Window::opens(&room).await;
    window.sends(&Frame::new(200, &[b"what is this"])).await;
    window.sends(&Frame::new(2, &[b"{\"terminal\": 4}"])).await;
    assert!(matches!(window.hears().await, ToWindow::Refused(_)));
    window.says(ToHost::Attach(TerminalId::new())).await;
    let ToWindow::Refused(refusal) = window.hears().await else {
        panic!("nobody has this terminal");
    };
    assert!(refusal.terminal.is_some() && refusal.why.contains("not here"));
    let mut screen = window.runs("echo still here").await;
    window.until(&mut screen, "still here").await;
}
