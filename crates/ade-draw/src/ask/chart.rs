use serde_json::Value;

use super::Files;
use super::fields::{Fields, number, words};
use crate::model::{Axis, Chart, Form, Limit, Series};
use crate::table::{self, Table};

const SERIES: usize = 8;
const EASY: usize = 4;
const POINTS: usize = 2_000;
const BARS: usize = 60;
const LONGEST: usize = 80;

pub(super) fn read(
    fields: &Fields<'_>,
    files: Files<'_>,
    notes: &mut Vec<String>,
) -> Result<Chart, String> {
    let (form, mut lying) = form_of(&fields.word(&["kind", "type"]))?;
    if fields.get(&["horizontal"]).is_some() {
        lying = Some(fields.is_on(&["horizontal"]));
    }
    let matters = fields.word(&["accent", "matters", "highlight"]);
    let mut chart = Chart {
        form,
        lying,
        x: axis(fields, "x")?,
        y: axis(fields, "y")?,
        labels: labels(fields)?,
        series: series(fields, form)?,
        limits: limits(fields)?,
        matters: (!matters.is_empty()).then_some(matters),
    };
    if let Some(file) = fields.get(&["file", "data"]) {
        from_file(&mut chart, file, files)?;
    }
    check(&mut chart, notes)?;
    Ok(chart)
}

fn form_of(word: &str) -> Result<(Form, Option<bool>), String> {
    Ok(match word {
        "" | "line" => (Form::Line, None),
        "area" => (Form::Area, None),
        "bar" | "bars" | "column" => (Form::Bar, None),
        "horizontal" | "horizontal_bar" => (Form::Bar, Some(true)),
        "stacked" | "stacked_bar" => (Form::Stacked, None),
        "scatter" | "points" => (Form::Scatter, None),
        "parts" | "pie" | "donut" | "share" => (Form::Share, None),
        other => {
            return Err(format!(
                "There is no kind “{other}”. Take line, area, bar, stacked, scatter or parts."
            ));
        }
    })
}

fn axis(fields: &Fields<'_>, name: &str) -> Result<Axis, String> {
    match fields.get(&[name]) {
        Some(Value::String(text)) => Ok(Axis {
            name: text.trim().to_owned(),
            unit: String::new(),
        }),
        Some(value) => {
            let Some(own) = Fields::within(value) else {
                return Ok(Axis::default());
            };
            Ok(Axis {
                name: own.line(&["name", "label", "title"], LONGEST)?,
                unit: own.line(&["unit"], 12)?,
            })
        }
        None => Ok(Axis::default()),
    }
}

fn labels(fields: &Fields<'_>) -> Result<Vec<String>, String> {
    let mut list = fields.list(&["labels", "categories"])?;
    if list.is_empty()
        && let Some(own) = fields.get(&["x"]).and_then(Fields::within)
    {
        list = own.list(&["labels", "values", "categories"])?;
    }
    Ok(list.iter().map(words).collect())
}

fn series(fields: &Fields<'_>, form: Form) -> Result<Vec<Series>, String> {
    let list = fields.list(&["series"])?;
    let mut series = Vec::with_capacity(list.len());
    for (ix, value) in list.iter().enumerate() {
        let place = ix + 1;
        let Some(own) = Fields::within(value) else {
            return Err(format!("Series {place} must be {{name, values}}."));
        };
        let mut found = Series {
            name: own.line(&["name", "label"], LONGEST)?,
            ..Series::default()
        };
        let points = own.list(&["points"])?;
        let values = own.list(&["values", "data"])?;
        for (at, point) in points.iter().chain(&values).enumerate() {
            let pair = match point {
                Value::Array(pair) if pair.len() == 2 => Some((&pair[0], &pair[1])),
                Value::Object(pair) => pair.get("x").zip(pair.get("y")),
                _ => None,
            };
            match pair {
                Some((x, y)) => {
                    let x = number(x).ok_or_else(|| {
                        format!("Point {} of series {place} has no number for x.", at + 1)
                    })?;
                    found.at.push(x);
                    found.values.push(number(y));
                }
                None => found.values.push(number(point)),
            }
        }
        if form == Form::Scatter && found.at.len() != found.values.len() {
            return Err(format!("Series {place} needs points: [[x, y], …]."));
        }
        series.push(found);
    }
    Ok(series)
}

