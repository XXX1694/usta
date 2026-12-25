use std::fs;
use std::path::PathBuf;

use ade_services::Danger;

use crate::pretend::Says;
use crate::support::{Shop, at};

#[test]
fn what_is_dangerous_in_a_file_is_found() {
    let shop = Shop::open();
    let inside = shop.root.join("data");
    fs::create_dir_all(&inside).unwrap();
    let whole = serde_json::json!({
        "services": {
            "calm": {
                "volumes": [
                    { "type": "bind", "source": inside, "target": "/data" },
                    { "type": "volume", "source": "kept", "target": "/kept" }
                ]
            },
            "worker": { "volumes": [
                { "type": "bind", "source": "/var/run/docker.sock", "target": "/s" }
            ] },
            "db": { "volumes": [{ "type": "bind", "source": "/Users/anya", "target": "/h" }] },
            "sly": { "volumes": [{ "type": "volume", "source": "far", "target": "/h" }] },
            "keys": { "secrets": [{ "source": "id" }] },
            "api": { "privileged": true, "network_mode": "host" },
            "net": { "cap_add": ["NET_ADMIN"] },
            "own": { "provider": { "type": "fetcher" } },
            "asks": { "use_api_socket": true },
            "loose": { "security_opt": ["seccomp:unconfined"] },
            "firm": { "security_opt": ["no-new-privileges:true", "no-new-privileges"] },
            "near": { "ipc": "host" },
            "raised": { "build": { "context": inside, "privileged": true } },
            "free": { "build": { "context": inside, "entitlements": ["security.insecure"] } },
            "wired": { "build": { "context": inside, "network": "host" } },
            "linked": { "build": { "context": inside, "entitlements": ["network.host"] } },
            "hook": { "post_start": [{ "command": "a", "privileged": true }] },
            "guest": { "volumes_from": ["container:store"] },
            "made": { "build": {
                "context": inside,
                "ssh": [{ "id": "default" }],
                "secrets": [{ "source": "id" }],
                "additional_contexts": { "more": "/Users/anya/more", "img": "docker-image://a" }
            } },
            "told": { "env_file": [
                { "path": inside.join("a.env"), "required": true },
                { "path": "/Users/anya/.aws/credentials", "required": true }
            ] }
        },
        "volumes": {
            "kept": {},
            "far": { "driver_opts": { "type": "none", "o": "bind", "device": "/etc" } }
        },
        "secrets": { "id": { "file": "/Users/anya/.ssh/id_ed25519" } }
    });
    let whole = whole.to_string();
    let docker = at(shop
        .docker()
        .on(
            &["compose", "--profile", "*", "config", "--hash"],
            Says::silent(),
        )
        .on(&["compose"], Says::printed(&whole)));
    let blueprint = docker.blueprint(&shop.root).unwrap().unwrap();
    let dangers = |name: &str| blueprint.plan(name).unwrap().dangers.clone();
    let outside = |folder: &str| vec![Danger::SeesOutside(PathBuf::from(folder))];
    assert!(dangers("calm").is_empty() && dangers("firm").is_empty());
    for name in ["wired", "linked"] {
        assert_eq!(dangers(name), [Danger::SharesTheNetwork], "{name}");
    }
    let socket = Danger::ControlsDocker(PathBuf::from("/var/run/docker.sock"));
    assert_eq!(dangers("worker"), [socket]);
    assert_eq!(dangers("db"), outside("/Users/anya"));
    assert_eq!(dangers("sly"), outside("/etc"));
    assert_eq!(dangers("keys"), outside("/Users/anya/.ssh/id_ed25519"));
    let api = [Danger::HasFullRights, Danger::SharesTheNetwork];
    assert_eq!(dangers("api"), api);
    assert_eq!(dangers("net"), [Danger::HasFullRights]);
    assert_eq!(dangers("own"), [Danger::RunsHere("fetcher".to_owned())]);
    let socket = Danger::ControlsDocker(PathBuf::from("/var/run/docker.sock"));
    assert_eq!(dangers("asks"), [socket]);
    for name in ["loose", "near", "hook", "raised", "free"] {
        assert_eq!(dangers(name), [Danger::HasFullRights], "{name}");
    }
    assert_eq!(
        dangers("guest"),
        [Danger::SeesWhatSees("container:store".to_owned())]
    );
    let made = [
        Danger::SeesOutside(PathBuf::from("/Users/anya/.ssh/id_ed25519")),
        Danger::SeesOutside(PathBuf::from("/Users/anya/more")),
        Danger::UsesTheKeys,
    ];
    assert_eq!(dangers("made"), made);
    assert_eq!(dangers("told"), outside("/Users/anya/.aws/credentials"));
}
