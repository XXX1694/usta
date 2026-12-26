use gpui_kit::{Bounds, Pixels, point, size};

pub fn down_and_across(from: Bounds<Pixels>, to: Bounds<Pixels>, share: f32) -> Bounds<Pixels> {
    let between = |one: Pixels, other: Pixels, share: f32| one + (other - one) * share;
    let (across, down) = (share.powi(3), 1.0 - (1.0 - share).powi(3));
    Bounds::new(
        point(
            between(from.left(), to.left(), across),
            between(from.top(), to.top(), down),
        ),
        size(
            between(from.size.width, to.size.width, share),
            between(from.size.height, to.size.height, share),
        ),
    )
}

#[cfg(test)]
mod tests {
    use gpui_kit::px;

    use super::*;

    #[test]
    fn a_picture_goes_down_beside_the_text_before_it_goes_across_under_it() {
        let phone = Bounds::new(point(px(600.), px(330.)), size(px(110.), px(18.)));
        let tile = Bounds::new(point(px(56.), px(540.)), size(px(56.), px(56.)));
        assert_eq!(down_and_across(phone, tile, 0.), phone);
        assert_eq!(down_and_across(phone, tile, 1.), tile);
        let (edge_of_the_text, line) = (px(424.), px(515.));
        for step in 0..=100 {
            let at = down_and_across(phone, tile, step as f32 / 100.);
            let is_over_the_text = at.left() < edge_of_the_text;
            assert!(!is_over_the_text || at.top() > line, "{step}: {at:?}");
        }
    }
}
