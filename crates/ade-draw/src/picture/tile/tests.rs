use crate::picture::{clean, painted_on_at_most};

const EXAMPLE: &str = "patternUnits=\"userSpaceOnUse\" width=\"8\" height=\"8\"";

fn bar(sized: &str, around: &str) -> String {
    format!(
        "<svg viewBox=\"0 0 600 200\"><defs><pattern id=\"stripe\" {sized}><rect width=\"0.025\" \
         height=\"1\" fill=\"#2ddcc8\"/></pattern></defs><rect x=\"40\" y=\"90\" width=\"520\" \
         height=\"36\" rx=\"6\" fill=\"#141414\" stroke=\"#4a4a4a\"/><g {around}><rect x=\"40\" \
         y=\"90\" width=\"333\" height=\"36\" rx=\"6\" fill=\"url(#stripe)\"/></g></svg>"
    )
}

fn why(svg: &str) -> String {
    match clean(svg) {
        Err(unclean) => unclean.0,
        Ok(_) => panic!("drawn: {svg}"),
    }
}

#[test]
fn the_refusal_of_a_pattern_sized_by_its_shape_ends_with_an_example_to_copy() {
    let in_box_units = "width=\"0.05\" height=\"1\" patternContentUnits=\"objectBoundingBox\"";
    let said = why(&bar(in_box_units, ""));
    assert!(said.starts_with("A pattern needs patternUnits"), "{said}");
    assert!(said.ends_with(&format!("{EXAMPLE}>.")), "{said}");
    let copied = bar(EXAMPLE, "");
    assert!(clean(&copied).is_ok(), "{:?}", clean(&copied).err());
}

#[test]
fn a_tile_smaller_than_a_pixel_is_refused_and_not_lost_without_a_word() {
    let own = "patternUnits=\"userSpaceOnUse\"";
    let content = "patternContentUnits=\"objectBoundingBox\"";
    let laziest = format!("{own} width=\"0.05\" height=\"1\" {content}");
    let said = why(&bar(&laziest, ""));
    assert!(said.contains("smaller than a pixel"), "{said}");
    assert!(said.ends_with("width=\"8\" height=\"8\"."), "{said}");
    for (name, sized, around) in [
        ("no width and no height", own.to_owned(), ""),
        ("no height", format!("{own} width=\"8\""), ""),
        (
            "a width of nothing",
            format!("{own} width=\"0\" height=\"8\""),
            "",
        ),
        (
            "under half a unit",
            format!("{own} width=\"0.4\" height=\"8\""),
            "",
        ),
        (
            "a percent of a percent",
            format!("{own} width=\"0.01%\" height=\"8\""),
            "",
        ),
        (
            "too little even when enlarged",
            format!("{own} width=\"0.05\" height=\"8\" patternTransform=\"scale(4)\""),
            "transform=\"scale(2)\"",
        ),
    ] {
        let said = why(&bar(&sized, around));
        assert!(said.contains("smaller than a pixel"), "{name}: {said}");
    }
    for (name, sized, around) in [
        (
            "half a unit",
            format!("{own} width=\"0.5\" height=\"0.5\""),
            "",
        ),
        (
            "enlarged by its own transform",
            format!("{own} width=\"0.05\" height=\"1\" patternTransform=\"scale(20)\""),
            "",
        ),
        (
            "enlarged by the group around it",
            format!("{own} width=\"0.05\" height=\"1\""),
            "transform=\"scale(10)\"",
        ),
        ("a percent", format!("{own} width=\"2%\" height=\"8\""), ""),
    ] {
        let found = clean(&bar(&sized, around));
        assert!(found.is_ok(), "{name}: {:?}", found.err());
    }
}

#[test]
fn a_picture_kept_with_a_tile_under_a_pixel_stays_a_picture() {
    let kept = |sized: &str| {
        format!(
            "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"600\" height=\"200\" viewBox=\"0 0 \
             600 200\" fill=\"#ededed\"><pattern id=\"stripe\" patternUnits=\"userSpaceOnUse\" \
             {sized}><rect width=\"3\" height=\"8\"/></pattern><rect width=\"333\" height=\"36\" \
             fill=\"url(#stripe)\"/><text y=\"160\">about four minutes left</text></svg>"
        )
    };
    let lost_before = kept("width=\"0.05\" height=\"1\"");
    assert!(painted_on_at_most(&lost_before).is_ok());
    assert!(why(&lost_before).contains("smaller than a pixel"));
    let too_large = painted_on_at_most(&kept("width=\"6000\" height=\"6000\""));
    assert!(too_large.unwrap_err().0.contains("larger than the picture"));
}
