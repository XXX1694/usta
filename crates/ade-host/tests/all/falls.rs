use std::time::Duration;

use ade_bridge::Falls;
use ade_core::WindowId;
use ade_host::wire::ToWindow;

use crate::house::House;
use crate::window::Window;

async fn falls(window: &mut Window) -> Falls {
    loop {
        if let ToWindow::Falls(falls) = window.hears().await {
            return falls;
        }
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn what_happened_to_the_socket_without_a_window_is_told_to_the_next_one() {
    let house = House::keeping(tempfile::tempdir().unwrap()).await;
    let socket = house.place.bridge();
    let mut before = house.lets_in(WindowId::new()).await;
    assert!(!falls(&mut before).await.is_misled());
    drop(before);
    tokio::time::sleep(Duration::from_millis(300)).await;

    std::fs::remove_file(&socket).unwrap();
    while !socket.exists() {
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
    tokio::time::sleep(Duration::from_secs(3)).await;

    let mut next = house.lets_in(WindowId::new()).await;
    assert!(falls(&mut next).await.is_misled(), "nobody was told yet");
    assert!(!falls(&mut next).await.is_misled(), "it is over");
    let mut last = house.lets_in(WindowId::new()).await;
    assert!(!falls(&mut last).await.is_misled(), "once is enough");
}
