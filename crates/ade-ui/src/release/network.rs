#[cfg(target_os = "macos")]
pub(super) use native::is_free;

#[cfg(not(target_os = "macos"))]
pub(super) fn is_free() -> bool {
    true
}

#[cfg(target_os = "macos")]
mod native {
    use std::ffi::{CStr, c_char, c_int, c_void};
    use std::ptr;
    use std::sync::Once;
    use std::sync::atomic::{AtomicU8, Ordering};
    use std::thread;
    use std::time::{Duration, Instant};

    use block2::{Block, RcBlock};

    const UNHEARD: u8 = 0;
    const FREE: u8 = 1;
    const DEAR: u8 = 2;
    const HAS_A_WAY: c_int = 1;
    const QUEUE: &CStr = c"dev.usta.network";
    const PATIENCE: Duration = Duration::from_secs(3);
    const LOOKS_EVERY: Duration = Duration::from_millis(20);

    static WATCHED: Once = Once::new();
    static WORD: AtomicU8 = AtomicU8::new(UNHEARD);

    type Heard = Block<dyn Fn(*mut c_void)>;

    #[link(name = "Network", kind = "framework")]
    unsafe extern "C" {
        fn nw_path_monitor_create() -> *mut c_void;
        fn nw_path_monitor_set_queue(monitor: *mut c_void, queue: *mut c_void);
        fn nw_path_monitor_set_update_handler(monitor: *mut c_void, heard: &Heard);
        fn nw_path_monitor_start(monitor: *mut c_void);
        fn nw_path_get_status(path: *mut c_void) -> c_int;
        fn nw_path_is_expensive(path: *mut c_void) -> bool;
        fn nw_path_is_constrained(path: *mut c_void) -> bool;
    }

    unsafe extern "C" {
        fn dispatch_queue_create(label: *const c_char, kind: *mut c_void) -> *mut c_void;
    }

    fn watches() {
        let heard = RcBlock::new(|path: *mut c_void| {
            let (has_a_way, is_dear) = unsafe {
                (
                    nw_path_get_status(path) == HAS_A_WAY,
                    nw_path_is_expensive(path) || nw_path_is_constrained(path),
                )
            };
            let word = if has_a_way && !is_dear { FREE } else { DEAR };
            WORD.store(word, Ordering::Relaxed);
        });
        unsafe {
            let monitor = nw_path_monitor_create();
            let queue = dispatch_queue_create(QUEUE.as_ptr(), ptr::null_mut());
            if monitor.is_null() || queue.is_null() {
                return;
            }
            nw_path_monitor_set_queue(monitor, queue);
            nw_path_monitor_set_update_handler(monitor, &heard);
            nw_path_monitor_start(monitor);
        }
    }

    fn word() -> u8 {
        WATCHED.call_once(watches);
        let until = Instant::now() + PATIENCE;
        loop {
            match WORD.load(Ordering::Relaxed) {
                UNHEARD if Instant::now() < until => thread::sleep(LOOKS_EVERY),
                word => return word,
            }
        }
    }

    pub(in super::super) fn is_free() -> bool {
        word() == FREE
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn this_mac_says_what_its_network_costs() {
            assert_ne!(word(), UNHEARD);
        }
    }
}
