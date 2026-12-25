use gpui_kit::component::v_flex;
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App, Entity, Global};
use serde_json::{Value, json};

use crate::drawing::{Plate, Sheet, room_for};
use crate::ids;
use crate::tokens::{sheet, space};

struct Samples(Vec<Entity<Plate>>);

impl Global for Samples {}

fn samples() -> [Value; 6] {
    [
        json!({
            "title": "A flow", "says": "The one path that matters is turquoise.",
            "body": { "is": "diagram", "direction": "right",
                "nodes": [
                    { "name": "App", "kind": "device" },
                    { "name": "API", "note": "axum", "kind": "service" },
                    { "name": "Paid?", "look": "choice" },
                    { "name": "Orders", "kind": "database", "matters": true },
                    { "name": "Card declined", "look": "round" }
                ],
                "edges": [
                    { "from": 0, "to": 1, "label": "order" }, { "from": 1, "to": 2 },
                    { "from": 2, "to": 3, "label": "yes", "matters": true },
                    { "from": 2, "to": 4, "label": "no", "dashed": true }
                ] },
        }),
        json!({
            "title": "Classes", "says": "A box with its lines.",
            "body": { "is": "diagram", "style": "classes",
                "nodes": [
                    { "name": "Money", "lines": ["amount: i64", "currency: Currency", "split(n) -> Vec<Money>"] },
                    { "name": "Expense", "lines": ["id: Uuid", "paid_by: Person"] }
                ],
                "edges": [{ "from": 1, "to": 0, "label": "has" }] },
        }),
        json!({
            "title": "Bars", "says": "One label matters, the rest steps back.",
            "body": { "is": "chart", "form": "bar", "y": { "name": "Lines of code" },
                "labels": ["ade-ui", "ade-devices", "ade-mcp", "ade-core", "ade-bridge"],
                "series": [{ "values": [68833, 21450, 12300, 9800, 8450] }], "matters": "ade-ui" },
        }),
        json!({
            "title": "Stacked", "says": "Four colours at most, then one grey.",
            "body": { "is": "chart", "form": "stacked", "y": { "name": "Tests" },
                "labels": ["core", "bridge", "git", "mcp"],
                "series": [
                    { "name": "Unit", "values": [120, 90, 40, 55] },
                    { "name": "Integration", "values": [60, 85, 22, 70] },
                    { "name": "Live", "values": [0, 4, 2, 14] }
                ] },
        }),
        json!({
            "title": "Lines", "says": "Names stand at the ends.",
            "body": { "is": "chart", "form": "line", "y": { "name": "Share of sessions", "unit": "%" },
                "labels": ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug"],
                "series": [
                    { "name": "iOS", "values": [42, 43, 44, 46, 47, 49, 51, 52] },
                    { "name": "Android", "values": [38, 37, 37, 36, 35, 33, 32, 31] },
                    { "name": "Web", "values": [20, 20, 19, 18, 18, 18, 17, 17] }
                ] },
        }),
        json!({
            "title": "Parts of a whole", "says": "A bar, never a pie.",
            "body": { "is": "chart", "form": "share", "y": { "name": "A turn of an agent", "unit": "min" },
                "labels": ["Reading", "Editing", "Commands", "Checks", "Other"],
                "series": [{ "values": [34, 22, 18, 9, 2] }] },
        }),
    ]
}

pub(super) fn set_up(cx: &mut App) {
    let room = room_for(sheet::MEASURE.px());
    let plates = samples()
        .iter()
        .enumerate()
        .filter_map(|(at, value)| {
            let sheet = Sheet::read(value)?;
            let id = ids::drawn_block(&ids::DRAWING.into(), at);
            let plate = cx.new(|cx| Plate::new(id, sheet, false, cx));
            plate.update(cx, |plate, cx| plate.fit(room, cx));
            Some(plate)
        })
        .collect();
    cx.set_global(Samples(plates));
}

pub(super) fn drawings(cx: &App) -> AnyElement {
    let plates = cx.try_global::<Samples>().map(|samples| samples.0.clone());
    v_flex()
        .w(sheet::MEASURE)
        .gap(space::S12)
        .children(plates.into_iter().flatten())
        .into_any_element()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_sample_is_a_drawing() {
        assert!(samples().iter().all(|value| Sheet::read(value).is_some()));
    }
}
