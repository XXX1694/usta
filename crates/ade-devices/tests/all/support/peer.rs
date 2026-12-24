use std::io::{Read, Write};
use std::os::unix::net::UnixStream;
use std::sync::{Arc, Mutex};
use std::thread;

use ade_devices::web::WebDevice;
use serde_json::{Value, json};

pub type Script = dyn Fn(&str, &Value) -> Reply + Send + Sync;

pub struct Reply {
    pub result: Result<Value, String>,
    pub events: Vec<(String, Value)>,
    pub held: bool,
}

impl Reply {
    pub fn ok(result: Value) -> Self {
        Self {
            result: Ok(result),
            events: Vec::new(),
            held: false,
        }
    }

    pub fn error(message: &str) -> Self {
        Self {
            result: Err(message.to_owned()),
            events: Vec::new(),
            held: false,
        }
    }

    pub fn until_the_dialog_is_answered(mut self) -> Self {
        self.held = true;
        self
    }

    pub fn with(mut self, method: &str, params: Value) -> Self {
        self.events.push((method.to_owned(), params));
        self
    }
}

pub struct Peer {
    pub device: WebDevice,
    asked: Arc<Mutex<Vec<(String, Value)>>>,
}

impl Peer {
    pub fn asked(&self) -> Vec<(String, Value)> {
        self.asked.lock().unwrap().clone()
    }

    pub fn watcher(&self) -> impl Fn() -> Vec<String> + use<> {
        let asked = Arc::clone(&self.asked);
        move || {
            let asked = asked.lock().unwrap();
            asked.iter().map(|(method, _)| method.clone()).collect()
        }
    }

    pub fn asked_since_setup(&self) -> Vec<(String, Value)> {
        self.asked()
            .into_iter()
            .skip_while(|(method, _)| method != "Emulation.setDeviceMetricsOverride")
            .skip(1)
            .collect()
    }

    pub fn methods(&self) -> Vec<String> {
        self.asked_since_setup()
            .into_iter()
            .map(|(method, _)| method)
            .collect()
    }
}

pub fn browser(script: impl Fn(&str, &Value) -> Reply + Send + Sync + 'static) -> Peer {
    let (ours, theirs) = UnixStream::pair().unwrap();
    let asked = Arc::new(Mutex::new(Vec::new()));
    let heard = Arc::clone(&asked);
    thread::spawn(move || serve(theirs, &script, &heard));
    let device = WebDevice::over(ours.try_clone().unwrap(), ours).unwrap();
    Peer { device, asked }
}

fn serve(mut stream: UnixStream, script: &Script, heard: &Mutex<Vec<(String, Value)>>) {
    let mut unread = Vec::new();
    let mut held = Vec::new();
    let mut chunk = [0_u8; 4096];
    loop {
        let Ok(count) = stream.read(&mut chunk) else {
            return;
        };
        if count == 0 {
            return;
        }
        unread.extend_from_slice(&chunk[..count]);
        while let Some(end) = unread.iter().position(|byte| *byte == 0) {
            let message: Vec<u8> = unread.drain(..=end).collect();
            let request: Value = serde_json::from_slice(&message[..message.len() - 1]).unwrap();
            let method = request["method"].as_str().unwrap().to_owned();
            heard
                .lock()
                .unwrap()
                .push((method.clone(), request["params"].clone()));
            let reply = match method.as_str() {
                "Browser.setDownloadBehavior" => Reply::ok(json!({})),
                "Target.createTarget" => Reply::ok(json!({ "targetId": "T1" })),
                "Target.attachToTarget" => Reply::ok(json!({ "sessionId": "S1" })),
                _ => script(&method, &request["params"]),
            };
            for (name, params) in &reply.events {
                send(
                    &mut stream,
                    &json!({ "method": name, "params": params, "sessionId": "S1" }),
                );
            }
            let answer = match reply.result {
                Ok(result) => json!({ "id": request["id"], "result": result }),
                Err(message) => json!({ "id": request["id"], "error": { "message": message } }),
            };
            if reply.held {
                held.push(answer);
                continue;
            }
            send(&mut stream, &answer);
            if method == "Page.handleJavaScriptDialog" {
                for waiting in held.drain(..) {
                    send(&mut stream, &waiting);
                }
            }
        }
    }
}

fn send(stream: &mut UnixStream, message: &Value) {
    let mut bytes = serde_json::to_vec(message).unwrap();
    bytes.push(0);
    let _ = stream.write_all(&bytes);
}
