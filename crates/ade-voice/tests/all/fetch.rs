use std::fs;
use std::sync::Arc;
use std::thread;
use std::time::Duration;

use ade_voice::{Door, FetchFail, Going, Lang, Pack, Web};

use crate::support::{Hub, Yard};

#[test]
fn a_missing_network_is_a_clear_refusal() {
    let yard = Yard::new();
    let web = Web::at("https://127.0.0.1:1/", "dead");
    let door = Door::with_web(yard.path(), web);
    let going = Going::default();
    let fail = door.readies(Lang::English, &going).unwrap_err();
    assert!(
        matches!(fail, FetchFail::Offline | FetchFail::Tool),
        "{fail}"
    );
    assert!(!door.has(Pack::EnRuUk));
}

#[test]
fn only_the_model_paths_are_requested() {
    let hub = Hub::serves(&[("models/secret.bin", b"no".to_vec())]);
    let web = Web::at(&hub.url, "rev");
    assert!(web.allows(&format!("{}rev/models/en-ru-uk.tzf.gz", hub.url)));
    assert!(!web.allows(&format!("{}rev/../secret", hub.url)));
    assert!(!web.allows("https://evil.example/models/en-ru-uk.tzf.gz"));
    assert!(hub.seen().is_empty());
}

#[test]
fn a_cancelled_download_stops() {
    let size = Pack::EnRuUk.parts()[0].bytes;
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let addr = listener.local_addr().unwrap();
    let _server = thread::spawn(move || {
        for stream in listener.incoming().flatten() {
            let mut stream = stream;
            let mut buf = [0u8; 1024];
            let _ = std::io::Read::read(&mut stream, &mut buf);
            let head = format!("HTTP/1.1 200 OK\r\nContent-Length: {size}\r\n\r\n");
            let _ = std::io::Write::write_all(&mut stream, head.as_bytes());
            let chunk = vec![0u8; 32 * 1024];
            loop {
                if std::io::Write::write_all(&mut stream, &chunk).is_err() {
                    break;
                }
                thread::sleep(Duration::from_millis(40));
            }
        }
    });
    let yard = Yard::new();
    let mut web = Web::at(format!("http://{addr}/"), "rev");
    web.speaks = "=http";
    let door = Door::with_web(yard.path(), web);
    let going = Arc::new(Going::default());
    let cancel = going.clone();
    thread::spawn(move || {
        thread::sleep(Duration::from_millis(120));
        cancel.cancel();
    });
    let fail = door.readies(Lang::English, &going).unwrap_err();
    assert!(
        matches!(fail, FetchFail::Cancelled | FetchFail::Stopped { .. }),
        "{fail}"
    );
}

#[test]
fn a_damaged_file_is_refused() {
    let yard = Yard::new();
    let asr = Pack::EnRuUk.parts()[0];
    let hub = Hub::serves(&[("models/en-ru-uk.tzf.gz", vec![0x1f; asr.bytes as usize])]);
    let mut web = Web::at(&hub.url, "rev");
    web.speaks = "=http";
    let door = Door::with_web(yard.path(), web);
    let going = Going::default();
    let fail = door.readies(Lang::English, &going).unwrap_err();
    assert_eq!(fail, FetchFail::Damaged);
    assert!(!door.has(Pack::EnRuUk));
    let _ = fs::remove_dir_all(yard.path().join("voice"));
}

fn stands(door: &Door, pack: Pack) {
    let folder = pack.folder(door.folder());
    fs::create_dir_all(&folder).unwrap();
    for part in pack.parts() {
        fs::write(folder.join(part.local), b"here").unwrap();
    }
    fs::write(pack.mark(door.folder()), b"test").unwrap();
}

#[test]
fn without_a_network_the_voice_that_is_here_still_works() {
    let yard = Yard::new();
    let web = Web::at("https://127.0.0.1:1/", "dead");
    let door = Door::with_web(yard.path(), web);
    stands(&door, Pack::EnRuUk);
    assert!(!door.is_ready_for(Lang::Russian), "the ear is missing");
    door.readies(Lang::Russian, &Going::default()).unwrap();
    assert!(!door.has(Pack::Ear));
    stands(&door, Pack::Ear);
    assert!(door.is_ready_for(Lang::Russian));
    assert!(!door.is_ready_for(Lang::Kazakh));
}

#[test]
fn a_finished_partial_is_not_stuck_offline() {
    let yard = Yard::new();
    let pack = Pack::EnRuUk;
    let asr = pack.parts()[0];
    let folder = yard.path().join("voice").join(pack.id());
    fs::create_dir_all(&folder).unwrap();
    let part = folder.join(asr.gz_name()).with_extension("part");
    {
        let file = fs::File::create(&part).unwrap();
        file.set_len(asr.bytes).unwrap();
    }
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let addr = listener.local_addr().unwrap();
    let _server = thread::spawn(move || {
        for stream in listener.incoming().flatten() {
            let mut stream = stream;
            let mut buf = [0u8; 1024];
            let _ = std::io::Read::read(&mut stream, &mut buf);
            let head = "HTTP/1.1 416 Range Not Satisfiable\r\nContent-Length: 0\r\nConnection: close\r\n\r\n";
            let _ = std::io::Write::write_all(&mut stream, head.as_bytes());
        }
    });
    let mut web = Web::at(format!("http://{addr}/"), "rev");
    web.speaks = "=http";
    let door = Door::with_web(yard.path(), web);
    let going = Going::default();
    let fail = door.readies(Lang::English, &going).unwrap_err();
    assert!(
        matches!(fail, FetchFail::Damaged),
        "finished partial must not look offline: {fail}"
    );
}

#[test]
fn a_pack_lies_in_the_folder_of_the_data_and_leaves_with_it() {
    let yard = Yard::new();
    let data = yard.path().join("usta");
    fs::create_dir(&data).unwrap();
    let door = Door::new(&data);
    for pack in Pack::ALL {
        stands(&door, pack);
        assert!(door.has(pack), "{pack:?}");
        assert!(pack.folder(door.folder()).starts_with(&data), "{pack:?}");
    }
    let beside = fs::read_dir(yard.path()).unwrap();
    assert_eq!(beside.count(), 1, "nothing lies beside the data");
    fs::remove_dir_all(&data).unwrap();
    let again = Door::new(&data);
    assert!(Pack::ALL.iter().all(|pack| !again.has(*pack)));
}
