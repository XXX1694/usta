use crate::chart::scale::exact;
use crate::model::{Body, Chart, Diagram, Drawing, Form, Heads, Sequence, Step, Timeline};

const LONGEST: usize = 1_600;

pub fn spoken(drawing: &Drawing) -> String {
    let told = match &drawing.body {
        Body::Diagram(diagram) => of_diagram(diagram),
        Body::Sequence(sequence) => of_sequence(sequence),
        Body::Timeline(timeline) => of_timeline(timeline),
        Body::Chart(chart) => of_chart(chart),
        Body::Picture(_) => String::new(),
    };
    let parts = [drawing.title.as_str(), drawing.says.as_str(), &told];
    let whole = parts
        .into_iter()
        .map(|part| part.trim().trim_end_matches('.'))
        .filter(|part| !part.is_empty())
        .collect::<Vec<_>>()
        .join(". ");
    if whole.chars().count() <= LONGEST {
        return whole;
    }
    whole.chars().take(LONGEST - 1).collect::<String>() + "…"
}

fn with(name: String, more: &str, mark: &str) -> String {
    if more.is_empty() {
        name
    } else {
        format!("{name}{mark}{more}")
    }
}

fn of_diagram(diagram: &Diagram) -> String {
    let name = |at: usize| {
        let node = &diagram.nodes[at];
        match node.look {
            crate::model::Look::Start => "start",
            crate::model::Look::End => "end",
            _ => node.name.as_str(),
        }
    };
    let mut parts: Vec<String> = diagram
        .groups
        .iter()
        .enumerate()
        .filter_map(|(ix, group)| {
            let inside: Vec<&str> = (0..diagram.nodes.len())
                .filter(|node| diagram.nodes[*node].group == Some(ix))
                .map(name)
                .collect();
            (!inside.is_empty()).then(|| format!("{}: {}", group.name, inside.join(", ")))
        })
        .collect();
    parts.extend(diagram.edges.iter().map(|edge| {
        let mark = match edge.heads {
            Heads::End => "→",
            Heads::Start => "←",
            Heads::Both => "↔",
            Heads::Neither => "–",
        };
        with(
            format!("{} {mark} {}", name(edge.from), name(edge.to)),
            &edge.label,
            ": ",
        )
    }));
    let alone: Vec<&str> = (0..diagram.nodes.len())
        .filter(|at| diagram.nodes[*at].group.is_none())
        .filter(|at| {
            !diagram
                .edges
                .iter()
                .any(|it| it.from == *at || it.to == *at)
        })
        .map(name)
        .collect();
    if !alone.is_empty() {
        parts.push(alone.join(", "));
    }
    parts.join("; ")
}

fn of_sequence(sequence: &Sequence) -> String {
    let name = |at: &usize| sequence.actors[*at].name.as_str();
    let steps = sequence.steps.iter().filter_map(|step| match step {
        Step::Message { from, to, text, .. } => {
            Some(with(format!("{} → {}", name(from), name(to)), text, ": "))
        }
        Step::Note { text, .. } => Some(text.clone()),
        Step::Open { word, text } => Some(with(word.clone(), text, " ")),
        Step::Else { text } => Some(with("else".to_owned(), text, " ")),
        Step::Close => None,
    });
    steps.collect::<Vec<_>>().join("; ")
}

fn of_timeline(timeline: &Timeline) -> String {
    let moments = timeline.moments.iter().map(|moment| {
        let name = with(moment.name.clone(), &moment.note, ", ");
        if moment.when.is_empty() {
            name
        } else {
            format!("{} {name}", moment.when)
        }
    });
    moments.collect::<Vec<_>>().join("; ")
}

const FEW: usize = 12;

fn of_chart(chart: &Chart) -> String {
    let unit = chart.y.unit.as_str();
    let count = chart.count();
    let told = chart.series.iter().map(|series| {
        let name = if series.name.is_empty() {
            chart.y.name.clone()
        } else {
            series.name.clone()
        };
        let known: Vec<(usize, f64)> = series
            .values
            .iter()
            .enumerate()
            .filter_map(|(ix, value)| Some((ix, (*value)?)))
            .collect();
        let place = |ix: usize| match (chart.form, series.at.get(ix)) {
            (Form::Scatter, Some(x)) => exact(*x, &chart.x.unit),
            _ => chart.label(ix),
        };
        let say = |(ix, value): &(usize, f64)| format!("{} {}", place(*ix), exact(*value, unit));
        if count <= FEW {
            let all: Vec<String> = known.iter().map(say).collect();
            return with(name, &all.join(", "), ": ");
        }
        let by_value = |one: &&(usize, f64), other: &&(usize, f64)| one.1.total_cmp(&other.1);
        let ends = [
            ("from", known.first()),
            ("to", known.last()),
            ("least", known.iter().min_by(by_value)),
            ("most", known.iter().max_by(by_value)),
        ];
        let all: Vec<String> = ends
            .iter()
            .filter_map(|(word, end)| Some(format!("{word} {}", say((*end)?))))
            .collect();
        with(name, &all.join(", "), ": ")
    });
    let limits = chart
        .limits
        .iter()
        .map(|limit| format!("{} {}", limit.name, exact(limit.value, unit)));
    told.chain(limits).collect::<Vec<_>>().join("; ")
}
