use alacritty_terminal::event::WindowSize;
use alacritty_terminal::grid::Dimensions;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GridSize {
    pub columns: u16,
    pub rows: u16,
    pub cell_width: u16,
    pub cell_height: u16,
}

impl GridSize {
    pub const MIN_COLUMNS: u16 = 2;
    pub const MIN_ROWS: u16 = 1;
    pub const MAX_COLUMNS: u16 = 1_000;
    pub const MAX_ROWS: u16 = 500;

    pub fn new(columns: u16, rows: u16) -> Self {
        Self {
            columns: columns.clamp(Self::MIN_COLUMNS, Self::MAX_COLUMNS),
            rows: rows.clamp(Self::MIN_ROWS, Self::MAX_ROWS),
            cell_width: 8,
            cell_height: 16,
        }
    }

    pub fn with_cell(mut self, cell_width: u16, cell_height: u16) -> Self {
        self.cell_width = cell_width.max(1);
        self.cell_height = cell_height.max(1);
        self
    }

    pub fn fit(width: f32, height: f32, cell_width: f32, cell_height: f32) -> Self {
        let cell_width = cell_width.max(1.0);
        let cell_height = cell_height.max(1.0);
        Self::new(
            count(width / cell_width, Self::MAX_COLUMNS),
            count(height / cell_height, Self::MAX_ROWS),
        )
        .with_cell(count(cell_width, u16::MAX), count(cell_height, u16::MAX))
    }

    pub(crate) fn window(self) -> WindowSize {
        WindowSize {
            num_lines: self.rows,
            num_cols: self.columns,
            cell_width: self.cell_width,
            cell_height: self.cell_height,
        }
    }

    pub(crate) fn pack(self) -> u64 {
        u64::from(self.columns)
            | u64::from(self.rows) << 16
            | u64::from(self.cell_width) << 32
            | u64::from(self.cell_height) << 48
    }

    pub(crate) fn unpack(packed: u64) -> Self {
        Self {
            columns: part(packed),
            rows: part(packed >> 16),
            cell_width: part(packed >> 32),
            cell_height: part(packed >> 48),
        }
    }
}

fn part(value: u64) -> u16 {
    u16::try_from(value & u64::from(u16::MAX)).unwrap_or(u16::MAX)
}

fn count(value: f32, limit: u16) -> u16 {
    if !value.is_finite() || value <= 0.0 {
        return 0;
    }
    let floored = value.floor();
    if floored >= f32::from(limit) {
        limit
    } else {
        let mut whole = 0u16;
        while f32::from(whole) + 1.0 <= floored {
            whole += 1;
        }
        whole
    }
}

impl Default for GridSize {
    fn default() -> Self {
        Self::new(80, 24)
    }
}

impl Dimensions for GridSize {
    fn total_lines(&self) -> usize {
        usize::from(self.rows)
    }

    fn screen_lines(&self) -> usize {
        usize::from(self.rows)
    }

    fn columns(&self) -> usize {
        usize::from(self.columns)
    }
}

#[cfg(test)]
mod tests {
    use super::GridSize;

    #[test]
    fn a_size_survives_packing() {
        for size in [
            GridSize::default(),
            GridSize::new(213, 57).with_cell(9, 19),
            GridSize::new(GridSize::MAX_COLUMNS, GridSize::MAX_ROWS).with_cell(u16::MAX, u16::MAX),
        ] {
            assert_eq!(GridSize::unpack(size.pack()), size);
        }
    }
}
