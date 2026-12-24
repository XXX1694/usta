use std::path::Path;

use anyhow::{Context as _, Result};
use gpui_kit::Window;
use objc2::rc::Retained;
use objc2::runtime::{AnyObject, Bool, NSObject};
use objc2::{AnyThread, DefinedClass, define_class, msg_send};
use objc2_app_kit::NSPasteboard;
use objc2_foundation::{NSData, NSPoint, NSString};
use raw_window_handle::{HasWindowHandle, RawWindowHandle};

const REFUSED: usize = 0;

struct Held {
    board: Retained<NSPasteboard>,
    place: NSPoint,
}

define_class!(
    #[unsafe(super(NSObject))]
    #[ivars = Held]
    struct Carried;

    impl Carried {
        #[unsafe(method_id(draggingPasteboard))]
        fn board(&self) -> Retained<NSPasteboard> {
            self.ivars().board.clone()
        }

        #[unsafe(method(draggingLocation))]
        fn place(&self) -> NSPoint {
            self.ivars().place
        }

        #[unsafe(method(draggingSource))]
        fn source(&self) -> *mut AnyObject {
            std::ptr::null_mut()
        }
    }
);

pub struct Gift {
    window: Retained<AnyObject>,
    carried: Retained<Carried>,
}

impl Gift {
    pub fn new(window: &Window, (x, y): (f32, f32), kind: &str, file: &Path) -> Result<Self> {
        let handle = HasWindowHandle::window_handle(window)
            .map_err(|error| anyhow::anyhow!("no native window: {error}"))?;
        let RawWindowHandle::AppKit(handle) = handle.as_raw() else {
            anyhow::bail!("the window is not of AppKit");
        };
        let view = handle.ns_view.cast::<AnyObject>();
        let native: Option<Retained<AnyObject>> = unsafe { msg_send![view.as_ref(), window] };
        let bytes = std::fs::read(file).with_context(|| format!("reading {}", file.display()))?;
        let board = NSPasteboard::pasteboardWithUniqueName();
        board.clearContents();
        board.setData_forType(Some(&NSData::with_bytes(&bytes)), &NSString::from_str(kind));
        let height = f32::from(window.viewport_size().height);
        let place = NSPoint::new(f64::from(x), f64::from(height - y));
        let carried = Carried::alloc().set_ivars(Held { board, place });
        Ok(Self {
            window: native.context("the view stands in no window")?,
            carried: unsafe { msg_send![super(carried), init] },
        })
    }

    pub fn comes(&self) -> bool {
        let (window, carried) = (&*self.window, &*self.carried);
        let entered: usize = unsafe { msg_send![window, draggingEntered: carried] };
        let moved: usize = unsafe { msg_send![window, draggingUpdated: carried] };
        entered != REFUSED && moved != REFUSED
    }

    pub fn drops(&self) -> bool {
        let (window, carried) = (&*self.window, &*self.carried);
        let taken: Bool = unsafe { msg_send![window, performDragOperation: carried] };
        let () = unsafe { msg_send![window, concludeDragOperation: carried] };
        taken.as_bool()
    }
}
