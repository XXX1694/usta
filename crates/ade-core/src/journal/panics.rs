use std::backtrace::Backtrace;
use std::ffi::c_void;
use std::fmt::Write as _;
use std::mem::MaybeUninit;
use std::panic::{self, PanicHookInfo};
use std::{ptr, thread};

use super::entry::{place_in_the_code, said};
use crate::{time, veil};

const MOST_FRAMES: usize = 64;
const WITHOUT_A_NAME: &str = "__mh_execute_header";
const UNKNOWN: &str = "in words of its own, which stay out of the log";
const A_THREAD: &str = "a thread";
const OWN_THREADS: [&str; 3] = ["main", "usta", "tokio"];
const MACHINERY: [&str; 10] = [
    "__rustc::",
    "std::backtrace",
    "std::panicking",
    "core::panicking",
    "std::sys::backtrace",
    "std::panic::",
    "std::rt::",
    "rust_begin_unwind",
    "rust_panic",
    "ade_core::journal::",
];

pub(super) fn watch(tell: impl Fn(String) + Send + Sync + 'static) {
    let before = panic::take_hook();
    panic::set_hook(Box::new(move |info| {
        tell(told(info, &Backtrace::force_capture()));
        before(info);
    }));
}

fn told(info: &PanicHookInfo<'_>, stack: &Backtrace) -> String {
    let words = info.payload_as_str().and_then(veil::panicked);
    let place = info.location().map_or_else(String::new, |place| {
        let file = place_in_the_code(place.file());
        format!(" at {file}:{}:{}", place.line(), place.column())
    });
    let whole = format!(
        "PANIC in {}{place}: {}",
        named(thread::current().name()),
        words.as_deref().unwrap_or(UNKNOWN)
    );
    let mut told = said(time::now(), &whole);
    let _ = writeln!(
        told,
        "    from the start of the program: {}",
        offsets().join(" ")
    );
    for frame in frames(&stack.to_string()).into_iter().take(MOST_FRAMES) {
        let _ = writeln!(told, "    {frame}");
    }
    told
}

fn named(thread: Option<&str>) -> &str {
    let is_plain = |it: char| it.is_ascii_lowercase() || it.is_ascii_digit() || it == '-';
    let is_ours = |name: &&str| {
        OWN_THREADS.iter().any(|own| name.starts_with(own)) && name.chars().all(is_plain)
    };
    thread.filter(is_ours).unwrap_or(A_THREAD)
}

fn offsets() -> Vec<String> {
    let mut frames = [ptr::null_mut::<c_void>(); MOST_FRAMES];
    let room = i32::try_from(MOST_FRAMES).unwrap_or_default();
    let found = unsafe { libc::backtrace(frames.as_mut_ptr(), room) };
    let own = image_of(offsets as *const c_void);
    frames
        .iter()
        .take(usize::try_from(found).unwrap_or_default())
        .filter(|frame| image_of(**frame) == own)
        .filter_map(|frame| frame.addr().checked_sub(own?))
        .map(|offset| format!("{offset:#x}"))
        .collect()
}

fn image_of(address: *const c_void) -> Option<usize> {
    let mut known = MaybeUninit::<libc::Dl_info>::zeroed();
    let found = unsafe { libc::dladdr(address, known.as_mut_ptr()) };
    let known = unsafe { known.assume_init() };
    (found != 0).then(|| known.dli_fbase.addr())
}

fn frames(stack: &str) -> Vec<String> {
    let mut frames: Vec<String> = Vec::new();
    let mut is_machinery = false;
    for line in stack.lines().map(str::trim) {
        if let Some(place) = line.strip_prefix("at ") {
            if let (false, Some(last)) = (is_machinery, frames.last_mut()) {
                let _ = write!(last, " ({})", place_in_the_code(place));
            }
            continue;
        }
        let name = line.split_once(": ").map_or(line, |(_, name)| name);
        let plain = name.trim_start_matches('<');
        is_machinery =
            name == WITHOUT_A_NAME || MACHINERY.iter().any(|known| plain.starts_with(known));
        if !is_machinery {
            frames.push(name.to_owned());
        }
    }
    frames
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_stack_names_the_code_and_no_folder_of_the_builder() {
        let stack = "   0: std::backtrace::Backtrace::create\n\
             \x20            at /rustc/abc/library/std/src/backtrace.rs:331:13\n\
             \x20  1: ade_core::journal::panics::told\n\
             \x20  2: core::option::unwrap_failed\n\
             \x20            at /rustc/abc/library/core/src/option.rs:2072:5\n\
             \x20  3: ade_ui::cockpit::Cockpit::open\n\
             \x20            at /Users/anna/usta/crates/ade-ui/src/cockpit/mod.rs:10:5\n\
             \x20  4: gpui::app::App::update\n\
             \x20            at /Users/anna/.cargo/registry/src/index.crates.io-1/gpui-0.3.0/src/app.rs:9:1\n\
             \x20  5: __pthread_start";
        assert_eq!(
            frames(stack),
            [
                "core::option::unwrap_failed (rust/core/src/option.rs:2072:5)",
                "ade_ui::cockpit::Cockpit::open (ade-ui/src/cockpit/mod.rs:10:5)",
                "gpui::app::App::update (gpui-0.3.0/src/app.rs:9:1)",
                "__pthread_start",
            ]
        );
    }
}
