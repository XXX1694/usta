use std::ffi::CStr;

use block2::ManualBlockEncoding;
use objc2::runtime::AnyObject;
use objc2_foundation::NSDictionary;
use objc2_io_surface::IOSurface;

pub(super) struct Framed;
pub(super) struct Surfaced;
pub(super) struct Described;
pub(super) struct Notified;

unsafe impl ManualBlockEncoding for Framed {
    type Arguments = ();
    type Return = ();
    const ENCODING_CSTR: &'static CStr = c"v8@?0";
}

unsafe impl ManualBlockEncoding for Surfaced {
    type Arguments = (*mut IOSurface, *mut IOSurface);
    type Return = ();
    const ENCODING_CSTR: &'static CStr = cr#"v24@?0@"IOSurface"8@"IOSurface"16"#;
}

unsafe impl ManualBlockEncoding for Described {
    type Arguments = (*mut AnyObject,);
    type Return = ();
    const ENCODING_CSTR: &'static CStr = cr#"v16@?0@"<SimScreenProperties>"8"#;
}

unsafe impl ManualBlockEncoding for Notified {
    type Arguments = (*mut NSDictionary,);
    type Return = ();
    const ENCODING_CSTR: &'static CStr = cr#"v16@?0@"NSDictionary"8"#;
}
