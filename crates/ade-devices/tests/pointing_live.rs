#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::io::{Read, Write};
use std::net::TcpListener;
use std::path::PathBuf;
use std::sync::Arc;
use std::thread::{self, sleep};
use std::time::{Duration, Instant};

use ade_devices::android::Sdk;
use ade_devices::ios::{SCREEN_FLAG, Simctl, serve_screen};
use ade_devices::live::{Live, Pace, Picture};
use ade_devices::web::WebDevice;
use ade_devices::{Device, Part, Sketch, Target};

const PATIENCE: Duration = Duration::from_secs(420);
const COMES_WITHIN: Duration = Duration::from_secs(90);
const OPENS_WITHIN: Duration = Duration::from_secs(20);
const OPENED_AT_MOST: usize = 4;
const LOOKS_EVERY: Duration = Duration::from_millis(700);
const COVER: [u8; 3] = [128, 128, 128];
const TYPED: &str = "hunter2";
const REFUSES: &str = "No thanks";
const SHOTS: &str = "USTA_SHOTS";
const PAGE: &str = "<!doctype html><meta charset=utf-8><meta name=viewport \
    content='width=device-width, initial-scale=1'><title>Ferry</title><style>\
    body{margin:16px;font:18px sans-serif;background:#fff}\
    input{display:block;width:220px;height:36px;margin:8px 0 20px;font-size:18px}\
    #pay{width:220px;height:64px;border:0;color:#fff;background:#c81e1e;font-size:20px}\
    .later{width:220px;height:64px;border:0;color:#fff;background:#1e3cc8;font-size:20px}\
    #push{height:260px}</style><h1>Ferry tickets</h1>\
    <label>Password<input type=password id=first value=hunter2></label>\
    <label>Password again<input type=text name=password-shown value=hunter2></label>\
    <button id=pay>Pay now</button><div id=push></div>\
    <button class='later wide'>Pay later</button><div style='height:900px'></div>";

fn served() -> u16 {
    let listener = TcpListener::bind("0.0.0.0:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    thread::spawn(move || {
        for stream in listener.incoming() {
            let mut stream = stream.unwrap();
            let mut asked = [0; 2048];
            let _ = stream.read(&mut asked);
            let _ = write!(
                stream,
                "HTTP/1.1 200 OK\r\nContent-Type: text/html\r\nConnection: close\r\n\
                 Content-Length: {}\r\n\r\n{PAGE}",
                PAGE.len()
            );
        }
    });
    port
}

fn called<'a>(sketch: &'a Sketch, name: &str) -> Option<(usize, &'a Part)> {
    let mut parts = sketch.parts().iter().enumerate();
    parts.find(|(_, part)| part.name == name)
}

fn picture_of(live: &Live) -> Arc<Picture> {
    let begun = Instant::now();
    loop {
        if let Some(picture) = live.pictures().borrow().clone() {
            return picture;
        }
        assert!(begun.elapsed() < COMES_WITHIN, "no picture came");
        sleep(Duration::from_millis(50));
    }
}

fn sketched_with(device: &mut dyn Device, name: &str) -> Sketch {
    let begun = Instant::now();
    loop {
        let sketch = device.sketch();
        if let Ok(sketch) = &sketch
            && called(sketch, name).is_some()
        {
            return sketch.clone();
        }
        assert!(begun.elapsed() < COMES_WITHIN, "no {name}: {sketch:?}");
        let refuses = sketch.ok().and_then(|sketch| {
            let (_, button) = called(&sketch, REFUSES)?;
            Some(button.reference.clone())
        });
        if let Some(refuses) = refuses {
            println!("a sheet of the browser is closed");
            device.tap(&Target::Element(refuses)).unwrap();
        }
        sleep(LOOKS_EVERY);
    }
}

fn kept(platform: &str, name: &str, shot: &image::RgbImage) {
    if let Some(folder) = std::env::var_os(SHOTS).map(PathBuf::from) {
        std::fs::create_dir_all(&folder).unwrap();
        shot.save(folder.join(format!("{platform}-{name}.png")))
            .unwrap();
    }
}

fn is_near(pixel: [u8; 3], wanted: [u8; 3]) -> bool {
    let near = |(one, other): (u8, u8)| one.abs_diff(other) < 48;
    pixel.into_iter().zip(wanted).all(near)
}

fn a_button_is_where_it_is_seen(
    platform: &str,
    device: &mut dyn Device,
    live: &Live,
    (name, colour): (&str, [u8; 3]),
) {
    let sketch = sketched_with(device, name);
    let picture = picture_of(live);
    let (at, button) = called(&sketch, name).unwrap();
    println!("{platform}: {button:?}");
    let shot = sketch.shot(&picture, at).unwrap();
    kept(platform, name, &shot);
    kept(platform, "whole", &sketch.shot(&picture, 0).unwrap());
    assert_eq!(sketch.at(button.area.center()), Some(at), "{sketch:?}");
    let (width, height) = shot.dimensions();
    let left_of_the_words = shot.get_pixel(width / 6, height / 2).0;
    assert!(
        is_near(left_of_the_words, colour),
        "{platform}: {name} is not there, but {left_of_the_words:?}"
    );
    let corner = shot.get_pixel(1, 1).0;
    assert!(
        is_near(corner, [255; 3]),
        "{platform}: more than the button"
    );
}

