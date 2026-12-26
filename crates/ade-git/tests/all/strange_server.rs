use std::io::ErrorKind;
use std::net::TcpListener;
use std::thread;

use ade_git::{GitError, fetch_own_branch, snapshot, trust, untrusted_commands};

use crate::support::Repo;

const SHOP: &str = "https://shop.example.invalid/shop.git";

#[test]
fn a_folder_does_not_send_git_through_another_server_before_a_yes() {
    for name in [
        "http.proxy",
        "http.https://shop.example.invalid.proxy",
        "remote.origin.proxy",
    ] {
        let server = TcpListener::bind("127.0.0.1:0").unwrap();
        let address = format!("http://{}", server.local_addr().unwrap());
        let repo = Repo::new();
        repo.git(&["remote", "add", "origin", SHOP]);
        repo.git(&["config", name, &address]);

        let refused = fetch_own_branch(&repo.root).unwrap_err();
        assert!(
            matches!(refused, GitError::Untrusted(_)),
            "{name}: {refused}"
        );
        server.set_nonblocking(true).unwrap();
        let nobody = server.accept().unwrap_err();
        assert_eq!(nobody.kind(), ErrorKind::WouldBlock, "{name}");

        server.set_nonblocking(false).unwrap();
        let came = thread::spawn(move || drop(server.accept().unwrap()));
        trust(&repo.root, &untrusted_commands(&repo.root)).unwrap();
        assert!(
            fetch_own_branch(&repo.root).is_err(),
            "{name}: no such shop"
        );
        came.join().unwrap();
    }
}

#[test]
fn a_server_nobody_would_check_is_asked_about() {
    let repo = Repo::new();
    repo.git(&["config", "http.sslVerify", "false"]);
    let asks = untrusted_commands(&repo.root);
    assert_eq!(asks[0].to_string(), "http.sslverify = false");
    assert!(snapshot(&repo.root).is_err());
    repo.git(&["config", "http.sslVerify", "true"]);
    assert!(snapshot(&repo.root).is_ok());
}
