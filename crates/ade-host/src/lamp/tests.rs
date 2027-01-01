use std::os::unix::fs::PermissionsExt as _;

use tokio::io::{AsyncReadExt as _, AsyncWriteExt as _};

use super::*;

fn lamp_at(program: &Path) -> Lamp {
    Lamp {
        program: program.to_owned(),
        args: Vec::new(),
        again_after: AGAIN_AFTER,
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn a_sign_is_started_only_from_a_file_with_the_signature_that_is_asked_for() {
    let folder = tempfile::tempdir().unwrap();
    let unsigned = folder.path().join("Usta");
    let marks = folder.path().join("started");
    let script = format!("#!/bin/sh\necho started > '{}'\ncat\n", marks.display());
    std::fs::write(&unsigned, script).unwrap();
    std::fs::set_permissions(&unsigned, std::fs::Permissions::from_mode(0o755)).unwrap();

    let refused = lamp_at(&unsigned)
        .lights_unless(signature::is_not_of_apple)
        .await;
    let refused = refused.unwrap_err();
    assert_eq!(refused.kind(), ErrorKind::PermissionDenied);
    assert_eq!(refused.to_string(), NOT_OURS);
    assert!(!marks.exists(), "what is not signed was not started");

    let signed = lamp_at(Path::new("/bin/cat"));
    let mut lit = signed
        .lights_unless(signature::is_not_of_apple)
        .await
        .unwrap();
    let (mut to, mut from) = (lit.stdin.take().unwrap(), lit.stdout.take().unwrap());
    to.write_all(b"lit").await.unwrap();
    drop(to);
    let mut said = String::new();
    from.read_to_string(&mut said).await.unwrap();
    assert_eq!(said, "lit", "the signed program holds the pipes of a sign");
    assert!(lit.wait().await.unwrap().success());

    let mut as_today = lamp_at(&unsigned).lights().await.unwrap();
    drop(as_today.stdin.take());
    assert!(as_today.wait().await.unwrap().success());
    assert!(marks.exists(), "a build that nobody signed asks for none");
}
