//! Regimul manual, ca în Robocert 1.10: robotul se mișcă din butoane sau din
//! săgeți, iar cu „Înregistrează algoritmul” fiecare comandă se scrie în editor.

use egui::{Key, Modifiers, RichText, Ui};

use super::{Anim, Mode, RobocertApp, Status, field};
use crate::lang::{self, Keywords};
use crate::vm::RuntimeError;
use crate::world::{Action, WorldError};

/// Butoanele regimului manual: săgeata, acțiunea și cuvântul-cheie.
fn buttons(kw: &Keywords) -> [(String, Action); 6] {
    [
        (format!("↑ {}", kw.step), Action::Step),
        (format!("↗ {}", kw.jump), Action::Jump),
        (format!("↻ {}", kw.rotate45), Action::Rotate45),
        (format!("↻ {}", kw.rotate90), Action::Rotate90),
        (format!("× {}", kw.destroy), Action::Destroy),
        (format!("+ {}", kw.rebuild), Action::Rebuild),
    ]
}

/// Rândul de program pentru o acțiune, în limba interfeței.
fn command(kw: &Keywords, a: Action) -> String {
    match a {
        Action::Step => kw.step.into(),
        Action::Jump => kw.jump.into(),
        Action::Rotate45 => kw.rotate45.into(),
        Action::Rotate90 => kw.rotate90.into(),
        Action::Destroy => kw.destroy.into(),
        Action::Rebuild => kw.rebuild.into(),
        Action::SetColor(c) => format!("{}={}", kw.color, kw.colors[c as usize]),
        Action::ColorUp => format!("{}+", kw.color),
        Action::ColorDown => format!("{}-", kw.color),
    }
}

impl RobocertApp {
    pub fn toggle_manual(&mut self) {
        self.manual = !self.manual;
        if self.manual {
            // Programul care rula se oprește; câmpul rămâne cum e.
            self.vm = None;
            self.mode = Mode::Idle;
            self.line = None;
            self.status = Status::ManualOn;
        } else {
            self.status = Status::Ready;
        }
    }

    /// Execută o acțiune pe câmp și, dacă se înregistrează, o scrie în program.
    pub(super) fn manual_press(&mut self, a: Action, now: f64) {
        if !self.manual {
            return;
        }
        let was_destroyed = self.world.destroyed;
        let before = self.world.segments.len();
        match self.world.apply(a) {
            Ok(mv) => {
                self.crashed = false;
                self.status = Status::ManualOn;
                let dur = match a {
                    Action::Destroy | Action::Rebuild => field::DESTROY_SECS,
                    _ => 0.25,
                };
                self.anim = Some(Anim {
                    mv,
                    start: now,
                    dur,
                    new_line: self.world.segments.len() > before,
                    was_destroyed,
                });
                if self.s.record {
                    self.record(a);
                }
            }
            Err(WorldError::OutOfField) => {
                self.crashed = true;
                self.status = Status::Manual(RuntimeError::OutOfField);
            }
        }
    }

    /// Scrie comanda înaintea SFÎRȘITULUI de algoritm (îl creează dacă lipsește).
    fn record(&mut self, a: Action) {
        let kw = self.t().kw;
        if lang::main_end(&self.s.code).is_none() {
            let body = self.s.code.trim_end();
            self.s.code = if body.is_empty() {
                format!("{}\n{}\n", kw.begin, kw.end)
            } else {
                format!("{body}\n{}\n", kw.end)
            };
        }
        let at = lang::main_end(&self.s.code).unwrap_or(self.s.code.len());
        self.s.code.insert_str(at, &format!("{}\n", command(kw, a)));
        self.s.dirty = true;
        let end = self.s.code[..at].chars().count() + command(kw, a).chars().count() + 1;
        self.cursor = Some(end..end);
    }

    /// Săgețile mută robotul (doar când editorul nu are focusul).
    pub(super) fn manual_keys(&mut self, ctx: &egui::Context) {
        if !self.manual || ctx.memory(|m| m.focused().is_some()) {
            return;
        }
        let now = ctx.input(|i| i.time);
        // Cu Shift întâi: fără Shift, egui ar accepta și tasta cu Shift.
        let keys = [
            (Modifiers::SHIFT, Key::ArrowUp, Action::Jump),
            (Modifiers::SHIFT, Key::ArrowRight, Action::Rotate90),
            (Modifiers::NONE, Key::ArrowUp, Action::Step),
            (Modifiers::NONE, Key::ArrowRight, Action::Rotate45),
        ];
        for (m, k, a) in keys {
            if ctx.input_mut(|i| i.consume_key(m, k)) {
                self.manual_press(a, now);
            }
        }
    }

    /// Butoanele regimului manual, sub butoanele de execuție.
    pub(super) fn manual_panel(&mut self, ui: &mut Ui) {
        if !self.manual {
            return;
        }
        let t = self.t();
        let now = ui.input(|i| i.time);
        ui.add_space(6.0);
        ui.horizontal_wrapped(|ui| {
            ui.label(RichText::new(t.manual_hint).weak());
            for (label, a) in buttons(t.kw) {
                if ui.button(label).clicked() {
                    self.manual_press(a, now);
                }
            }
            ui.checkbox(&mut self.s.record, t.record);
        });
    }
}
