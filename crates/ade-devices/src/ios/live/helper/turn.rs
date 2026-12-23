use std::ptr;

use mach2::mach_port::mach_port_deallocate;
use mach2::message::{
    MACH_MSG_SUCCESS, MACH_MSG_TYPE_COPY_SEND, MACH_SEND_MSG, MACH_SEND_TIMEOUT, mach_msg,
    mach_msg_header_t,
};
use mach2::port::MACH_PORT_NULL;
use mach2::traps::mach_task_self;
use objc2::msg_send;
use objc2_foundation::{NSError, NSString};

use super::super::fault::Fault;
use super::simulator::Simulator;

const WORKSPACE: &str = "PurpleWorkspacePort";
const EVENT_ID: i32 = 0x7b;
const TURNED: u32 = 50;
const FROM_THE_HOST: u32 = 0x2_0000;
const KIND_WORD: usize = 0;
const SIZE_WORD: usize = 12;
const WAY_WORD: usize = 13;
const PATIENCE_MS: u32 = 1000;

#[repr(C)]
struct Event {
    header: mach_msg_header_t,
    words: [u32; 22],
}

pub(super) fn to(simulator: &Simulator, way: u32) -> Result<(), Fault> {
    if !(1..=4).contains(&way) {
        return Err(Fault::NotReady(format!("there is no orientation {way}")));
    }
    let service = NSString::from_str(WORKSPACE);
    let mut error: *mut NSError = ptr::null_mut();
    let port: u32 = unsafe { msg_send![&*simulator.device, lookup: &*service, error: &mut error] };
    if port == MACH_PORT_NULL {
        return Err(Fault::Missing(WORKSPACE.to_owned()));
    }
    let mut event = Event {
        header: mach_msg_header_t {
            msgh_bits: MACH_MSG_TYPE_COPY_SEND,
            msgh_size: size_of::<Event>() as u32,
            msgh_remote_port: port,
            msgh_local_port: MACH_PORT_NULL,
            msgh_voucher_port: MACH_PORT_NULL,
            msgh_id: EVENT_ID,
        },
        words: [0; 22],
    };
    event.words[KIND_WORD] = TURNED | FROM_THE_HOST;
    event.words[SIZE_WORD] = 4;
    event.words[WAY_WORD] = way;
    let sent = unsafe {
        mach_msg(
            &mut event.header,
            MACH_SEND_MSG | MACH_SEND_TIMEOUT,
            size_of::<Event>() as u32,
            0,
            MACH_PORT_NULL,
            PATIENCE_MS,
            MACH_PORT_NULL,
        )
    };
    unsafe { mach_port_deallocate(mach_task_self(), port) };
    if sent == MACH_MSG_SUCCESS {
        Ok(())
    } else {
        Err(Fault::Mach("the turn", sent))
    }
}
