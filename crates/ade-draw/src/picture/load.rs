use super::dashes::Dashes;
use super::tile::Tiles;

const VEILED_DEEP: u64 = 8_000_000;
const BESIDE_THE_LAYERS: u64 = 2;
const VEILED: u64 = 520_000_000;
const SHADED: u64 = 120_000_000;
const SHAPES: u64 = 6_000_000_000;

#[derive(Clone, Copy, Default)]
pub(super) struct Load {
    pub(super) shapes: u64,
    pub(super) letters: u64,
    pub(super) points: u64,
    pub(super) laid: u64,
    pub(super) shaded: u64,
    pub(super) tiled: u64,
    pub(super) tiles: Tiles,
    pub(super) styled: u64,
    pub(super) veiled: u64,
    pub(super) veils: u64,
    pub(super) dashes: Dashes,
}

impl Load {
    pub(super) fn takes(&mut self, times: u64, other: Load) {
        let more = |own: &mut u64, theirs: u64| {
            *own = own.saturating_add(times.saturating_mul(theirs));
        };
        more(&mut self.shapes, other.shapes);
        more(&mut self.letters, other.letters);
        more(&mut self.points, other.points);
        more(&mut self.laid, other.laid);
        more(&mut self.shaded, other.shaded);
        more(&mut self.tiled, other.tiled);
        more(&mut self.styled, other.styled);
        more(&mut self.veils, other.veils);
        self.veiled = self.veiled.max(other.veiled);
        self.tiles.takes(other.tiles);
        self.dashes.takes(times as f64, other.dashes);
    }

    pub(super) fn pixels(&self) -> u64 {
        let within = |budget: u64, by: u64| budget.checked_div(by).unwrap_or(u64::MAX);
        let layers = match self.veiled {
            0 => 0,
            deep => deep.saturating_add(BESIDE_THE_LAYERS),
        };
        let deep = within(VEILED_DEEP, layers);
        let many = within(VEILED, self.veils);
        let shaded = within(SHADED, self.shaded);
        deep.min(many).min(shaded).min(within(SHAPES, self.shapes))
    }
}
