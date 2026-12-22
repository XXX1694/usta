use serde_json::Value;

use super::eyes::Spot;
use super::glimpse::Glimpse;
use super::memory::{Memory, answered};
use super::ui::{IDENTIFIER, NAMES, VALUES, bounds_of, first_said, is_group, said};
use crate::error::DeviceError;
use crate::tree::Bounds;

const WEB_VIEW: &str = "WebView";
const EDGE: i32 = 6;
const WORTH_ASKING: i32 = 12;
const MOST_ROUNDS: usize = 4;

struct Sweep {
    across: &'static [i32],
    down: i32,
}

const SWEEPS: [Sweep; 2] = [
    Sweep {
        across: &[15],
        down: 18,
    },
    Sweep {
        across: &[50, 85],
        down: 24,
    },
];

#[derive(PartialEq, Eq)]
struct Mark {
    name: String,
    bounds: Bounds,
}

struct WebPage {
    screen: (i32, i32),
    view: Bounds,
    covers: Vec<Bounds>,
    known: Vec<Mark>,
    found: Vec<(Bounds, Value)>,
}

fn marked(element: &Value) -> Option<Mark> {
    let fields = element.as_object()?;
    let name = [first_said(fields, &NAMES), first_said(fields, &VALUES)].concat();
    let bounds = element.get("frame").and_then(bounds_of)?;
    let says_something = !name.is_empty() || !is_group(fields);
    (says_something && !bounds.is_empty()).then_some(Mark { name, bounds })
}

fn children(element: &Value) -> &[Value] {
    element
        .get("children")
        .and_then(Value::as_array)
        .map_or(&[], Vec::as_slice)
}

fn walk<'a>(element: &'a Value, see: &mut impl FnMut(&'a Value)) {
    see(element);
    for child in children(element) {
        walk(child, see);
    }
}

fn is_web_view(element: &Value) -> bool {
    let named = element.as_object().and_then(|it| said(it, IDENTIFIER));
    named.is_some_and(|name| name == WEB_VIEW)
}

fn web_view_in(element: &mut Value) -> Option<&mut Value> {
    if is_web_view(element) {
        return Some(element);
    }
    let children = match element {
        Value::Array(roots) => roots,
        single => single.get_mut("children")?.as_array_mut()?,
    };
    children.iter_mut().find_map(web_view_in)
}

pub(super) fn read_the_web_page(
    page: &mut Value,
    memory: &mut Memory,
    glimpse: impl FnOnce((i32, i32)) -> Option<Glimpse>,
    ask: impl Fn(&[Spot]) -> Result<Vec<Value>, DeviceError>,
) {
    let Some(mut web) = WebPage::shown_in(page) else {
        return;
    };
    let read = match glimpse(web.screen) {
        Some(glimpse) => web.read_where_something_is_drawn(glimpse, memory, &ask),
        None => web.read_by_sweeping(&ask),
    };
    if let Err(error) = read {
        tracing::debug!(%error, "axe could not read the web page");
    }
    web.put_into(page);
}

fn contains(bounds: &Bounds, (x, y): Spot) -> bool {
    (bounds.x..bounds.x + bounds.width).contains(&x)
        && (bounds.y..bounds.y + bounds.height).contains(&y)
}

fn left_over(thing: Bounds, answered: Bounds) -> impl Iterator<Item = Bounds> {
    let (right, bottom) = (thing.x + thing.width, thing.y + thing.height);
    let (answered_right, answered_bottom) =
        (answered.x + answered.width, answered.y + answered.height);
    let pieces = [
        Bounds {
            width: answered.x - thing.x,
            ..thing
        },
        Bounds {
            x: answered_right,
            width: right - answered_right,
            ..thing
        },
        Bounds {
            height: answered.y - thing.y,
            ..thing
        },
        Bounds {
            y: answered_bottom,
            height: bottom - answered_bottom,
            ..thing
        },
    ];
    pieces
        .into_iter()
        .filter(|piece| piece.width >= WORTH_ASKING && piece.height >= WORTH_ASKING)
}

fn covers_in(element: &Value, covers: &mut Vec<Bounds>) {
    if is_web_view(element) {
        return;
    }
    let is_control = element.as_object().is_some_and(|fields| !is_group(fields));
    if children(element).is_empty()
        && is_control
        && let Some(mark) = marked(element)
    {
        covers.push(mark.bounds);
    }
    for child in children(element) {
        covers_in(child, covers);
    }
}

impl WebPage {
    fn shown_in(page: &Value) -> Option<Self> {
        let roots = match page {
            Value::Array(roots) => roots.as_slice(),
            single => std::slice::from_ref(single),
        };
        let screen = roots.first()?.get("frame").and_then(bounds_of)?;
        let (mut view, mut known, mut covers) = (None, Vec::new(), Vec::new());
        for root in roots {
            covers_in(root, &mut covers);
            walk(root, &mut |element| {
                if is_web_view(element) {
                    view = view.or_else(|| element.get("frame").and_then(bounds_of));
                }
                known.extend(marked(element));
            });
        }
        Some(Self {
            screen: (screen.width, screen.height),
            covers,
            view: view.filter(|view| !view.is_empty())?,
            known,
            found: Vec::new(),
        })
    }

    fn is_known(&self, spot: Spot) -> bool {
        self.found.iter().any(|(bounds, _)| contains(bounds, spot))
    }

    fn read_by_sweeping(
        &mut self,
        ask: &impl Fn(&[Spot]) -> Result<Vec<Value>, DeviceError>,
    ) -> Result<(), DeviceError> {
        for sweep in &SWEEPS {
            let spots = self.questions(sweep);
            if !spots.is_empty() {
                self.hear(ask(&spots)?);
            }
        }
        Ok(())
    }

