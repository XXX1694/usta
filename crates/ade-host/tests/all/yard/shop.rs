use std::fs;
use std::os::unix::fs::PermissionsExt as _;
use std::path::Path;
use std::process::Command;

use ade_bridge::Forwarder;
use ade_core::{Project, Store};
use ade_host::launch::{Kit, NightPhone};
use ade_host::wire::Outfit;

use super::{AGENT, SHELL};

pub fn executable(file: &Path, text: &str) {
    fs::write(file, text).unwrap();
    fs::set_permissions(file, fs::Permissions::from_mode(0o755)).unwrap();
}

pub fn git(folder: &Path, args: &[&str]) -> String {
    let done = Command::new("git").current_dir(folder).args(args).output();
    let done = done.unwrap();
    assert!(done.status.success(), "{args:?}: {done:?}");
    String::from_utf8_lossy(&done.stdout).trim().to_owned()
}

pub fn a_folder_with_a_shop() -> (tempfile::TempDir, Project) {
    let folder = tempfile::tempdir().unwrap();
    let root = folder.path().canonicalize().unwrap();
    let shop = root.join("shop");
    fs::create_dir(&shop).unwrap();
    git(&shop, &["init", "-q", "-b", "main"]);
    git(&shop, &["config", "user.name", "Somebody"]);
    git(&shop, &["config", "user.email", "somebody@example.com"]);
    fs::write(shop.join("total.txt"), "12\n").unwrap();
    fs::create_dir(shop.join("tests")).unwrap();
    fs::write(shop.join("tests/total_test.txt"), "strict\n").unwrap();
    git(&shop, &["add", "."]);
    git(&shop, &["commit", "-qm", "first"]);
    let hook = Forwarder::at(folder.path()).script.display().to_string();
    let agent = AGENT.replace("@HOOK@", &hook);
    let agent = agent.replace("@ROOT@", &root.display().to_string());
    executable(&root.join("claude"), &agent);
    executable(&root.join("shell"), SHELL);
    let shop = Project::new("shop", &shop);
    let store = Store::open(&folder.path().join("usta.db")).unwrap();
    store.upsert_project(&shop).unwrap();
    (folder, shop)
}

pub fn outfit(folder: &Path) -> Outfit {
    let root = folder.canonicalize().unwrap();
    let mut kit = Kit::plain(root.join("shell").display().to_string());
    kit.claude = root.join("claude").display().to_string();
    Outfit {
        kit,
        worktrees: root.join("worktrees"),
        phone: NightPhone::default(),
        lid_closed: false,
        menu_bar: false,
    }
}
