pub fn number(into: &mut Vec<u8>, field: u32, value: u64) {
    varint(into, u64::from(field << 3));
    varint(into, value);
}

pub fn bytes(into: &mut Vec<u8>, field: u32, value: &[u8]) {
    varint(into, u64::from(field << 3 | 2));
    varint(into, value.len() as u64);
    into.extend_from_slice(value);
}

fn varint(into: &mut Vec<u8>, mut value: u64) {
    while value >= 0x80 {
        into.push(value as u8 | 0x80);
        value >>= 7;
    }
    into.push(value as u8);
}

pub fn fields(mut message: &[u8]) -> Vec<(u32, u64, &[u8])> {
    let mut found = Vec::new();
    while !message.is_empty() {
        let key = read(&mut message);
        let value = read(&mut message);
        let inner = if key & 7 == 2 {
            let (inner, rest) = message.split_at(value as usize);
            message = rest;
            inner
        } else {
            &[]
        };
        found.push(((key >> 3) as u32, value, inner));
    }
    found
}

fn read(message: &mut &[u8]) -> u64 {
    let mut value = 0;
    for shift in (0..).step_by(7) {
        let (first, rest) = message.split_first().expect("a whole number");
        *message = rest;
        value |= u64::from(first & 0x7f) << shift;
        if first & 0x80 == 0 {
            break;
        }
    }
    value
}

pub fn words(message: &[u8], wanted: u32) -> String {
    fields(message)
        .into_iter()
        .find(|(field, ..)| *field == wanted)
        .map(|(_, _, text)| String::from_utf8(text.to_vec()).expect("text"))
        .unwrap_or_default()
}

fn value(message: &[u8], wanted: u32) -> u64 {
    fields(message)
        .into_iter()
        .find(|(field, ..)| *field == wanted)
        .map_or(0, |(_, value, _)| value)
}

pub fn spoken(event: &[u8]) -> String {
    let (kind, _, inner) = fields(event).remove(0);
    match kind {
        1 => key(inner),
        2 => {
            let fingers = fields(inner).into_iter().map(|(_, _, finger)| {
                let [x, y, id, pressure] = [1, 2, 3, 4].map(|field| value(finger, field));
                let state = if pressure > 0 { "down" } else { "up" };
                format!("finger {id} {state} at {x},{y}")
            });
            fingers.collect::<Vec<_>>().join(" + ")
        }
        4 => {
            let [kind, code, value] = [1, 2, 3].map(|field| value(inner, field));
            format!("raw {kind} {code} {value}")
        }
        other => format!("event {other}"),
    }
}

fn key(key: &[u8]) -> String {
    let (name, typed) = (words(key, 4), words(key, 5));
    if !typed.is_empty() {
        return format!("types {typed:?}");
    }
    let kind = ["down", "up", "press"][value(key, 2) as usize];
    if name.is_empty() {
        format!("key {} {kind}", value(key, 3))
    } else {
        format!("{name} {kind}")
    }
}
