//! Mai multe fișiere deschise în tab-uri, ca în Robocert 1.10.
//!
//! Documentul activ stă în câmpurile obișnuite ale aplicației (`s.code`,
//! `world`, `vm`…); celelalte așteaptă în `tabs`. La comutare, câmpurile se
//! schimbă între aplicație și tab, așa că restul interfeței lucrează mereu
//! cu „programul curent”, ca înainte.

use std::ops::Range;
use std::path::PathBuf;

use egui::{RichText, Ui};

use super::{Completion, Mode, Pending, RobocertApp, Status};
use crate::lang::Analysis;
use crate::vm::Vm;
use crate::world::World;

/// Programul nou dintr-un tab gol.
pub const EMPTY_PROGRAM: &str = "INCEPUT DE ALGORITM\n\nSFIRSIT DE ALGORITM\n";

/// Starea unui document care nu e activ.
pub struct Doc {
    pub code: String,
    pub path: Option<PathBuf>,
    /// Exemplul din care provine (numele tab-ului), dacă nu are fișier.
    pub example: Option<usize>,
    pub dirty: bool,
    pub saved: bool,
    pub world: World,
    pub vm: Option<Vm>,
    pub mode: Mode,
    pub line: Option<usize>,
    pub error_line: Option<usize>,
    pub status: Status,
    pub crashed: bool,
    pub analysis: Analysis,
    pub analyzed: Option<String>,
    pub cursor: Option<Range<usize>>,
}

impl Doc {
    pub fn new(code: &str, cols: i32, rows: i32) -> Doc {
        Doc {
            code: code.into(),
            path: None,
            example: None,
            dirty: false,
            saved: false,
            world: World::new(cols, rows),
            vm: None,
            mode: Mode::Idle,
            line: None,
            error_line: None,
            status: Status::Ready,
            crashed: false,
            analysis: Analysis::default(),
            analyzed: None,
            cursor: None,
        }
    }
}

impl RobocertApp {
    pub fn tab_count(&self) -> usize {
        self.tabs.len()
    }

    /// Schimbă câmpurile documentului activ cu cele din `d`.
    fn swap_active(&mut self, d: &mut Doc) {
        std::mem::swap(&mut self.s.code, &mut d.code);
        std::mem::swap(&mut self.s.path, &mut d.path);
        std::mem::swap(&mut self.example, &mut d.example);
        std::mem::swap(&mut self.s.dirty, &mut d.dirty);
        std::mem::swap(&mut self.saved, &mut d.saved);
        std::mem::swap(&mut self.world, &mut d.world);
        std::mem::swap(&mut self.vm, &mut d.vm);
        std::mem::swap(&mut self.mode, &mut d.mode);
        std::mem::swap(&mut self.line, &mut d.line);
        std::mem::swap(&mut self.error_line, &mut d.error_line);
        std::mem::swap(&mut self.status, &mut d.status);
        std::mem::swap(&mut self.crashed, &mut d.crashed);
        std::mem::swap(&mut self.analysis, &mut d.analysis);
        std::mem::swap(&mut self.analyzed, &mut d.analyzed);
        std::mem::swap(&mut self.cursor, &mut d.cursor);
    }

    /// Pune documentul activ în tab-ul lui (înainte de comutare).
    fn stash_active(&mut self) {
        if self.manual {
            self.toggle_manual();
        }
        // Un program care rula se oprește pe pauză: elevul nu-l pierde din vedere.
        if self.mode == Mode::Running {
            self.mode = Mode::Paused;
            self.status = Status::Paused;
        }
        self.anim = None;
        self.completion = None::<Completion>;
        let mut d = std::mem::replace(&mut self.tabs[self.active], Doc::new("", 1, 1));
        self.swap_active(&mut d);
        self.tabs[self.active] = d;
    }

    /// Scoate documentul din tab-ul `i` în câmpurile active.
    fn load_active(&mut self, i: usize) {
        self.active = i;
        let mut d = std::mem::replace(&mut self.tabs[i], Doc::new("", 1, 1));
        self.swap_active(&mut d);
        self.tabs[i] = d;
        self.scroll_top = true;
        self.focus_editor = true;
    }

    pub fn switch_tab(&mut self, i: usize) {
        if i == self.active || i >= self.tabs.len() {
            return;
        }
        self.stash_active();
        self.load_active(i);
    }

    /// Un tab nou, cu un algoritm gol.
    pub fn new_tab(&mut self) {
        self.stash_active();
        self.tabs.push(Doc::new(EMPTY_PROGRAM, self.s.cols, self.s.rows));
        self.load_active(self.tabs.len() - 1);
        let at = "INCEPUT DE ALGORITM\n".chars().count();
        self.cursor = Some(at..at);
    }

