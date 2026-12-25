use std::ffi::c_int;
use std::fs::{File, OpenOptions};
use std::io;
use std::mem::zeroed;
use std::os::fd::{AsRawFd as _, IntoRawFd as _};
use std::ptr;
use std::sync::atomic::{AtomicBool, AtomicI32, Ordering};
use std::sync::{Arc, OnceLock};

use super::desk::Count;
use super::tail::{TAIL, put};

const DEADLY: [c_int; 6] = [
    libc::SIGSEGV,
    libc::SIGBUS,
    libc::SIGILL,
    libc::SIGABRT,
    libc::SIGFPE,
    libc::SIGTRAP,
];
const NOWHERE: c_int = -1;
const LOOKS: u32 = 300;
const LOOKS_AT_THE_FIRST: u32 = 2_000;
const WORDS: &[u8] = b"Usta was ended by signal ";

static A_MILLISECOND: libc::timespec = libc::timespec {
    tv_sec: 0,
    tv_nsec: 1_000_000,
};
static PLACE: AtomicI32 = AtomicI32::new(NOWHERE);
static NOTHING: OnceLock<File> = OnceLock::new();
static IS_HEARD: AtomicBool = AtomicBool::new(false);
static IS_TOLD: AtomicBool = AtomicBool::new(false);
static COUNT: OnceLock<Arc<Count>> = OnceLock::new();

pub(super) fn go_to(file: &File) {
    let place = PLACE.load(Ordering::SeqCst);
    if place != NOWHERE {
        unsafe {
            libc::dup2(file.as_raw_fd(), place);
            libc::fcntl(place, libc::F_SETFD, libc::FD_CLOEXEC);
        }
    }
}

pub(super) fn go_nowhere() {
    if let Some(nothing) = NOTHING.get() {
        go_to(nothing);
    }
}

pub(super) fn listen(count: Arc<Count>) -> io::Result<()> {
    let nothing = OpenOptions::new().write(true).open("/dev/null")?;
    let place = nothing.try_clone()?;
    if NOTHING.set(nothing).is_err() || COUNT.set(count).is_err() {
        return Err(io::ErrorKind::AlreadyExists.into());
    }
    PLACE.store(place.into_raw_fd(), Ordering::SeqCst);
    let heard: extern "C" fn(c_int) = heard;
    for signal in DEADLY {
        answer(signal, heard as libc::sighandler_t);
    }
    Ok(())
}

fn answer(signal: c_int, by: libc::sighandler_t) {
    unsafe {
        let mut action: libc::sigaction = zeroed();
        action.sa_sigaction = by;
        action.sa_flags = libc::SA_ONSTACK;
        libc::sigemptyset(&raw mut action.sa_mask);
        libc::sigaction(signal, &raw const action, ptr::null_mut());
    }
}

extern "C" fn heard(signal: c_int) {
    if IS_HEARD.swap(true, Ordering::SeqCst) {
        looks_until(LOOKS_AT_THE_FIRST, || IS_TOLD.load(Ordering::SeqCst));
    } else {
        looks_until(LOOKS, || COUNT.get().is_none_or(|count| count.is_even()));
        TAIL.close();
        tell(signal);
        IS_TOLD.store(true, Ordering::SeqCst);
    }
    answer(signal, libc::SIG_DFL);
    unsafe { libc::raise(signal) };
}

fn looks_until(most: u32, is_over: impl Fn() -> bool) {
    for _ in 0..most {
        if is_over() {
            return;
        }
        unsafe { libc::nanosleep(&raw const A_MILLISECOND, ptr::null_mut()) };
    }
}

pub(super) fn tell_what_waits() {
    let place = PLACE.load(Ordering::SeqCst);
    let waiting = COUNT.get().map_or(0, |count| count.waiting());
    if place != NOWHERE && waiting > 0 {
        TAIL.tell(place, waiting);
    }
}

fn tell(signal: c_int) {
    tell_what_waits();
    let place = PLACE.load(Ordering::SeqCst);
    if place == NOWHERE {
        return;
    }
    let digit = |value: c_int| b'0' + u8::try_from(value % 10).unwrap_or_default();
    let number = [digit(signal / 10), digit(signal), b'\n'];
    let number = &number[usize::from(signal < 10)..];
    for words in [WORDS, number] {
        put(place, words);
    }
}
