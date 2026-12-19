#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use ade_core::SessionId;
use serde_json::json;

use support::desk;

#[tokio::test]
async fn a_large_screenshot_is_scaled_down_before_it_goes_to_the_agent() {
    use std::io::Cursor;

    use base64::Engine as _;
    use image::{ImageFormat, ImageReader, RgbaImage};

    let desk = desk();
    let phone = RgbaImage::from_pixel(1344, 2992, image::Rgba([12, 80, 160, 255]));
    let mut encoded = Cursor::new(Vec::new());
    phone.write_to(&mut encoded, ImageFormat::Png).unwrap();
    *desk.notes.shot.lock().unwrap() = Some(encoded.into_inner());
    desk.call("device_start", json!({})).await;
    desk.call("verify_begin", json!({ "name": "sign in" }))
        .await;
    desk.call("verify_check", json!({ "name": "title", "passed": false }))
        .await;

    let capture = desk
        .call("device_screenshot", json!({ "reason": "failure_capture" }))
        .await;

    assert!(!capture.failed, "{}", capture.text);
    assert!(capture.text.contains("scaled down"), "{}", capture.text);
    let bytes = base64::engine::general_purpose::STANDARD
        .decode(capture.picture.unwrap().data)
        .unwrap();
    let size = ImageReader::with_format(Cursor::new(&bytes), ImageFormat::Png)
        .into_dimensions()
        .unwrap();
    assert_eq!(size, (704, 1568));
    let folder = desk
        .home
        .path()
        .join("captures")
        .join(desk.session.to_string());
    let kept = std::fs::read_dir(folder).unwrap().next().unwrap().unwrap();
    assert_eq!(std::fs::read(kept.path()).unwrap(), bytes);
}

#[tokio::test]
async fn only_a_few_devices_run_at_once() {
    let desk = desk();
    let sessions: Vec<SessionId> = (0..5).map(|_| SessionId::new()).collect();
    let start = |session: SessionId| desk.toolbox.call(session, "device_start", json!({}));
    for session in &sessions[..4] {
        assert!(!start(*session).await.failed);
    }
    assert!(!start(sessions[0]).await.failed);

    let refused = start(sessions[4]).await;
    assert!(refused.failed);
    assert!(
        refused.text.contains("Four devices are already started"),
        "{}",
        refused.text
    );

    let broken = desk
        .toolbox
        .call(sessions[4], "device_start", json!({ "device": "ios:1" }));
    assert!(broken.await.text.contains("Four devices"));
    desk.toolbox
        .call(sessions[1], "device_stop", json!({}))
        .await;
    let missing = desk
        .toolbox
        .call(sessions[4], "device_start", json!({ "device": "ios:1" }));
    assert!(missing.await.text.contains("axe is not installed"));
    assert!(!start(sessions[4]).await.failed);
    desk.toolbox.close(sessions[2]);
    assert!(!start(sessions[1]).await.failed);
    assert!(start(sessions[2]).await.failed);
}
