use std::ffi::c_void;
use std::mem;

use objc2::ffi::objc_msgSend;
use objc2::rc::Retained;
use objc2::runtime::{AnyObject, Bool, Sel};
use objc2::sel;

type Pointer = *const c_void;

pub(super) fn answers(proxy: &AnyObject, selector: Sel) -> bool {
    type Ask = unsafe extern "C-unwind" fn(*const AnyObject, Sel, Sel) -> Bool;
    let ask: Ask = unsafe { mem::transmute(objc_msgSend as *const ()) };
    unsafe { ask(proxy, sel!(respondsToSelector:), selector) }.as_bool()
}

pub(super) unsafe fn object(proxy: &AnyObject, selector: Sel) -> Option<Retained<AnyObject>> {
    type Ask = unsafe extern "C-unwind" fn(*const AnyObject, Sel) -> *mut AnyObject;
    unsafe {
        let ask: Ask = mem::transmute(objc_msgSend as *const ());
        Retained::retain(ask(proxy, selector))
    }
}

pub(super) unsafe fn number(proxy: &AnyObject, selector: Sel) -> u32 {
    type Ask = unsafe extern "C-unwind" fn(*const AnyObject, Sel) -> u32;
    unsafe {
        let ask: Ask = mem::transmute(objc_msgSend as *const ());
        ask(proxy, selector)
    }
}

pub(super) unsafe fn tell(proxy: &AnyObject, selector: Sel, with: Pointer) {
    type Tell = unsafe extern "C-unwind" fn(*const AnyObject, Sel, Pointer);
    unsafe {
        let tell: Tell = mem::transmute(objc_msgSend as *const ());
        tell(proxy, selector, with);
    }
}

pub(super) unsafe fn tell_five(proxy: &AnyObject, selector: Sel, with: [Pointer; 5]) {
    type Tell = unsafe extern "C-unwind" fn(
        *const AnyObject,
        Sel,
        Pointer,
        Pointer,
        Pointer,
        Pointer,
        Pointer,
    );
    let [first, second, third, fourth, fifth] = with;
    unsafe {
        let tell: Tell = mem::transmute(objc_msgSend as *const ());
        tell(proxy, selector, first, second, third, fourth, fifth);
    }
}

pub(super) fn pointer<T: ?Sized>(to: &T) -> Pointer {
    std::ptr::from_ref(to).cast()
}
