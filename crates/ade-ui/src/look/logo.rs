const PALE: [(&str, &str); 3] = [
    ("#ececee", "#2b2b2d"),
    ("#ececec", "#2b2b2b"),
    ("#d4d4d4", "#3a3a3a"),
];
const INSIDE: (&str, &str) = ("#151517", "#f4f4f6");

pub fn on_light(svg: &str) -> String {
    let (inside, turned) = INSIDE;
    let svg = svg.replace(inside, turned);
    PALE.iter()
        .fold(svg, |svg, (pale, dark)| svg.replace(pale, dark))
}
