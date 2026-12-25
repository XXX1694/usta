use std::process::Command;

pub const HELD_BY: &str = "USTA_HELD_BY";

pub fn ready_to_fork() {
    #[cfg(target_os = "macos")]
    system::notify_is_valid_token(0);
}

pub fn takes_nothing_along(command: &mut Command) -> &mut Command {
    ready_to_fork();
    #[cfg(target_os = "macos")]
    unsafe {
        use std::os::unix::process::CommandExt as _;

        command.pre_exec(|| {
            inherited::end_with_the_start();
            Ok(())
        });
    }
    command
}

pub fn starts_alone<T>(starts: impl FnOnce() -> T) -> T {
    ready_to_fork();
    #[cfg(target_os = "macos")]
    let _alone = inherited::Alone::here();
    starts()
}

#[cfg(target_os = "macos")]
mod system {
    unsafe extern "C" {
        pub(super) safe fn notify_is_valid_token(token: libc::c_int) -> bool;
    }
}

#[cfg(target_os = "macos")]
mod inherited {
    use std::cell::Cell;
    use std::mem::{MaybeUninit, size_of};
    use std::sync::Once;

    const MOST: usize = 8192;
    const OWN: i32 = 2;

    thread_local! {
        static STARTS_ALONE: Cell<bool> = const { Cell::new(false) };
    }

    static ASKED: Once = Once::new();

    pub(super) struct Alone {
        before: bool,
    }

    impl Alone {
        pub(super) fn here() -> Self {
            ASKED.call_once(|| {
                unsafe { libc::pthread_atfork(None, None, Some(in_the_child)) };
            });
            Self {
                before: STARTS_ALONE.replace(true),
            }
        }
    }

    impl Drop for Alone {
        fn drop(&mut self) {
            STARTS_ALONE.set(self.before);
        }
    }

    unsafe extern "C" fn in_the_child() {
        if STARTS_ALONE.get() {
            end_with_the_start();
        }
    }

    pub(super) fn end_with_the_start() {
        let one = size_of::<libc::proc_fdinfo>();
        let mut open = [const { MaybeUninit::<libc::proc_fdinfo>::uninit() }; MOST];
        let room = i32::try_from(MOST * one).unwrap_or(i32::MAX);
        let filled = unsafe {
            libc::proc_pidinfo(
                libc::getpid(),
                libc::PROC_PIDLISTFDS,
                0,
                open.as_mut_ptr().cast(),
                room,
            )
        };
        let count = usize::try_from(filled).unwrap_or_default() / one;
        for found in open.iter().take(count) {
            let descriptor = unsafe { found.assume_init_ref() }.proc_fd;
            if descriptor > OWN {
                unsafe { libc::fcntl(descriptor, libc::F_SETFD, libc::FD_CLOEXEC) };
            }
        }
    }
}
