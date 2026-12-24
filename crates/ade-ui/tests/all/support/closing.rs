use std::time::Duration;

use gpui_kit::VisualTestContext;

const LONGER_THAN_ANY_TEST: Duration = Duration::from_secs(10 * 365 * 24 * 60 * 60);

struct Kept(*mut VisualTestContext);

impl Drop for Kept {
    fn drop(&mut self) {
        drop(unsafe { Box::from_raw(self.0) });
    }
}

pub fn closes_with_the_test(cx: &mut VisualTestContext) {
    let kept = Kept(cx);
    let end = cx.executor().timer(LONGER_THAN_ANY_TEST);
    cx.spawn(async move |_| {
        end.await;
        drop(kept);
    })
    .detach();
}
