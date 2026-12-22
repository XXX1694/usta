use serde_json::Value;

use super::hollow::{QUESTION, answers_in};
use super::ui::{IDENTIFIER, NAMES, VALUES, bounds_of, first_said, is_group, said};
use crate::error::DeviceError;
use crate::tree::Bounds;

const WEB_VIEW: &str = "WebView";
const EDGE: i32 = 6;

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
    view: Bounds,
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
    ask: impl Fn(&str) -> Result<String, DeviceError>,
) {
    let Some(mut web) = WebPage::shown_in(page) else {
        return;
    };
    for sweep in &SWEEPS {
        let asked = web.questions(sweep);
        if asked.is_empty() {
            continue;
        }
        match ask(&asked) {
            Ok(answers) => web.hear(&answers),
            Err(error) => {
                tracing::debug!(%error, "axe could not read the web page");
                break;
            }
        }
    }
    web.put_into(page);
}

impl WebPage {
    fn shown_in(page: &Value) -> Option<Self> {
        let roots = match page {
            Value::Array(roots) => roots.as_slice(),
            single => std::slice::from_ref(single),
        };
        let (mut view, mut known) = (None, Vec::new());
        for root in roots {
            walk(root, &mut |element| {
                if is_web_view(element) {
                    view = view.or_else(|| element.get("frame").and_then(bounds_of));
                }
                known.extend(marked(element));
            });
        }
        Some(Self {
            view: view.filter(|view| !view.is_empty())?,
            known,
            found: Vec::new(),
        })
    }

    fn is_known(&self, (x, y): (i32, i32)) -> bool {
        self.found.iter().any(|(bounds, _)| {
            (bounds.x..bounds.x + bounds.width).contains(&x)
                && (bounds.y..bounds.y + bounds.height).contains(&y)
        })
    }

    fn questions(&self, sweep: &Sweep) -> String {
        let Bounds {
            x,
            y,
            width,
            height,
        } = self.view;
        let mut asked = String::new();
        for share in sweep.across {
            let across = x + width * share / 100;
            let mut down = y + EDGE;
            while down < y + height {
                if !self.is_known((across, down)) {
                    asked.push_str(&format!("{QUESTION} --point {across},{down}\n"));
                }
                down += sweep.down;
            }
        }
        asked
    }

    fn hear(&mut self, answers: &str) {
        for answer in answers_in(answers) {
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
