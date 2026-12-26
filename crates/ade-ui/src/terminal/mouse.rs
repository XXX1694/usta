use ade_terminal::input::{Mods, MouseAction, MouseButton as Reported, MouseReport};
use ade_terminal::{CellPoint, CellSide, GridSize, SelectionKind};
use gpui_kit::{
    Bounds, Context, Modifiers, MouseButton, MouseDownEvent, MouseMoveEvent, MouseUpEvent, Pixels,
    Point, ScrollEvent, Size, Window, point,
};

use super::{Link, TerminalView};
use crate::theme::layout;

pub(super) fn cell_at(
    position: Point<Pixels>,
    origin: Point<Pixels>,
    cell: Size<Pixels>,
    grid: GridSize,
) -> CellPoint {
    let (width, height) = (f32::from(cell.width), f32::from(cell.height));
    if width <= 0. || height <= 0. {
        return CellPoint::new(0, 0);
    }
    let x = (f32::from(position.x - origin.x) / width).max(0.);
    let y = (f32::from(position.y - origin.y) / height).max(0.);
    let column = (x.floor() as usize).min(usize::from(grid.columns).saturating_sub(1));
    let row = (y.floor() as usize).min(usize::from(grid.rows).saturating_sub(1));
    let side = if x.fract() < 0.5 {
        CellSide::Left
    } else {
        CellSide::Right
    };
    CellPoint::new(row, column).on(side)
}

fn mods(held: Modifiers) -> Mods {
    Mods {
        shift: held.shift,
        alt: held.alt,
        ctrl: held.control,
        cmd: held.platform,
    }
}

fn reported(button: MouseButton) -> Option<Reported> {
    match button {
        MouseButton::Left => Some(Reported::Left),
        MouseButton::Middle => Some(Reported::Middle),
        MouseButton::Right => Some(Reported::Right),
        _ => None,
    }
}

impl TerminalView {
    pub fn cell_bounds(&self, row: usize, column: usize) -> Bounds<Pixels> {
        let origin = point(
            self.origin.x + self.cell.width * column as f32,
            self.origin.y + self.cell.height * row as f32,
        );
        Bounds::new(origin, self.cell)
    }

    fn report(
        &self,
        button: Reported,
        action: MouseAction,
        held: Modifiers,
        at: CellPoint,
    ) -> bool {
        let Link::Live(terminal) = &self.link else {
            return false;
        };
        terminal.mouse(MouseReport {
            button,
            action,
            mods: mods(held),
            column: at.column,
            row: at.row,
        })
    }

    pub(super) fn mouse_down(
        &mut self,
        event: &MouseDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.focus.focus(window, cx);
        let Link::Live(terminal) = &self.link else {
            return;
        };
        let at = cell_at(event.position, self.origin, self.cell, terminal.size());
        let wants_mouse = terminal.modes().reports_mouse() && !event.modifiers.shift;
        if wants_mouse {
            if let Some(button) = reported(event.button)
                && self.report(button, MouseAction::Press, event.modifiers, at)
            {
                self.reporting = Some(button);
            }
        } else if event.button == MouseButton::Left {
            let kind = match event.click_count {
                0 | 1 => SelectionKind::Cells,
                2 => SelectionKind::Words,
                _ => SelectionKind::Lines,
            };
            terminal.begin_selection(kind, at);
            self.selecting = true;
            self.stale = true;
        }
        cx.notify();
    }

    pub(super) fn mouse_move(
        &mut self,
        event: &MouseMoveEvent,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Link::Live(terminal) = &self.link else {
            return;
        };
        let at = cell_at(event.position, self.origin, self.cell, terminal.size());
        let moved = self.hovered != Some((at.row, at.column));
        self.hovered = Some((at.row, at.column));
        if self.selecting && event.pressed_button == Some(MouseButton::Left) {
            terminal.extend_selection(at);
            self.stale = true;
            cx.notify();
        } else if moved && terminal.modes().reports_mouse() && !event.modifiers.shift {
            let button = self
                .reporting
                .filter(|_| event.pressed_button.is_some())
                .unwrap_or(Reported::None);
            self.report(button, MouseAction::Motion, event.modifiers, at);
        }
        self.points(event.modifiers, cx);
    }

    pub(super) fn mouse_up(
        &mut self,
        event: &MouseUpEvent,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Link::Live(terminal) = &self.link else {
            return;
        };
        let at = cell_at(event.position, self.origin, self.cell, terminal.size());
        if let Some(button) = self.reporting.take() {
            self.report(button, MouseAction::Release, event.modifiers, at);
        }
        if self.selecting {
            self.selecting = false;
            if terminal.selection_text().is_none_or(|text| text.is_empty()) {
                terminal.clear_selection();
                self.stale = true;
            }
        }
        cx.notify();
    }

    pub(super) fn scrolled(&mut self, event: &ScrollEvent, _: &mut Window, cx: &mut Context<Self>) {
        let Link::Live(terminal) = &self.link else {
            return;
        };
        let height = f32::from(self.cell.height);
        if height <= 0. {
            return;
        }
        self.wheel += f32::from(event.delta.pixel_delta(self.cell.height).y);
        let whole = (self.wheel / height).trunc();
        if whole == 0. {
            return;
        }
        self.wheel -= whole * height;
        let lines = whole as i32;
        if terminal.modes().reports_mouse() && !event.modifiers.shift {
            let at = cell_at(event.position, self.origin, self.cell, terminal.size());
            let button = if lines > 0 {
                Reported::WheelUp
            } else {
                Reported::WheelDown
            };
            for _ in 0..lines.unsigned_abs().min(layout::WHEEL_BURST) {
                self.report(button, MouseAction::Press, event.modifiers, at);
            }
        } else {
            terminal.wheel(lines);
        }
        self.stale = true;
        cx.stop_propagation();
        cx.notify();
    }
}
