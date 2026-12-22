mod chart;
mod diagram;
mod fields;

use serde_json::Value;

use crate::model::{Body, Drawing};
use crate::picture;
use fields::{Fields, slug};

pub const DIAGRAM: &str = "draw_diagram";
pub const CHART: &str = "draw_chart";
pub const PICTURE: &str = "draw_picture";
pub const TOOLS: [&str; 3] = [DIAGRAM, CHART, PICTURE];

const LONGEST_KEY: usize = 64;
const LONGEST_TITLE: usize = 120;
const LONGEST_SAYS: usize = 400;

#[derive(Clone, Debug, PartialEq)]
pub struct Wish {
    pub key: String,
    pub drawing: Drawing,
    pub notes: Vec<String>,
}

pub type Files<'a> = &'a dyn Fn(&str) -> Result<String, String>;

pub fn read(tool: &str, arguments: &Value, files: Files<'_>) -> Result<Wish, String> {
    let fields = Fields::of(arguments)?;
    let title = fields.line(&["title", "name"], LONGEST_TITLE)?;
    let says = fields.line(&["caption", "sentence", "description"], LONGEST_SAYS)?;
    let mut notes = Vec::new();
    let body = match tool {
        DIAGRAM => diagram::read(&fields, &mut notes)?,
        CHART => Body::Chart(chart::read(&fields, files, &mut notes)?),
        PICTURE => drawn(&fields, &mut notes)?,
        _ => return Err(format!("There is no drawing tool {tool}.")),
    };
    let named = fields.line(&["id"], LONGEST_KEY)?;
    let key = slug(if named.is_empty() { &title } else { &named });
    if key.is_empty() {
        return Err("Give the drawing an id, for example “architecture”.".to_owned());
    }
    Ok(Wish {
        key,
        drawing: Drawing { title, says, body },
        notes,
    })
}

fn drawn(fields: &Fields<'_>, notes: &mut Vec<String>) -> Result<Body, String> {
    let source = fields
        .text(&["svg", "source"])
        .ok_or("Pass the picture as svg.")?;
    let cleaned = picture::clean(source).map_err(|why| why.to_string())?;
    if !cleaned.left_out.is_empty() {
        notes.push(format!("Left out: {}.", cleaned.left_out.join(", ")));
    }
    if cleaned.is_dark {
        notes.push(
            "Most of it is dark, and the page is black: draw it again with light strokes and \
             fills, for example #ededed, #9b9b9b and #2ddcc8."
                .to_owned(),
        );
    }
    Ok(Body::Picture(cleaned.picture))
}
