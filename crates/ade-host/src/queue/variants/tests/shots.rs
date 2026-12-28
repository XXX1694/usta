use std::fs;
use std::io::{Read as _, Write as _};
use std::net::TcpStream;
use std::os::unix::fs::PermissionsExt as _;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::Arc;

use ade_core::{NoPicture, Store, VariantPicture};

use self::own_ports::OwnPorts;
use super::super::judge::env_of;
use super::super::pictures::{Camera, Scene};

#[path = "../../../../../ade-core/tests/shared/own_ports.rs"]
mod own_ports;

const BLOCKS_OF_A_SHOP: usize = 1;

const SERVES: &str = "/usr/bin/perl -MIO::Socket::INET -e '\
    $s = IO::Socket::INET->new(LocalAddr => \"127.0.0.1\", LocalPort => $ENV{USTA_PORT}, \
    Listen => 9, ReuseAddr => 1) or die; print \"ready\\n\"; \
    while ($c = $s->accept) { sysread $c, $_, 999; print $c \"HTTP/1.0 200 OK\\r\\n\\r\\npage\"; close $c }'";

struct Pretended;

impl Camera for Pretended {
    fn takes(&self, address: &str) -> Result<Vec<u8>, NoPicture> {
        if address.ends_with("/account") {
            return Err(NoPicture::AsksToSignIn);
        }
        let door = address.split("://").nth(1).unwrap();
        let door = door.split('/').next().unwrap();
        let mut page = TcpStream::connect(door.replace("localhost", "127.0.0.1")).unwrap();
        page.write_all(b"GET / HTTP/1.0\r\n\r\n").unwrap();
        let mut heard = Vec::new();
        page.read_to_end(&mut heard).unwrap();
        assert!(heard.ends_with(b"page"));
        Ok(address.as_bytes().to_vec())
    }
}

struct Shop {
    _folder: tempfile::TempDir,
    root: PathBuf,
    scene: Scene,
}

fn git(folder: &Path, args: &[&str]) -> String {
    let done = Command::new("git").current_dir(folder).args(args).output();
    let done = done.unwrap();
    assert!(done.status.success(), "{args:?}: {done:?}");
    String::from_utf8_lossy(&done.stdout).trim().to_owned()
}

fn shop(dev: Option<&str>, changed: &str) -> Shop {
    let folder = tempfile::tempdir().unwrap();
    let base = folder.path().canonicalize().unwrap();
    let root = base.join("shop");
    fs::create_dir(&root).unwrap();
    git(&root, &["init", "-q", "-b", "main"]);
    git(&root, &["config", "user.name", "Somebody"]);
    git(&root, &["config", "user.email", "somebody@example.com"]);
    fs::write(root.join("total.txt"), "12\n").unwrap();
    git(&root, &["add", "."]);
    git(&root, &["commit", "-qm", "first"]);
    let commit = git(&root, &["rev-parse", "HEAD"]);
    fs::write(root.join(changed), "changed\n").unwrap();
    let store = Store::open(&base.join("usta.db")).unwrap();
    let scene = Scene {
        shell: "/bin/sh".to_owned(),
        dev: dev.map(str::to_owned),
        preview: Some("http://localhost:5173/shop".to_owned()),
        is_native: false,
        base: commit,
        page: None,
        album: base.join("variants").join("one"),
        ports: OwnPorts::of(Arc::new(store), BLOCKS_OF_A_SHOP),
        camera: Arc::new(Pretended),
    };
    Shop {
        _folder: folder,
        root,
        scene,
    }
}

async fn missing(shop: &Shop) -> NoPicture {
    match shop.scene.picture_of(1, Some(&shop.root)).await {
        VariantPicture::Missing(why) => why,
        other => panic!("no picture was expected: {other:?}"),
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn a_page_is_taken_from_the_server_of_the_copy_and_the_server_goes() {
    let shop = shop(Some(SERVES), "index.html");
    let taken = shop.scene.picture_of(1, Some(&shop.root)).await;
    let VariantPicture::Taken { file, .. } = taken else {
        panic!("a picture was expected: {taken:?}");
    };
    let address = fs::read_to_string(&file).unwrap();
    assert!(address.starts_with("http://localhost:4"), "{address}");
    assert!(
        address.ends_with("/shop"),
        "the page of the project: {address}"
    );
    let closed = |path: &Path| fs::metadata(path).unwrap().permissions().mode() & 0o777;
    let file = PathBuf::from(file);
    assert_eq!(
        (closed(&file), closed(file.parent().unwrap())),
        (0o600, 0o700)
    );
    let port = address
        .split(':')
        .nth(2)
        .unwrap()
        .split('/')
        .next()
        .unwrap();
    let begun = std::time::Instant::now();
    while TcpStream::connect(format!("127.0.0.1:{port}")).is_ok() {
        assert!(begun.elapsed().as_secs() < 10, "the server still stands");
        tokio::time::sleep(std::time::Duration::from_millis(20)).await;
    }
    let again = shop.scene.picture_of(1, Some(&shop.root)).await;
    assert!(matches!(again, VariantPicture::Taken { .. }));
    assert_eq!(fs::read_dir(&shop.scene.album).unwrap().count(), 1);
}

#[tokio::test(flavor = "multi_thread")]
async fn a_server_that_does_not_start_says_its_last_line() {
    let line = "echo building; echo 'Error: the port 42020 is taken' >&2; exit 1";
    let shop = shop(Some(line), "index.html");
    let last = "Error: the port 42020 is taken".to_owned();
    assert_eq!(missing(&shop).await, NoPicture::ServerDidNotStart(last));
}

#[tokio::test(flavor = "multi_thread")]
async fn every_other_reason_is_told_as_it_is() {
    let same_screens = shop(Some(SERVES), "total.txt");
    assert_eq!(missing(&same_screens).await, NoPicture::ScreensDidNotChange);
    let no_command = shop(None, "index.html");
    assert_eq!(missing(&no_command).await, NoPicture::NoDevCommand);
    let mut native = shop(None, "Main.swift");
    native.scene.is_native = true;
    assert_eq!(missing(&native).await, NoPicture::SnapInPreview);
    let mut closed = shop(Some(SERVES), "index.html");
    closed.scene.page = Some("/account".to_owned());
    assert_eq!(missing(&closed).await, NoPicture::AsksToSignIn);
    let gone = closed.scene.picture_of(2, None).await;
    assert_eq!(gone, VariantPicture::Missing(NoPicture::FolderGone));
}

#[tokio::test(flavor = "multi_thread")]
async fn without_knowing_the_base_of_a_copy_nothing_is_run_in_it() {
    let line = "echo ran > ran; exit 1";
    let shop = shop(Some(line), "index.html");
    fs::write(shop.root.with_file_name("shop.base.json"), "{ broken").unwrap();
    assert_eq!(missing(&shop).await, NoPicture::BaseNotKnown);
    assert!(!shop.root.join("ran").exists());
    assert_eq!(env_of(&shop.root).await, None);
}
