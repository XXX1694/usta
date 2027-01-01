use gpui_kit::{App, AsyncWindowContext, Window};

use super::laid::Sheet;
use super::{large, raster};

pub(crate) fn open(sheet: &Sheet, window: &mut Window, cx: &mut App) {
    match raster::drawn_before(sheet, cx) {
        Some(true) => large::show(sheet, window, cx),
        Some(false) => {}
        None => {
            let Some(tried) = raster::painted(sheet, 1.0, cx) else {
                return;
            };
            let sheet = sheet.clone();
            let shows = async move |cx: &mut AsyncWindowContext| {
                if tried.await.is_ok() {
                    let _ = cx.update(|window, cx| large::show(&sheet, window, cx));
                }
            };
            window.spawn(cx, shows).detach();
        }
    }
}
