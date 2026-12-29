use ade_core::{Cause, Trouble, time};
use ade_words as say;

use crate::bar::cell::{Cell, Run, Sign, Turn, What};
use crate::bar::facts::{Goes, InTheWay, Port, Queue, Reading, Services, Spot};
use crate::trouble::{Told, told};

pub(in crate::bar) fn told_of(what: &InTheWay) -> Told {
    match what {
        InTheWay::App(fault) => fault.told(),
        InTheWay::Offline => told(&Trouble::new(Cause::Offline), time::now()),
    }
}

pub(super) fn in_the_way(what: &InTheWay) -> Cell {
    let Told { headline, advice } = told_of(what);
    let sign = match what {
        InTheWay::App(fault) => Sign::Fault(fault.sign),
        InTheWay::Offline => Sign::Offline,
    };
    let spoken = format!("{headline}. {advice}");
    Cell::new(
        What::Fault,
        vec![Run::bright(headline).signed(sign)],
        spoken,
    )
    .tells([advice])
}

pub(super) fn services(services: &Services) -> Cell {
    let text = say::bar::services_up(services.all, services.up);
    let down = services.down.join(", ");
    let tip = (!services.down.is_empty()).then(|| say::bar::not_running(down));
    let spoken = match &tip {
        Some(tip) => format!("{text}. {tip}"),
        None => text.clone(),
    };
    match services.is_trouble {
        true => {
            let run = Run::bright(text).signed(Sign::Failed);
            Cell::new(What::Services, vec![run], spoken).tells(tip)
        }
        false => Cell::new(What::Services, vec![Run::quiet(text)], spoken)
            .tells(tip)
            .goes(Turn::Services),
    }
}

pub(super) fn port(port: &Port) -> Cell {
    let shown = Run::quiet(format!(":{}", port.number));
    let tip = say::bar::page_of_the_app(&port.place);
    Cell::new(What::Port, vec![shown], &*tip)
        .tells([tip.clone()])
        .goes(Turn::Port)
}

pub(super) fn queue(queue: &Queue) -> Cell {
    let next = queue.next.as_ref().map(say::bar::next_one);
    let in_trouble = |text: String| {
        let tip = [queue.told.clone()].into_iter().chain(next.clone());
        let spoken = format!("{text}. {}", queue.told);
        Cell::new(What::Queue, vec![Run::bright(text)], spoken).tells(tip)
    };
    match &queue.goes {
        Goes::Paused => in_trouble(say::bar::queue_is_paused().to_owned()),
        Goes::Until(at) => in_trouble(say::bar::queue_waits_until(at)),
        Goes::On => {
            let text = say::bar::in_the_queue(queue.tasks);
            let spoken = match &next {
                Some(next) => format!("{text}. {next}"),
                None => text.clone(),
            };
            Cell::new(What::Queue, vec![Run::quiet(text)], spoken)
                .tells(next)
                .goes(Turn::Queue)
        }
    }
}

pub(super) fn missed(missed: usize) -> Option<Cell> {
    (missed > 0).then(|| {
        let text = say::sidebar::missed(missed);
        Cell::new(What::Missed, vec![Run::quiet(&*text)], &*text)
    })
}

pub(super) fn server(reading: &Reading) -> Option<Cell> {
    let server = reading.server.as_ref()?;
    let cell = match reading.errors {
        0 => Cell::new(What::Server, vec![Run::quiet(server)], server).goes(Turn::Server),
        errors => {
            let whole = say::bar::errors_of_the_code(errors, server);
            let short = Run::bright(say::bar::so_many_errors(errors));
            Cell::new(What::Server, vec![Run::bright(&whole)], &*whole)
                .shorter(Turn::Server, vec![short])
        }
    };
    Some(cell.tells(reading.first_error.clone()))
}

pub(super) fn place(reading: &Reading) -> Option<Cell> {
    let Spot { line, column } = reading.place?;
    let tip = say::bar::place_in_the_file(line, column);
    let mode = reading.mode.iter().map(Run::bright);
    let place = Run::quiet(format!("{line}:{column}"));
    let shown = mode.chain([place]).collect();
    let cell = Cell::new(What::Place, shown, &*tip)
        .tells([tip.clone()])
        .goes(Turn::Place);
    Some(cell)
}
