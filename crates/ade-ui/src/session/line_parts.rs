use std::panic::Location;

use ade_core::EventId;
use gpui_kit::base::TestTextExt as _;
use gpui_kit::component::h_flex;
use gpui_kit::prelude::*;
use gpui_kit::{
    AnyElement, App, AvailableSpace, Bounds, Element, ElementId, GlobalElementId,
    InspectorElementId, LayoutId, Pixels, SharedString, Size, Style, TestSupportExt, Window, div,
    point, relative, size,
};

use crate::ids;
use crate::tip;
use crate::tokens::{sheet, space};

const BETWEEN: &str = ", ";

pub(super) fn seen(parts: Vec<String>, text: &str) -> Vec<String> {
    let Some(from) = parts.join(BETWEEN).find(text) else {
        return Vec::new();
    };
    let to = from + text.len();
    let mut starts = 0;
    let within = parts.into_iter().filter_map(|part| {
        let (start, end) = (starts, starts + part.len());
        starts = end + BETWEEN.len();
        let (start_seen, end_seen) = (start.max(from), end.min(to));
        (start_seen < end_seen).then(|| part[start_seen - start..end_seen - start].to_owned())
    });
    within.collect()
}

struct InOneLine {
    parts: Vec<AnyElement>,
    after: AnyElement,
}

struct Wide {
    parts: Vec<Size<Pixels>>,
    after: Size<Pixels>,
}

fn how_many_fit(parts: &[Pixels], room: Pixels) -> usize {
    let mut taken = Pixels::ZERO;
    let fits = parts.iter().take_while(|part| {
        taken += **part;
        taken <= room
    });
    fits.count()
}

impl Element for InOneLine {
    type RequestLayoutState = Wide;
    type PrepaintState = ();

    fn id(&self) -> Option<ElementId> {
        None
    }

    fn source_location(&self) -> Option<&'static Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, Wide) {
        let free = size(AvailableSpace::MaxContent, AvailableSpace::MaxContent);
        let mut wide = |it: &mut AnyElement| it.layout_as_root(free, window, cx);
        let after = wide(&mut self.after);
        let parts: Vec<Size<Pixels>> = self.parts.iter_mut().map(wide).collect();
        let all = parts.iter().fold(after.width, |all, it| all + it.width);
        let style = Style {
            size: size(all.ceil().into(), relative(1.).into()),
            min_size: size(Pixels::ZERO.into(), Pixels::ZERO.into()),
            ..Style::default()
        };
        (window.request_layout(style, [], cx), Wide { parts, after })
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        wide: &mut Wide,
        window: &mut Window,
        cx: &mut App,
    ) {
        let room = (bounds.size.width - wide.after.width).max(Pixels::ZERO);
        let widths: Vec<Pixels> = wide.parts.iter().map(|part| part.width).collect();
        let shown = how_many_fit(&widths, room).max(1);
        if let Some((first, part)) = self.parts.first_mut().zip(wide.parts.first_mut())
            && part.width > room
        {
            let held = size(room.into(), AvailableSpace::MaxContent);
            *part = first.layout_as_root(held, window, cx);
        }
        let middle = |tall: Pixels| bounds.top() + (bounds.size.height - tall) / 2.;
        let mut left = bounds.left();
        for (at, (part, its)) in self.parts.iter_mut().zip(&wide.parts).enumerate() {
            let top = match at < shown {
                true => middle(its.height),
                false => bounds.bottom(),
            };
            part.prepaint_at(point(left, top), window, cx);
            left += match at < shown {
                true => its.width,
                false => Pixels::ZERO,
            };
        }
        let after = point(left, middle(wide.after.height));
        self.after.prepaint_at(after, window, cx);
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        _: &mut Wide,
        (): &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        for part in &mut self.parts {
            part.paint(window, cx);
        }
        self.after.paint(window, cx);
    }
}

pub(super) fn drawn(
    key: EventId,
    parts: Vec<String>,
    whole: String,
    after: impl IntoIterator<Item = AnyElement>,
) -> AnyElement {
    let whole = SharedString::from(whole);
    let told = whole.clone();
    let parts = parts.into_iter().enumerate().map(|(at, part)| {
        let part = SharedString::from(match at {
            0 => part,
            _ => format!("{BETWEEN}{part}"),
        });
        div()
            .max_w_full()
            .truncate()
            .child(part.clone())
            .test_text(part)
            .into_any_element()
    });
    let after = after.into_iter().map(|it| div().pl(space::S2).child(it));
    let line = InOneLine {
        parts: parts.collect(),
        after: h_flex().children(after).into_any_element(),
    };
    h_flex()
        .id(ids::row_parts(key))
        .min_w_0()
        .h(sheet::ENTRY)
        .overflow_hidden()
        .aria_label(whole)
        .child(line)
        .tooltip(tip::shown(told))
        .test_support()
        .into_any_element()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_part_stands_whole_or_not_at_all() {
        let px = gpui_kit::px;
        let parts = [px(100.), px(80.), px(60.)];
        let fit = |room: f32| how_many_fit(&parts, px(room));
        assert_eq!([fit(240.), fit(239.), fit(180.), fit(99.)], [3, 2, 2, 0]);
    }

    #[test]
    fn the_parts_of_a_line_follow_what_the_sign_left_of_it() {
        let parts = || vec!["Edited 2 files".to_owned(), "ran 1 command".to_owned()];
        let left = |text| seen(parts(), text);
        assert_eq!(left("Edited 2 files, ran 1 command"), parts());
        assert_eq!(left("2 files, ran 1 command"), ["2 files", "ran 1 command"]);
        assert_eq!(left("Edited 2 files, ran 1"), ["Edited 2 files", "ran 1"]);
        assert!(left("something else").is_empty());
    }
}
