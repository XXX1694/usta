use std::cell::Cell;
use std::rc::Rc;
use std::time::Duration;

use gpui_kit::{App, Window};

const PRESENTED_FRAME_WAIT: Duration = Duration::from_secs(2);
const FIRST_FRAME_DEADLINE: Duration = Duration::from_secs(30);

pub fn arm(window: &mut Window, cx: &mut App) {
    let passed = Rc::new(Cell::new(false));
    window.on_next_frame({
        let passed = passed.clone();
        move |window, _| {
            window.refresh();
            window.on_next_frame(move |_, cx| pass(&passed, "presented", cx));
        }
    });
    let handle = window.window_handle();
    let hidden = cx.background_executor().timer(PRESENTED_FRAME_WAIT);
    cx.spawn(async move |cx| {
        hidden.await;
        let drawn = handle.update(cx, |_, window, cx| {
            window.draw(cx).clear(cx);
            pass(
                &passed,
                "drawn without presenting, the window is not visible",
                cx,
            );
        });
        if let Err(error) = drawn {
            eprintln!("SMOKE_FAILED: {error:#}");
            std::process::exit(1);
        }
    })
    .detach();
    let deadline = cx.background_executor().timer(FIRST_FRAME_DEADLINE);
    cx.spawn(async move |_| {
        deadline.await;
        eprintln!("SMOKE_TIMEOUT: no frame within {FIRST_FRAME_DEADLINE:?}");
        std::process::exit(1);
    })
    .detach();
}

fn pass(passed: &Cell<bool>, how: &str, cx: &mut App) {
    if passed.replace(true) {
        return;
    }
    println!("SMOKE_OK");
    eprintln!("smoke: first frame {how}");
    cx.quit();
}
