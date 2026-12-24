use ade_core::allow_many_files;

use crate::own_process::ran_in_its_own_process;

const USUAL_ON_A_MAC: libc::rlim_t = 256;

fn limit() -> libc::rlimit {
    let mut limit = libc::rlimit {
        rlim_cur: 0,
        rlim_max: 0,
    };
    let told = unsafe { libc::getrlimit(libc::RLIMIT_NOFILE, &raw mut limit) };
    assert_eq!(told, 0);
    limit
}

fn set(files: libc::rlim_t) {
    let lower = libc::rlimit {
        rlim_cur: files,
        ..limit()
    };
    let told = unsafe { libc::setrlimit(libc::RLIMIT_NOFILE, &raw const lower) };
    assert_eq!(told, 0);
}

#[test]
fn the_usual_limit_of_open_files_is_raised_and_a_higher_one_stays() {
    if ran_in_its_own_process() {
        return;
    }
    set(USUAL_ON_A_MAC);
    assert_eq!(allow_many_files().unwrap(), 10_240);
    assert_eq!(limit().rlim_cur, 10_240);
    set(20_000);
    assert_eq!(allow_many_files().unwrap(), 20_000);
    assert_eq!(limit().rlim_cur, 20_000);
}
