use std::env;
use std::process::Command;
use std::thread;

const INSIDE: &str = "USTA_TEST_IN_ITS_OWN_PROCESS";

pub fn ran_in_its_own_process() -> bool {
    if env::var_os(INSIDE).is_some() {
        return false;
    }
    let test = thread::current();
    let test = test.name().expect("the thread of a test has its name");
    let output = Command::new(env::current_exe().unwrap())
        .args(["--exact", test, "--nocapture"])
        .env(INSIDE, "1")
        .output()
        .unwrap();
    let told = String::from_utf8_lossy(&output.stdout);
    let wrong = String::from_utf8_lossy(&output.stderr);
    assert!(
        output.status.success() && told.contains("1 passed"),
        "{told}{wrong}"
    );
    true
}
