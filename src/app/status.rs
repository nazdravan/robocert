//! Bara de stare, ca în Robocert 1.10: starea fișierului, rândurile, câmpul,
//! poziția robotului și valorile condițiilor LINIE și MARGINE.

use super::RobocertApp;
use crate::i18n::Strings;
use crate::world::{Cond, CondKind};

/// Starea fișierului din editor.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FileState {
    Empty,
    Loaded,
    Modified,
    Saved,
}

pub struct StatusInfo {
    pub state: FileState,
    pub total_lines: usize,
    pub current_line: usize,
    pub field: (i32, i32),
    pub robot: (i32, i32),
    pub line: bool,
    pub border: bool,
}

impl StatusInfo {
    pub fn new(app: &RobocertApp) -> StatusInfo {
        let code = &app.s.code;
        let state = if app.s.dirty {
            FileState::Modified
        } else if code.trim().is_empty() {
            FileState::Empty
        } else if app.saved {
            FileState::Saved
        } else {
            FileState::Loaded
        };
        let total_lines = code.lines().count();
        let current_line = app.cursor.as_ref().map_or(1, |r| {
            code.chars().take(r.start).filter(|&c| c == '\n').count() + 1
        });
        let w = &app.world;
        let cond = |kind| w.check(Cond { negated: false, kind });
        StatusInfo {
            state,
            total_lines,
            current_line,
            field: (w.width, w.height),
            robot: w.pos,
            line: cond(CondKind::Line),
            border: cond(CondKind::Border),
        }
    }

    /// Textele celulelor, de la stânga la dreapta.
    pub fn cells(&self, t: &Strings) -> Vec<String> {
        let state = match self.state {
            FileState::Empty => t.state_empty,
            FileState::Loaded => t.state_loaded,
            FileState::Modified => t.state_modified,
            FileState::Saved => t.state_saved,
        };
        vec![
            state.to_string(),
            format!("{}: {}", t.total_lines, self.total_lines),
            format!("{}: {}", t.current_line, self.current_line),
            format!("{}: {} × {}", t.field_status, self.field.0, self.field.1),
            format!("{}: x={}, y={}", t.robot, self.robot.0, self.robot.1),
            format!("{} [{}]", t.line_cond, u8::from(self.line)),
            format!("{} [{}]", t.border_cond, u8::from(self.border)),
        ]
    }
}