    fn read_where_something_is_drawn(
        &mut self,
        glimpse: Glimpse,
        memory: &mut Memory,
        ask: &impl Fn(&[Spot]) -> Result<Vec<Value>, DeviceError>,
    ) -> Result<(), DeviceError> {
        let mut things = glimpse.things_in(self.view);
        let mut heard = Vec::new();
        for _ in 0..MOST_ROUNDS {
            things.retain(|thing| {
                let middle = thing.center();
                !self.is_known(middle) && !self.covers.iter().any(|it| contains(it, middle))
            });
            if things.is_empty() {
                break;
            }
            let round = answered(&things, memory, &glimpse, ask)?;
            things = round
                .iter()
                .filter_map(|asked| {
                    let frame = asked.answer.get("frame").and_then(bounds_of)?;
                    let is_it = frame != self.view && contains(&frame, asked.thing.center());
                    is_it.then(|| left_over(asked.thing, frame))
                })
                .flatten()
                .collect();
            self.hear(round.iter().map(|asked| asked.answer.clone()).collect());
            heard.extend(round);
        }
        *memory = Memory::of(glimpse, heard);
        Ok(())
    }

    fn questions(&self, sweep: &Sweep) -> Vec<Spot> {
        let Bounds {
            x,
            y,
            width,
            height,
        } = self.view;
        let mut asked = Vec::new();
        for share in sweep.across {
            let across = x + width * share / 100;
            let mut down = y + EDGE;
            while down < y + height {
                let spot = (across, down);
                if !self.is_known(spot) && !self.covers.iter().any(|it| contains(it, spot)) {
                    asked.push(spot);
                }
                down += sweep.down;
            }
        }
        asked
    }

    fn hear(&mut self, answers: Vec<Value>) {
        for answer in answers {
            let Some(mark) = marked(&answer) else {
                continue;
            };
            if mark.bounds != self.view && !self.known.contains(&mark) {
                self.found.push((mark.bounds, answer));
                self.known.push(mark);
            }
        }
    }

    fn put_into(mut self, page: &mut Value) {
        self.found.sort_by_key(|(bounds, _)| (bounds.y, bounds.x));
        let view = web_view_in(page).and_then(Value::as_object_mut);
        let inside = view.map(|view| {
            view.entry("children")
                .or_insert_with(|| Value::Array(Vec::new()))
        });
        if let Some(Value::Array(inside)) = inside {
            inside.extend(self.found.into_iter().map(|(_, element)| element));
        }
    }
}

#[cfg(test)]
mod tests {
    use std::cell::RefCell;

    use image::{Rgb, RgbImage};
    use serde_json::json;

    use super::*;

    fn element(kind: &str, name: &str, [x, y, width, height]: [i32; 4]) -> Value {
        json!({
            "type": kind,
            "AXLabel": name,
            "frame": { "x": x, "y": y, "width": width, "height": height },
            "children": [],
        })
    }

    fn safari() -> Value {
        let mut view = element("Group", "", [0, 0, 200, 300]);
        view["AXUniqueId"] = json!(WEB_VIEW);
        let bar = element("Button", "Back", [10, 260, 40, 30]);
        let mut app = element("Application", "Safari", [0, 0, 200, 300]);
        app["children"] = json!([view, bar]);
        json!([app])
    }

    #[test]
    fn only_what_is_drawn_is_asked_about_and_neighbours_are_found_too() {
        let label: [i32; 4] = [10, 20, 60, 14];
        let field = [74, 18, 100, 18];
        let button = [10, 60, 80, 20];
        let mut picture = RgbImage::from_pixel(200, 300, Rgb([255; 3]));
        for [x, y, width, height] in [label, field, button, [12, 264, 30, 20]] {
            for (across, down) in (y..y + height).flat_map(|y| (x..x + width).map(move |x| (x, y)))
            {
                let shade = if (across + down) % 3 == 0 { 40 } else { 200 };
                picture.put_pixel(
                    across.cast_unsigned(),
                    down.cast_unsigned(),
                    Rgb([shade; 3]),
                );
            }
        }
        let on_the_page = [
            element("StaticText", "Passenger", label),
            element("TextField", "Name", field),
            element("Button", "Add a ticket", button),
        ];
        let asked = RefCell::new(Vec::new());
        let ask = |spots: &[Spot]| {
            asked.borrow_mut().extend_from_slice(spots);
            let answer = |spot: &Spot| {
                let there = on_the_page.iter().find(|element| {
                    let frame = element.get("frame").and_then(bounds_of);
                    frame.is_some_and(|frame| contains(&frame, *spot))
                });
                there
                    .cloned()
                    .unwrap_or(element("Group", "", [0, 0, 200, 300]))
            };
            Ok(spots.iter().map(answer).collect())
        };
        let mut memory = Memory::default();
        let mut read = |picture: &RgbImage| {
            let mut page = safari();
            let glimpse = Glimpse::of(picture.clone());
            read_the_web_page(&mut page, &mut memory, |_| Some(glimpse), ask);
            let names = children(&page[0]["children"][0]).iter();
            let names = names.filter_map(|element| element["AXLabel"].as_str().map(str::to_owned));
            (names.collect::<Vec<_>>(), asked.take().len())
        };
        let all = ["Name", "Passenger", "Add a ticket"]
            .map(str::to_owned)
            .to_vec();

        assert_eq!(
            read(&picture),
            (all.clone(), 3),
            "neither the toolbar nor the blank"
        );
        assert_eq!(read(&picture), (all.clone(), 0), "nothing has changed");
        picture.put_pixel(30, 66, Rgb([0, 0, 255]));
        assert_eq!(read(&picture), (all, 1), "only the button looks different");
    }
}