fn limits(fields: &Fields<'_>) -> Result<Vec<Limit>, String> {
    let list = fields.list(&["limits", "lines"])?;
    let found = list.iter().filter_map(|value| {
        let own = Fields::within(value)?;
        Some(Limit {
            name: own.word(&["name", "label"]),
            value: own.get(&["value"]).and_then(number)?,
        })
    });
    Ok(found.collect())
}

fn from_file(chart: &mut Chart, value: &Value, files: Files<'_>) -> Result<(), String> {
    let (path, x, columns) = match (value, Fields::within(value)) {
        (Value::String(path), _) => (path.clone(), String::new(), Vec::new()),
        (_, Some(own)) => (
            own.word(&["path", "file"]),
            own.word(&["x"]),
            own.list(&["series", "columns", "y"])?,
        ),
        _ => return Err("file must be {path, x, series}.".to_owned()),
    };
    let table = table::read(&files(&path)?).map_err(|why| format!("{path}: {why}"))?;
    let across = if x.is_empty() { 0 } else { table.column(&x)? };
    let columns: Vec<usize> = if columns.is_empty() {
        let others = 0..table.names.len();
        others
            .filter(|column| *column != across && table.is_numeric(*column))
            .collect()
    } else {
        columns
            .iter()
            .map(|name| table.column(&words(name)))
            .collect::<Result<_, _>>()?
    };
    if columns.is_empty() {
        return Err(format!("{path} has no column of numbers beside its first."));
    }
    fill(chart, &table, across, &columns);
    Ok(())
}

fn fill(chart: &mut Chart, table: &Table, across: usize, columns: &[usize]) {
    let is_scatter = chart.form == Form::Scatter;
    if !is_scatter {
        chart.labels = table.words(across);
    }
    if chart.x.name.is_empty() && is_scatter {
        chart.x.name = table.names[across].clone();
    }
    if chart.y.name.is_empty() && columns.len() == 1 {
        chart.y.name = table.names[columns[0]].clone();
    }
    let places = table.numbers(across);
    chart.series = columns
        .iter()
        .map(|column| {
            let values = table.numbers(*column);
            let name = table.names[*column].clone();
            if !is_scatter {
                return Series {
                    name,
                    values,
                    at: Vec::new(),
                };
            }
            let known = places
                .iter()
                .zip(values)
                .filter_map(|(x, y)| Some(((*x)?, y)));
            let (at, values) = known.unzip();
            Series { name, values, at }
        })
        .collect();
}

fn check(chart: &mut Chart, notes: &mut Vec<String>) -> Result<(), String> {
    let known = chart.series.iter().flat_map(|series| &series.values);
    if known.flatten().next().is_none() {
        return Err("Pass series with numbers, or a CSV file of the project as file.".to_owned());
    }
    let points = chart.series.iter().map(|series| series.values.len()).max();
    let points = points.unwrap_or(0);
    if points > POINTS {
        return Err(format!("{points} points are too many: at most {POINTS}."));
    }
    if matches!(chart.form, Form::Bar | Form::Stacked | Form::Share) && points > BARS {
        return Err(format!(
            "{points} bars are too many: at most {BARS}. Sum them up."
        ));
    }
    if chart.series.len() > SERIES {
        return Err(format!(
            "{} series cannot be told apart: at most {SERIES}.",
            chart.series.len()
        ));
    }
    if chart.series.len() > EASY {
        notes.push(format!(
            "{} series are a lot for one look: from the fifth they share one grey.",
            chart.series.len()
        ));
    }
    if chart.form != Form::Scatter && !chart.labels.is_empty() && chart.labels.len() < points {
        return Err(format!(
            "There are {} labels for {points} values.",
            chart.labels.len()
        ));
    }
    if chart.series.len() == 1 && chart.y.name.is_empty() {
        chart.y.name = chart.series[0].name.clone();
    }
    Ok(())
}
