use std::ffi::{CString, c_char};
use std::mem;

use mach2::bootstrap::bootstrap_port;
use mach2::kern_return::KERN_SUCCESS;
use mach2::mach_port::{mach_port_deallocate, mach_port_mod_refs};
use mach2::message::{
    MACH_MSG_SUCCESS, MACH_MSG_TYPE_COPY_SEND, MACH_MSGH_BITS_COMPLEX, MACH_RCV_MSG,
    MACH_RCV_TIMEOUT, MACH_SEND_MSG, MACH_SEND_TIMEOUT, mach_msg, mach_msg_body_t,
    mach_msg_destroy, mach_msg_header_t, mach_msg_port_descriptor_t,
};
use mach2::port::{MACH_PORT_NULL, MACH_PORT_RIGHT_RECEIVE, mach_port_t};
use mach2::traps::mach_task_self;
use objc2_core_foundation::CFRetained;
use objc2_io_surface::IOSurfaceRef;

use super::fault::Fault;

unsafe extern "C" {
    fn bootstrap_check_in(
        bootstrap: mach_port_t,
        name: *const c_char,
        port: *mut mach_port_t,
    ) -> i32;
    fn bootstrap_look_up(
        bootstrap: mach_port_t,
        name: *const c_char,
        port: *mut mach_port_t,
    ) -> i32;
}

const WITH_THE_SENDER: i32 = 3 << 24;
const TRAILER_WORDS: usize = 32;
const PROCESS_WORD: usize = 10;
const SEND_PATIENCE_MS: u32 = 1000;

#[repr(C)]
struct Parcel {
    header: mach_msg_header_t,
    body: mach_msg_body_t,
    port: mach_msg_port_descriptor_t,
}

#[repr(C)]
struct Received {
    parcel: Parcel,
    trailer: [u32; TRAILER_WORDS],
}

pub(super) struct Inbox {
    port: mach_port_t,
}

pub(super) struct Outbox {
    port: mach_port_t,
}

impl Inbox {
    pub(super) fn open(name: &str) -> Result<Self, Fault> {
        let name = spelled(name)?;
        let mut port = MACH_PORT_NULL;
        let done = unsafe { bootstrap_check_in(bootstrap_port, name.as_ptr(), &mut port) };
        allowed("a port for the screen", done)?;
        Ok(Self { port })
    }

    pub(super) fn surface_from(
        &self,
        sender: u32,
        patience_ms: u32,
    ) -> Result<CFRetained<IOSurfaceRef>, Fault> {
        loop {
            let mut received = self.next(patience_ms)?;
            if received.trailer[PROCESS_WORD] != sender || !received.holds_a_port() {
                unsafe { mach_msg_destroy(&mut received.parcel.header) };
                continue;
            }
            let port = received.parcel.port.name;
            let surface = IOSurfaceRef::lookup_from_mach_port(port);
            unsafe { mach_port_deallocate(mach_task_self(), port) };
            return surface.ok_or_else(|| Fault::Broken("the port holds no surface".to_owned()));
        }
    }

    fn next(&self, patience_ms: u32) -> Result<Received, Fault> {
        let mut received: Received = unsafe { mem::zeroed() };
        let got = unsafe {
            mach_msg(
                &mut received.parcel.header,
                MACH_RCV_MSG | MACH_RCV_TIMEOUT | WITH_THE_SENDER,
                0,
                size_of::<Received>() as u32,
                self.port,
                patience_ms,
                MACH_PORT_NULL,
            )
        };
        if got == MACH_MSG_SUCCESS {
            Ok(received)
        } else {
            Err(Fault::Mach("the surface", got))
        }
    }
}

impl Drop for Inbox {
    fn drop(&mut self) {
        unsafe { mach_port_mod_refs(mach_task_self(), self.port, MACH_PORT_RIGHT_RECEIVE, -1) };
    }
}

impl Received {
    fn holds_a_port(&self) -> bool {
        self.parcel.header.msgh_bits & MACH_MSGH_BITS_COMPLEX != 0
            && self.parcel.header.msgh_size as usize == size_of::<Parcel>()
            && self.parcel.body.msgh_descriptor_count == 1
    }
}

impl Outbox {
    pub(super) fn find(name: &str) -> Result<Self, Fault> {
        let name = spelled(name)?;
        let mut port = MACH_PORT_NULL;
        let done = unsafe { bootstrap_look_up(bootstrap_port, name.as_ptr(), &mut port) };
        allowed("the port of the window", done)?;
        Ok(Self { port })
    }

    pub(super) fn send(&self, surface: &IOSurfaceRef) -> Result<(), Fault> {
        let held = surface.create_mach_port();
        let mut parcel: Parcel = unsafe { mem::zeroed() };
        parcel.header.msgh_bits = MACH_MSG_TYPE_COPY_SEND | MACH_MSGH_BITS_COMPLEX;
        parcel.header.msgh_size = size_of::<Parcel>() as u32;
        parcel.header.msgh_remote_port = self.port;
        parcel.body.msgh_descriptor_count = 1;
        parcel.port = mach_msg_port_descriptor_t::new(held, MACH_MSG_TYPE_COPY_SEND);
        let sent = unsafe {
            mach_msg(
                &mut parcel.header,
                MACH_SEND_MSG | MACH_SEND_TIMEOUT,
                size_of::<Parcel>() as u32,
                0,
                MACH_PORT_NULL,
                SEND_PATIENCE_MS,
                MACH_PORT_NULL,
            )
        };
        unsafe { mach_port_deallocate(mach_task_self(), held) };
        allowed("to hand the surface over", sent)
    }
}

fn spelled(name: &str) -> Result<CString, Fault> {
    CString::new(name).map_err(|_| Fault::Broken("a port name with a gap in it".to_owned()))
}

fn allowed(what: &'static str, code: i32) -> Result<(), Fault> {
    if code == KERN_SUCCESS {
        Ok(())
    } else {
        Err(Fault::Mach(what, code))
    }
}

#[cfg(test)]
mod tests {
    use super::super::canvas::Canvas;
    use super::*;

    #[test]
    fn a_surface_goes_through_a_port_and_stays_the_same_memory() -> Result<(), Fault> {
        let name = format!("dev.usta.test.port.{}", std::process::id());
        let inbox = Inbox::open(&name)?;
        let canvas = Canvas::blank((6, 4))?;
        Outbox::find(&name)?.send(&canvas.share())?;

        let arrived = inbox.surface_from(std::process::id(), 1000)?;

        assert_eq!(arrived.id(), canvas.share().id());
        assert_eq!((arrived.width(), arrived.height()), (6, 4));
        assert!(matches!(
            inbox.surface_from(std::process::id(), 10),
            Err(Fault::Mach(..))
        ));
        Ok(())
    }

    #[test]
    fn a_surface_of_a_stranger_is_not_taken() -> Result<(), Fault> {
        let name = format!("dev.usta.test.stranger.{}", std::process::id());
        let inbox = Inbox::open(&name)?;
        let canvas = Canvas::blank((6, 4))?;
        Outbox::find(&name)?.send(&canvas.share())?;
        assert!(inbox.surface_from(std::process::id() + 1, 30).is_err());
        drop(inbox);
        assert!(Outbox::find(&name).is_err(), "the port is still there");
        Ok(())
    }
}
