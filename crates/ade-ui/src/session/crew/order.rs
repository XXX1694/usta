use ade_core::EventId;

pub(super) type Launched = (EventId, Option<EventId>);

fn follow(at: usize, all: &[Launched], order: &mut Vec<usize>) {
    if order.contains(&at) {
        return;
    }
    order.push(at);
    let lead = all[at].0;
    let own = all.iter().enumerate();
    let own = own.filter(|(_, (_, by))| *by == Some(lead));
    for (next, _) in own {
        follow(next, all, order);
    }
}

pub(super) fn under_their_leads(all: &[Launched]) -> Vec<usize> {
    let mut order = Vec::with_capacity(all.len());
    for (at, (_, by)) in all.iter().enumerate() {
        let has_a_lead_here = by.is_some_and(|by| all.iter().any(|(key, _)| *key == by));
        if !has_a_lead_here {
            follow(at, all, &mut order);
        }
    }
    for at in 0..all.len() {
        follow(at, all, &mut order);
    }
    order
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_agent_stands_under_the_one_that_sent_it() {
        let keys: [EventId; 6] = std::array::from_fn(|_| EventId::new());
        let [first, second, writer, of_first, of_second, of_theirs] = keys;
        let elsewhere = Some(EventId::new());
        let all = [
            (first, elsewhere),
            (second, elsewhere),
            (writer, None),
            (of_first, Some(first)),
            (of_second, Some(second)),
            (of_theirs, Some(of_first)),
        ];
        assert_eq!(under_their_leads(&all), [0, 3, 5, 1, 4, 2]);
    }

    #[test]
    fn nobody_is_lost_when_two_name_each_other() {
        let (one, two) = (EventId::new(), EventId::new());
        let all = [(one, Some(two)), (two, Some(one))];
        assert_eq!(under_their_leads(&all), [0, 1]);
    }
}