    /// Tab-ul în care se deschide un fișier sau un exemplu: cel existent cu
    /// același conținut, cel curent dacă e neatins, altfel unul nou.
    pub(super) fn tab_for(&mut self, path: Option<&PathBuf>, example: Option<usize>) {
        let same = |p: &Option<PathBuf>, e: &Option<usize>| match (path, example) {
            (Some(path), _) => p.as_ref() == Some(path),
            (None, Some(x)) => *e == Some(x) && p.is_none(),
            (None, None) => false,
        };
        if same(&self.s.path, &self.example) {
            return;
        }
        if let Some(i) = (0..self.tabs.len())
            .filter(|&i| i != self.active)
            .find(|&i| same(&self.tabs[i].path, &self.tabs[i].example))
        {
            self.switch_tab(i);
            return;
        }
        let pristine = !self.s.dirty
            && self.s.path.is_none()
            && self.example.is_none()
            && (self.s.code == super::DEFAULT_PROGRAM
                || self.s.code == EMPTY_PROGRAM
                || self.s.code.trim().is_empty());
        if !pristine {
            self.new_tab();
        }
    }

    /// Închide tab-ul `i` (fără întrebări; `request` a întrebat deja).
    pub(super) fn close_tab(&mut self, i: usize) {
        if i >= self.tabs.len() {
            return;
        }
        if self.tabs.len() == 1 {
            // Ultimul tab nu dispare, se golește.
            let mut d = Doc::new(EMPTY_PROGRAM, self.s.cols, self.s.rows);
            self.anim = None;
            self.swap_active(&mut d);
            self.reset();
            return;
        }
        if i == self.active {
            self.anim = None;
            self.tabs.remove(i);
            let next = i.min(self.tabs.len() - 1);
            self.load_active(next);
        } else {
            self.tabs.remove(i);
            if i < self.active {
                self.active -= 1;
            }
        }
    }

    /// Tab-ul `i` are modificări nesalvate.
    pub(super) fn tab_dirty(&self, i: usize) -> bool {
        if i == self.active {
            self.s.dirty
        } else {
            self.tabs.get(i).is_some_and(|d| d.dirty)
        }
    }

    pub(super) fn tab_label(&self, i: usize) -> String {
        let (path, example) = if i == self.active {
            (&self.s.path, &self.example)
        } else {
            (&self.tabs[i].path, &self.tabs[i].example)
        };
        match (path, example) {
            (Some(p), _) => p
                .file_name()
                .map_or_else(String::new, |n| n.to_string_lossy().into_owned()),
            (None, Some(e)) => super::examples::name(*e, self.s.lang).to_string(),
            (None, None) => self.t().untitled.to_string(),
        }
    }

    /// Rândul de tab-uri de sub editor.
    pub(super) fn tab_strip(&mut self, ui: &mut Ui) {
        let mut switch = None;
        let mut close = None;
        egui::ScrollArea::horizontal()
            .id_salt("tabs")
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 2.0;
                    for i in 0..self.tabs.len() {
                        let name = self.tab_label(i);
                        let text = if self.tab_dirty(i) {
                            format!("{name} •")
                        } else {
                            name
                        };
                        if ui.selectable_label(i == self.active, text).clicked() {
                            switch = Some(i);
                        }
                        if ui
                            .small_button(RichText::new("×"))
                            .on_hover_text(format!("{} (Ctrl+W)", self.t().close_tab))
                            .clicked()
                        {
                            close = Some(i);
                        }
                        ui.add_space(6.0);
                    }
                });
            });
        if let Some(i) = switch {
            self.switch_tab(i);
        }
        if let Some(i) = close {
            let ctx = ui.ctx().clone();
            self.request(Pending::CloseTab(i), &ctx);
        }
    }

    /// Lista tab-urilor pentru setări: (cale, text, nesalvat) și indexul activ.
    pub(super) fn tabs_for_storage(&self) -> Vec<(Option<PathBuf>, String, bool)> {
        (0..self.tabs.len())
            .map(|i| {
                if i == self.active {
                    (self.s.path.clone(), self.s.code.clone(), self.s.dirty)
                } else {
                    let d = &self.tabs[i];
                    (d.path.clone(), d.code.clone(), d.dirty)
                }
            })
            .collect()
    }

    /// Reface tab-urile salvate la ieșire (fișierele se recitesc de pe disc
    /// dacă nu aveau modificări nesalvate).
    pub(super) fn restore_tabs(&mut self, saved: Vec<(Option<PathBuf>, String, bool)>, active: usize) {
        if saved.is_empty() {
            return;
        }
        self.tabs = saved
            .into_iter()
            .map(|(path, code, dirty)| {
                let code = match (&path, dirty) {
                    (Some(p), false) => std::fs::read(p).map(|b| crate::rbc::read(&b)).unwrap_or(code),
                    _ => code,
                };
                let mut d = Doc::new(&code, self.s.cols, self.s.rows);
                d.path = path;
                d.dirty = dirty;
                d
            })
            .collect();
        let i = active.min(self.tabs.len() - 1);
        self.load_active(i);
    }
}
