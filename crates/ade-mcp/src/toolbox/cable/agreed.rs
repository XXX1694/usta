use std::collections::HashMap;
use std::sync::{Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};

use ade_bridge::{Card, Stands};
use ade_core::SessionId;

use super::errand::Errand;

const MINUTE: Duration = Duration::from_secs(60);
const HALF_AN_HOUR: Duration = Duration::from_secs(30 * 60);
const HALF_A_DAY: Duration = Duration::from_secs(12 * 60 * 60);
const MOST: usize = 32;
const UNASKED: &str = "The person was not asked about this, so nothing was done on the phone. \
                       Each of these steps needs their yes in Usta. Call it from the session \
                       itself, or ask the person to do it by hand.";
const NO_YES: &str = "Usta heard no yes to this, so nothing was done on the phone. A yes in the \
                      terminal counts only when Usta can tell which call it was for, and here it \
                      could not. If the person agrees, call it again and ask them to answer on \
                      the card in Usta.";
const ANOTHER: &str = "This is not what the person was shown, so nothing was done on the phone. \
                       Call it again, so that they see what it does now.";

struct Sheet {
    tool: String,
    errand: Errand,
    told: String,
    tool_use: Option<String>,
    stands: Option<Stands>,
    since: Instant,
}

impl Sheet {
    fn is_good(&self) -> bool {
        let good_for = match self.stands {
            None | Some(Stands::Left) => MINUTE,
            Some(Stands::Shown) => HALF_A_DAY,
            Some(Stands::Allowed) => HALF_AN_HOUR,
            Some(Stands::Refused) => return false,
        };
        self.since.elapsed() < good_for
    }

    fn is_about(&self, card: &Card) -> bool {
        self.tool == card.tool && self.told == card.plan
    }

    fn is_on(&self, card: &Card) -> bool {
        self.stands.is_some() && self.is_about(card) && self.tool_use == card.tool_use
    }

    fn waits(&self) -> bool {
        matches!(self.stands, Some(Stands::Shown | Stands::Left))
    }

    fn lets(&self, tool_use: Option<&str>) -> bool {
        let is_that_call = tool_use.is_some() && self.tool_use.as_deref() == tool_use;
        self.stands == Some(Stands::Allowed) || (self.waits() && is_that_call)
    }

    fn turns(&mut self, stands: Stands) {
        (self.stands, self.since) = (Some(stands), Instant::now());
    }
}

type Sheets = HashMap<SessionId, Vec<Sheet>>;

#[derive(Default)]
pub(crate) struct Agreed(Mutex<Sheets>);

impl Agreed {
    fn sheets(&self) -> MutexGuard<'_, Sheets> {
        let mut sheets = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        sheets.values_mut().for_each(|of| of.retain(Sheet::is_good));
        sheets
    }

    pub(super) fn is_read(&self, session: SessionId, tool: &str, errand: Errand) {
        let mut sheets = self.sheets();
        let sheets = sheets.entry(session).or_default();
        if sheets.len() == MOST {
            sheets.remove(0);
        }
        sheets.push(Sheet {
            tool: tool.to_owned(),
            told: errand.told(),
            errand,
            tool_use: None,
            stands: None,
            since: Instant::now(),
        });
    }

    pub(crate) fn hears(&self, card: &Card) -> bool {
        let mut sheets = self.sheets();
        let Some(sheets) = sheets.get_mut(&card.session) else {
            return false;
        };
        let mut latest = sheets.iter_mut().rev();
        let found = match card.stands {
            Stands::Shown => latest.find(|sheet| sheet.stands.is_none() && sheet.is_about(card)),
            Stands::Allowed => latest.find(|sheet| sheet.waits() && sheet.is_on(card)),
            Stands::Left => {
                latest.find(|sheet| sheet.stands == Some(Stands::Shown) && sheet.is_on(card))
            }
            Stands::Refused => {
                let before = sheets.len();
                sheets.retain(|sheet| !sheet.is_on(card));
                return sheets.len() < before;
            }
        };
        let Some(sheet) = found else {
            return false;
        };
        sheet.tool_use.clone_from(&card.tool_use);
        sheet.turns(card.stands);
        true
    }

    pub(super) fn lets(
        &self,
        session: SessionId,
        tool: &str,
        errand: &Errand,
        tool_use: Option<&str>,
    ) -> Result<(), String> {
        let refused = |why: &str| Err(why.to_owned());
        let mut sheets = self.sheets();
        let Some(sheets) = sheets.get_mut(&session) else {
            return refused(UNASKED);
        };
        let lets = |sheet: &Sheet| sheet.tool == tool && sheet.lets(tool_use);
        let same = |sheet: &Sheet| lets(sheet) && sheet.errand.is_the_same_as(errand);
        if let Some(at) = sheets.iter().position(same) {
            sheets.remove(at);
            return Ok(());
        }
        if let Some(at) = sheets.iter().position(lets) {
            sheets.remove(at);
            return refused(ANOTHER);
        }
        let waits = |sheet: &Sheet| sheet.tool == tool && sheet.waits();
        match sheets.iter().any(waits) {
            true => refused(NO_YES),
            false => refused(UNASKED),
        }
    }

    pub(crate) fn forget(&self, session: SessionId) {
        self.sheets().remove(&session);
    }
}
