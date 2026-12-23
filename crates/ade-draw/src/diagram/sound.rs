use crate::model::{Diagram, Edge, Look};

pub(super) fn sound(diagram: &Diagram) -> Diagram {
    let mut sound = diagram.clone();
    for (ix, node) in sound.nodes.iter_mut().enumerate() {
        let leaves = diagram.edges.iter().any(|edge| edge.from == ix);
        let comes = diagram.edges.iter().any(|edge| edge.to == ix);
        let name = match node.look {
            Look::Start if comes => "Start",
            Look::End if leaves => "End",
            _ => continue,
        };
        node.look = Look::Round;
        if node.name.is_empty() {
            node.name = name.to_owned();
        }
    }
    let mut turns: Vec<Option<usize>> = vec![None; sound.nodes.len()];
    let mut kept: Vec<Edge> = Vec::with_capacity(sound.edges.len());
    for edge in sound.edges {
        if edge.from != edge.to {
            kept.push(edge);
        } else if let Some(first) = turns[edge.from] {
            if !edge.label.is_empty() {
                let label = &mut kept[first].label;
                let comma = if label.is_empty() { "" } else { ", " };
                *label = format!("{label}{comma}{}", edge.label);
            }
        } else {
            turns[edge.from] = Some(kept.len());
            kept.push(edge);
        }
    }
    sound.edges = kept;
    sound
}

pub(super) fn is_empty(diagram: &Diagram, pen: usize) -> bool {
    !diagram.nodes.iter().any(|node| {
        let mut at = node.group;
        while let Some(own) = at {
            if own == pen {
                return true;
            }
            at = diagram.groups[own].parent;
        }
        false
    })
}
