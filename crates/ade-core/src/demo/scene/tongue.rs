use ade_words::{Tongue, demo, said_in};

use crate::fact::Line;

type Phrase = fn() -> &'static str;

const KNOWN: [Phrase; 53] = [
    demo::minute_task,
    demo::minute_face_id_on_the_screen,
    demo::minute_step_port,
    demo::minute_step_button,
    demo::minute_step_phone,
    demo::minute_step_tests,
    demo::minute_reads_first,
    demo::minute_four_steps,
    demo::minute_both_are_in,
    demo::minute_does_it_that_way,
    demo::minute_face_id_is_in,
    demo::minute_no_face_id,
    demo::minute_hides_the_button,
    demo::minute_nobody_sees_it,
    demo::minute_shows_and_explains,
    demo::minute_one_tap_leads,
    demo::minute_asks_the_passcode,
    demo::minute_works_everywhere,
    demo::minute_has_a_port,
    demo::minute_button_stands,
    demo::minute_both_ways_work,
    demo::minute_is_approved,
    demo::minute_hired_for_the_port,
    demo::minute_hired_for_the_button,
    demo::minute_hired_for_the_phone,
    demo::minute_hired_for_a_look,
    demo::minute_trips_are_shown,
    demo::minute_trip_totals,
    demo::minute_converts,
    demo::minute_no_payments_yet,
    demo::minute_cover_with_a_test,
    demo::minute_no_second_transfer,
    demo::minute_replays,
    demo::minute_remembers_the_currency,
    demo::minute_widget_refreshes,
    demo::minute_night_refunds,
    demo::minute_night_invoices,
    demo::minute_night_swims,
    demo::line_carrying_on,
    demo::line_reading_the_message,
    demo::line_refused,
    demo::line_waiting_for_answer,
    demo::line_ready_for_review,
    demo::line_done,
    demo::line_replaying,
    demo::line_reading_the_sign_in,
    demo::line_walking_through,
    demo::line_share_the_phone,
    demo::line_three_devices,
    demo::line_opening_on_phone,
    demo::line_reading_the_phone,
    demo::line_typing_email,
    demo::line_tapping_sign_in,
];

pub(super) fn in_the_tongue(english: &str) -> &str {
    let mut known = KNOWN.iter();
    let known = known.find(|phrase| said_in(Tongue::English, **phrase) == english);
    known.map_or(english, |phrase| phrase())
}

pub(super) fn line(english: &str) -> Line {
    Line::recalled(in_the_tongue(english))
}