fn the_password_is_nowhere(platform: &str, device: &mut dyn Device, live: &Live) {
    let sketch = sketched_with(device, "Pay now");
    let picture = picture_of(live);
    let said = format!("{sketch:?}");
    assert!(!said.contains(TYPED), "{platform}: {said}");
    let private = sketch.parts().iter().enumerate();
    let private: Vec<usize> = private
        .filter(|(_, part)| part.is_private)
        .map(|(at, _)| at)
        .collect();
    assert_eq!(private.len(), 2, "{platform}: {said}");
    for at in private {
        let shot = sketch.shot(&picture, at).unwrap();
        kept(platform, &format!("private-{at}"), &shot);
        let covered = shot.pixels().filter(|pixel| pixel.0 == COVER).count();
        let (area, shown) = (sketch.parts()[at].area, picture.shown_size());
        let field = area.width * shown.0 as f32 * area.height * shown.1 as f32;
        println!("{platform}: {covered} of the {field} pixels of a field are covered");
        assert!(covered as f32 > field * 0.97, "{platform}: {area:?}");
    }
}

fn a_still_screen_is_read_the_same_twice(platform: &str, device: &mut dyn Device) {
    let first = sketched_with(device, "Pay now");
    let mut took = Vec::new();
    for _ in 0..5 {
        let begun = Instant::now();
        let later = device.sketch().unwrap();
        took.push(begun.elapsed().as_millis());
        let (at, _) = called(&first, "Pay now").unwrap();
        let again = first.stands_still_in(&later, at);
        assert!(again.is_some(), "{platform}: {first:?}\n{later:?}");
        assert_eq!(later.part(again.unwrap()).unwrap().name, "Pay now");
    }
    println!("{platform}: read again in {took:?} ms");
}

fn reached_through_the_cable(serial: &str, port: u16) {
    let port = format!("tcp:{port}");
    let mut adb = std::process::Command::new("adb");
    let done = adb.args(["-s", serial, "reverse", &port, &port]).status();
    assert!(done.unwrap().success(), "adb reverse {port}");
}

fn opens(device: &mut dyn Device, address: &str) {
    for time in 1..=OPENED_AT_MOST {
        device.open(address).unwrap();
        let begun = Instant::now();
        while begun.elapsed() < OPENS_WITHIN {
            sleep(LOOKS_EVERY);
            let sketch = device.sketch().unwrap_or_default();
            if called(&sketch, "Pay now").is_some() {
                return;
            }
            if let Some((_, refuses)) = called(&sketch, REFUSES) {
                let refuses = Target::Element(refuses.reference.clone());
                device.tap(&refuses).unwrap();
            }
        }
        println!("the page is not there after {time}");
    }
}

fn drive(platform: &str, device: &mut dyn Device, address: &str) {
    opens(device, address);
    let live = device.live().unwrap();
    live.pace(Pace::Full);
    println!("{platform}: {:?}", live.status().borrow().source);
    sketched_with(device, "Pay now");
    sleep(Duration::from_secs(3));
    a_button_is_where_it_is_seen(platform, device, &live, ("Pay now", [200, 30, 30]));
    the_password_is_nowhere(platform, device, &live);
    a_still_screen_is_read_the_same_twice(platform, device);
    let begun = Instant::now();
    let sketch = device.sketch().unwrap();
    let took = begun.elapsed();
    println!(
        "{platform}: {} parts in {} ms",
        sketch.parts().len(),
        took.as_millis()
    );
    println!("{platform}: works");
    live.close();
}

fn web() {
    let mut page = WebDevice::start().unwrap();
    let address = format!("http://127.0.0.1:{}/", served());
    page.open(&address).unwrap();
    page.swipe((640, 600), (640, 420)).unwrap();
    sleep(Duration::from_secs(1));
    let live = page.live().unwrap();
    live.pace(Pace::Full);
    sleep(Duration::from_secs(1));
    let later = ("Pay later", [30, 60, 200]);
    a_button_is_where_it_is_seen("web-scrolled", &mut page, &live, later);
    drive("web", &mut page, &address);
    page.stop().unwrap();
}

fn ios() {
    let simctl = Simctl::locate().unwrap();
    let known = simctl.simulators().unwrap();
    let phone = known.iter().find(|one| one.name.contains("iPhone 17"));
    let phone = phone.or(known.iter().find(|one| one.name.contains("iPhone")));
    let phone = phone.expect("an iPhone simulator");
    println!("ios: {} {}", phone.name, phone.runtime);
    simctl.boot(&phone.udid, PATIENCE).unwrap();
    let mut device = simctl.attach(&phone.udid).unwrap();
    drive(
        "ios",
        &mut device,
        &format!("http://127.0.0.1:{}/", served()),
    );
    simctl.shut_down(&phone.udid).unwrap();
}

fn android() {
    let sdk = Sdk::locate().unwrap();
    let serial = sdk.running().unwrap().remove(0).serial;
    let mut device = sdk.attach(&serial).unwrap();
    let port = served();
    reached_through_the_cable(&serial, port);
    let address = format!("http://127.0.0.1:{port}/");
    drive("android", &mut device, &address);
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let words: Vec<&str> = args.iter().map(String::as_str).collect();
    let is_asked = words.contains(&"--ignored");
    match words.as_slice() {
        [SCREEN_FLAG, udid, port] => {
            if let Err(error) = serve_screen(udid, port) {
                eprintln!("{error}");
                std::process::exit(1);
            }
        }
        ["web", ..] if is_asked => web(),
        ["ios", ..] if is_asked => ios(),
        ["android", ..] if is_asked => android(),
        _ => println!(
            "test an_element_is_where_it_is_seen ... ignored, needs a real device: \
             cargo test -p ade-devices --test pointing_live -- web --ignored"
        ),
    }
}
