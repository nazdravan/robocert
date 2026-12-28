//! Interfața grafică.

use std::ops::Range;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use egui::text::{CCursor, CCursorRange, LayoutJob};
use egui::{
    Align, Align2, Color32, CornerRadius, FontFamily, FontId, Key, KeyboardShortcut, Layout,
    Margin, Modifiers, Pos2, Rect, RichText, Sense, Shape, Stroke, TextBuffer, TextFormat,
    TextureHandle, Theme, ThemePreference, Ui, Vec2, ViewportCommand, pos2, vec2,
};

use crate::i18n::{Lang, Strings};
use crate::lang::{self, CompileError, Keywords, TokenClass};
use crate::rbc;
use crate::vm::{RuntimeError, Tick, Vm};
use crate::world::{Action, Move, World};

/// Datele programului pentru actualizarea din GitHub Releases (biblioteca `app-update`).
pub const ROBOCERT: app_update::AppInfo = app_update::AppInfo {
    name: "robocert",
    display_name: "Robocert",
    repo: "nazdravan/robocert",
    version: env!("CARGO_PKG_VERSION"),
    windows_exe: "Robocert.exe",
    msi_registry_key: r"Software\nazdravan\Robocert",
    deb_package: "robocert",
    mac_bundle: "Robocert.app",
};

pub(crate) use crate::EXAMPLES;

const DEFAULT_PROGRAM: &str = "* Primul meu program\nINCEPUT DE ALGORITM\nCICLU. EXECUTA 4 ORI\n    PAS\n    ROTIRE 90\nSFIRSIT CICLU\nSFIRSIT DE ALGORITM\n";

#[derive(Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum ThemeChoice {
    System,
    Light,
    Dark,
}

#[derive(serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct Settings {
    pub lang: Lang,
    pub theme: ThemeChoice,
    pub speed: f32,
    pub instant: bool,
    pub cols: i32,
    pub rows: i32,
    pub show_grid: bool,
    pub show_jumps: bool,
    /// Analiza programului în timp ce elevul scrie.
    pub live_check: bool,
    /// Rândul de butoane cu ciclurile, condiția și procedurile.
    pub advanced: bool,
    pub code: String,
    pub path: Option<PathBuf>,
    pub dirty: bool,
    /// Toate tab-urile la ieșire: (cale, text, nesalvat).
    pub tabs: Vec<(Option<PathBuf>, String, bool)>,
    pub active_tab: usize,
    /// Regimul manual scrie comenzile în editor.
    pub record: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Settings {
            lang: Lang::Ro,
            theme: ThemeChoice::System,
            speed: 5.0,
            instant: false,
            cols: 16,
            rows: 20,
            show_grid: true,
            show_jumps: false,
            live_check: true,
            advanced: true,
            code: DEFAULT_PROGRAM.into(),
            path: None,
            dirty: false,
            tabs: Vec::new(),
            active_tab: 0,
            record: false,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Mode {
    Idle,
    Running,
    Paused,
}

#[derive(Clone)]
enum Status {
    Ready,
    Running,
    Paused,
    Finished,
    Stopped,
    /// Rezultatul butonului „Verifică”: (erori, avertismente).
    Checked(usize, usize),
    /// Prima eroare și numărul total de erori.
    Compile(CompileError, usize),
    Runtime(RuntimeError, usize),
    /// Regimul manual e pornit.
    ManualOn,
    /// O mișcare din regimul manual n-a reușit.
    Manual(RuntimeError),
    File(String),
}

struct Anim {
    mv: Move,
    start: f64,
    dur: f64,
    /// Linia desenată de acest pas este nouă (deci se desenează treptat).
    new_line: bool,
    /// Robotul era distrus înainte de această acțiune.
    was_destroyed: bool,
}

#[derive(Clone, Copy)]
enum Pending {
    New,
    Open,
    Example(usize),
    CloseTab(usize),
    Quit,
    Restart,
}

/// O imagine în trei mărimi (1, 1/2, 1/4). Filtrarea liniară arată bine doar până la
/// o micșorare de ~2 ori, iar mipmap-urile cer OpenGL 3, deci micșorările se fac aici.
struct Sprite([TextureHandle; 3]);

impl Sprite {
    fn load(ctx: &egui::Context, name: &str, bytes: &[u8]) -> Sprite {
        let img = image::load_from_memory(bytes)
            .expect("imagine invalidă")
            .to_rgba8();
        let level = |i: usize| {
            let side = img.width() >> i;
            let img =
                image::imageops::resize(&img, side, side, image::imageops::FilterType::Lanczos3);
            let size = [side as usize, side as usize];
            let pixels = egui::ColorImage::from_rgba_unmultiplied(size, img.as_raw());
            ctx.load_texture(
                format!("{name}-{side}"),
                pixels,
                egui::TextureOptions::LINEAR,
            )
        };
        Sprite([level(0), level(1), level(2)])
    }

    /// Cea mai mică textură care are cel puțin `px` pixeli fizici.
    fn at(&self, px: f32) -> &TextureHandle {
        self.0
            .iter()
            .rev()
            .find(|t| t.size()[0] as f32 >= px)
            .unwrap_or(&self.0[0])
    }
}

struct Sprites {
    logo: Sprite,
}

/// Colțul de sus-stânga al câmpului și latura unei celule în zona `area`.
/// Robotul stă centrat în nod, deci marginea de 40 px îl cuprinde întreg.
fn field_layout(area: Rect, cols: f32, rows: f32) -> (Pos2, f32) {
    let pad: f32 = 40.0;
    let pad_top = pad;
    let cell = ((area.width() - 2.0 * pad) / cols)
        .min((area.height() - pad - pad_top) / rows)
        .max(4.0);
    let size = vec2(cell * cols, cell * rows);
    let free_y = area.height() - pad - pad_top - size.y;
    let origin = pos2(
        area.center().x - size.x / 2.0,
        area.top() + pad_top + free_y / 2.0,
    );
    (origin, cell)
}

/// Mărimea robotului pe câmp, după latura celulei.
fn sprite_size(cell: f32) -> f32 {
    (cell * 1.1).clamp(18.0, 56.0)
}

impl Sprites {
    fn load(ctx: &egui::Context) -> Sprites {
        Sprites {
            logo: Sprite::load(ctx, "logo", include_bytes!("../assets/logo.png")),
        }
    }
}

pub fn decode_png(bytes: &[u8]) -> egui::ColorImage {
    let img = image::load_from_memory(bytes)
        .expect("imagine invalidă")
        .to_rgba8();
    let size = [img.width() as usize, img.height() as usize];
    egui::ColorImage::from_rgba_unmultiplied(size, img.as_raw())
}

/// Culorile interfeței pentru tema curentă.
struct Pal {
    accent: Color32,
    ink: Color32,
    grid: Color32,
    border: Color32,
    field_bg: Color32,
    muted: Color32,
    ok: Color32,
    err: Color32,
    warn: Color32,
    current_line: Color32,
    error_line: Color32,
    action: Color32,
    control: Color32,
    cond: Color32,
    number: Color32,
    bracket: Color32,
    comment: Color32,
    text: Color32,
    robot_body: Color32,
    robot_arm: Color32,
    robot_motor: Color32,
    robot_hand: Color32,
    robot_face: Color32,
    robot_eye: Color32,
    robot_line: Color32,
    robot_halo: Color32,
    robot_crashed_body: Color32,
    robot_crashed_motor: Color32,
}

impl Pal {
    fn new(dark: bool) -> Pal {
        if dark {
            Pal {
                accent: Color32::from_rgb(0xF0, 0x8A, 0x3C),
                ink: Color32::from_rgb(0x6C, 0xB4, 0xFF),
                grid: Color32::from_rgb(0x34, 0x39, 0x44),
                border: Color32::from_rgb(0x5A, 0x62, 0x72),
                field_bg: Color32::from_rgb(0x20, 0x24, 0x2C),
                muted: Color32::from_rgb(0x8A, 0x92, 0xA0),
                ok: Color32::from_rgb(0x5B, 0xD1, 0x8C),
                err: Color32::from_rgb(0xFF, 0x6B, 0x6B),
                warn: Color32::from_rgb(0xE8, 0xB0, 0x4A),
                current_line: Color32::from_rgba_unmultiplied(0xF0, 0x8A, 0x3C, 0x38),
                error_line: Color32::from_rgba_unmultiplied(0xFF, 0x50, 0x50, 0x40),
                action: Color32::from_rgb(0x6C, 0xB4, 0xFF),
                control: Color32::from_rgb(0xF0, 0x8A, 0x3C),
                cond: Color32::from_rgb(0xC5, 0x92, 0xFF),
                number: Color32::from_rgb(0x5B, 0xD1, 0x8C),
                bracket: Color32::from_rgb(0xE8, 0xC5, 0x4A),
                comment: Color32::from_rgb(0x74, 0x7C, 0x8A),
                text: Color32::from_rgb(0xDD, 0xE1, 0xE8),
                robot_body: Color32::from_rgb(0xDF, 0xE6, 0xF0),
                robot_arm: Color32::from_rgb(0x2F, 0x7D, 0xF6),
                robot_motor: Color32::from_rgb(0x39, 0x43, 0x5A),
                robot_hand: Color32::from_rgb(0xFF, 0xC2, 0x3D),
                robot_face: Color32::from_rgb(0x14, 0x20, 0x3A),
                robot_eye: Color32::from_rgb(0x7F, 0xE9, 0xFF),
                robot_line: Color32::from_rgb(0x0F, 0x13, 0x1A),
                robot_halo: Color32::from_rgb(0x8B, 0x97, 0xAB),
                robot_crashed_body: Color32::from_rgb(0xE9, 0xA3, 0xA3),
                robot_crashed_motor: Color32::from_rgb(0x5A, 0x20, 0x20),
            }
        } else {
            Pal {
                accent: Color32::from_rgb(0xE0, 0x6C, 0x1E),
                ink: Color32::from_rgb(0x1F, 0x5F, 0xD6),
                grid: Color32::from_rgb(0xE3, 0xE0, 0xD8),
                border: Color32::from_rgb(0xA8, 0xA2, 0x96),
                field_bg: Color32::from_rgb(0xFF, 0xFD, 0xF8),
                muted: Color32::from_rgb(0x6E, 0x6A, 0x62),
                ok: Color32::from_rgb(0x1E, 0x8E, 0x4E),
                err: Color32::from_rgb(0xD0, 0x2F, 0x2F),
                warn: Color32::from_rgb(0xB4, 0x6A, 0x00),
                current_line: Color32::from_rgba_unmultiplied(0xF5, 0x9E, 0x2B, 0x40),
                error_line: Color32::from_rgba_unmultiplied(0xE0, 0x30, 0x30, 0x30),
                action: Color32::from_rgb(0x1F, 0x5F, 0xD6),
                control: Color32::from_rgb(0xC2, 0x55, 0x0C),
                cond: Color32::from_rgb(0x7C, 0x3A, 0xED),
                number: Color32::from_rgb(0x15, 0x80, 0x3D),
                bracket: Color32::from_rgb(0xA1, 0x62, 0x07),
                comment: Color32::from_rgb(0x8C, 0x88, 0x80),
                text: Color32::from_rgb(0x22, 0x24, 0x28),
                robot_body: Color32::from_rgb(0xDF, 0xE6, 0xF0),
                robot_arm: Color32::from_rgb(0x2F, 0x7D, 0xF6),
                robot_motor: Color32::from_rgb(0x39, 0x43, 0x5A),
                robot_hand: Color32::from_rgb(0xFF, 0xC2, 0x3D),
                robot_face: Color32::from_rgb(0x14, 0x20, 0x3A),
                robot_eye: Color32::from_rgb(0x7F, 0xE9, 0xFF),
                robot_line: Color32::from_rgb(0x1D, 0x24, 0x33),
                robot_halo: Color32::TRANSPARENT,
                robot_crashed_body: Color32::from_rgb(0xE9, 0xA3, 0xA3),
                robot_crashed_motor: Color32::from_rgb(0x5A, 0x20, 0x20),
            }
        }
    }

    fn token(&self, c: TokenClass) -> Color32 {
        match c {
            TokenClass::Plain => self.text,
            TokenClass::Action => self.action,
            TokenClass::Control => self.control,
            TokenClass::Condition => self.cond,
            TokenClass::Number => self.number,
            TokenClass::Bracket => self.bracket,
            TokenClass::Comment => self.comment,
        }
    }
}

pub struct RobocertApp {
    s: Settings,
    world: World,
    vm: Option<Vm>,
    mode: Mode,
    anim: Option<Anim>,
    line: Option<usize>,
    error_line: Option<usize>,
    status: Status,
    crashed: bool,
    sprites: Sprites,
    pending: Option<Pending>,
    show_help: bool,
    /// Selecția din editor (în caractere; goală = doar cursorul);
    /// `None` până la primul click.
    cursor: Option<Range<usize>>,
    allow_close: bool,
    /// Tab-urile deschise; cel activ (`active`) ține doar un loc gol, iar
    /// documentul lui stă în câmpurile de mai sus (vezi `app/doc.rs`).
    tabs: Vec<doc::Doc>,
    active: usize,
    /// Exemplul deschis în tab-ul activ (numele tab-ului), dacă nu are fișier.
    example: Option<usize>,
    /// Regimul manual (robotul se mișcă din butoane).
    manual: bool,
    /// Fișierul a fost salvat în această sesiune (bara de stare: „Salvat”).
    saved: bool,
    updater: app_update::Updater,
    #[cfg(test)]
    restarted_for_test: bool,
    title: String,
    analysis: lang::Analysis,
    /// Textul pentru care e valabilă `analysis` (`None` = neanalizat).
    analyzed: Option<String>,
    /// Porțiunea de text la care trebuie dus cursorul (click în lista de probleme).
    jump_to: Option<Range<usize>>,
    /// Editorul primește focusul după ce e desenat (click-ul pe un buton
    /// i l-ar lua în același cadru).
    focus_editor: bool,
    /// Editorul se derulează la început: alt program a fost încărcat, iar
    /// derularea rămasă de la cel vechi l-ar ascunde pe cel nou, mai scurt.
    scroll_top: bool,
    /// Variantele propuse în timp ce elevul scrie.
    completion: Option<Completion>,
}

/// O comandă de inserat: textul dinaintea exemplului, exemplul (rămâne
/// selectat, ca următoarea comandă să-l înlocuiască) și textul de după.
#[derive(Clone, Default)]
struct Snippet {
    before: String,
    demo: String,
    after: String,
}

impl Snippet {
    fn word(word: &str) -> Snippet {
        Snippet {
            before: word.into(),
            ..Snippet::default()
        }
    }

    /// Un bloc cu `step` ca exemplu în interior.
    fn block(head: &str, step: &str, end: &str) -> Snippet {
        Snippet {
            before: format!("{head}\n    "),
            demo: step.into(),
            after: format!("\n{end}"),
        }
    }

    /// CONDIȚIA pe mai multe rânduri, cu ATUNCI și ALTFEL; comanda de după
    /// ATUNCI e selectată.
    fn if_else(kw: &Keywords, cond: &str) -> Snippet {
        Snippet {
            before: format!("{} {cond}\n{}\n    ", kw.if_, kw.then),
            demo: kw.rotate90.into(),
            after: format!("\n{}\n    {}\n{}", kw.else_, kw.step, kw.end_if),
        }
    }

    /// `CULOARE=…` cu numele culorii selectat (următoarea comandă îl înlocuiește).
    fn color(kw: &Keywords, c: crate::world::Color) -> Snippet {
        Snippet {
            before: format!("{}=", kw.color),
            demo: kw.colors[c as usize].into(),
            after: String::new(),
        }
    }

    fn text(&self) -> String {
        [&self.before, &self.demo, &self.after]
            .map(String::as_str)
            .concat()
    }

    /// Primul rând, cu „…” dacă blocul continuă.
    fn label(&self) -> String {
        let text = self.text();
        match text.split_once('\n') {
            Some((first, _)) => format!("{first} …"),
            None => text,
        }
    }
}

/// Lista de variante deschisă sub cursor.
struct Completion {
    /// Comanda scrisă pe rând (în caractere), înlocuită de varianta aleasă.
    range: Range<usize>,
    items: Vec<Snippet>,
    selected: usize,
    /// Unde a fost desenată lista (pentru click-urile cu mouse-ul).
    rect: Option<Rect>,
}

/// O problemă de afișat în editor și în lista de probleme.
struct Diag {
    line: usize,
    span: Range<usize>,
    error: bool,
    message: String,
    hint: Option<String>,
}

const STORAGE_KEY: &str = "robocert";
const EDITOR_ID: &str = "editor";

impl RobocertApp {
    pub fn new(cc: &eframe::CreationContext<'_>, open: Option<PathBuf>) -> RobocertApp {
        setup_style(&cc.egui_ctx);
        let s: Settings = cc
            .storage
            .and_then(|st| eframe::get_value(st, STORAGE_KEY))
            .unwrap_or_default();
        let mut app = RobocertApp {
            world: World::new(s.cols, s.rows),
            s,
            vm: None,
            mode: Mode::Idle,
            anim: None,
            line: None,
            error_line: None,
            status: Status::Ready,
            crashed: false,
            sprites: Sprites::load(&cc.egui_ctx),
            pending: None,
            show_help: false,
            cursor: None,
            allow_close: false,
            tabs: vec![doc::Doc::new("", 1, 1)],
            active: 0,
            example: None,
            manual: false,
            saved: false,
            updater: app_update::Updater::new(ROBOCERT),
            #[cfg(test)]
            restarted_for_test: false,
            title: String::new(),
            analysis: lang::Analysis::default(),
            analyzed: None,
            jump_to: None,
            focus_editor: false,
            scroll_top: false,
            completion: None,
        };
        app.apply_theme(&cc.egui_ctx);
        let saved = std::mem::take(&mut app.s.tabs);
        let active = app.s.active_tab;
        app.restore_tabs(saved, active);
        if let Some(p) = open {
            app.open_path(&p);
        }
        app
    }

    fn t(&self) -> &'static Strings {
        self.s.lang.t()
    }

    fn apply_theme(&self, ctx: &egui::Context) {
        ctx.set_theme(match self.s.theme {
            ThemeChoice::System => ThemePreference::System,
            ThemeChoice::Light => ThemePreference::Light,
            ThemeChoice::Dark => ThemePreference::Dark,
        });
    }

    // ------------------------------------------------------- execuție ---

    // -------------------------------------------------------- analiză ---

    fn analyze_now(&mut self) {
        if self.analyzed.as_ref() != Some(&self.s.code) {
            self.analysis = lang::analyze(&self.s.code);
            self.analyzed = Some(self.s.code.clone());
        }
    }

    /// Ține analiza la zi cu textul (sau o șterge dacă verificarea automată e oprită).
    fn refresh_analysis(&mut self) {
        if self.analyzed.as_ref() == Some(&self.s.code) {
            return;
        }
        if self.s.live_check {
            self.analyze_now();
        } else {
            self.analysis = lang::Analysis::default();
            self.analyzed = None;
        }
    }

    fn diagnostics(&self) -> Vec<Diag> {
        let t = self.t();
        let lang = self.s.lang;
        let errors = self.analysis.errors.iter().map(|e| Diag {
            line: e.line,
            span: e.span.clone(),
            error: true,
            message: t.compile_error(lang, &e.kind),
            hint: e.hint.clone(),
        });
        let warnings = self.analysis.warnings.iter().map(|w| Diag {
            line: w.line,
            span: w.span.clone(),
            error: false,
            message: t.warning(lang, &w.kind),
            hint: None,
        });
        let mut all: Vec<Diag> = errors.chain(warnings).collect();
        all.sort_by_key(|d| (d.line, d.span.start));
        all
    }

    /// Înlocuiește cuvântul greșit cu sugestia.
    fn apply_fix(&mut self, span: Range<usize>, hint: &str) {
        if self.s.code.get(span.clone()).is_some() {
            self.s.code.replace_range(span.clone(), hint);
            self.s.dirty = true;
            self.status = Status::Ready;
            self.jump_to = Some(span.start..span.start + hint.len());
        }
    }

    // ------------------------------------------------------- execuție ---

    fn compile(&mut self) -> Option<lang::Program> {
        self.analyze_now();
        match &self.analysis.program {
            Some(p) => Some(p.clone()),
            None => {
                let first = self.analysis.errors[0].clone();
                self.status = Status::Compile(first, self.analysis.errors.len());
                None
            }
        }
    }

    fn start(&mut self, mode: Mode) -> bool {
        if self.manual {
            return false;
        }
        self.error_line = None;
        let Some(p) = self.compile() else {
            return false;
        };
        self.world = World::new(self.s.cols, self.s.rows);
        self.vm = Some(Vm::new(p));
        self.mode = mode;
        self.anim = None;
        self.crashed = false;
        self.line = None;
        self.status = if mode == Mode::Running {
            Status::Running
        } else {
            Status::Paused
        };
        true
    }

    fn run(&mut self) {
        match self.mode {
            Mode::Idle => {
                self.start(Mode::Running);
            }
            Mode::Paused => {
                self.mode = Mode::Running;
                self.status = Status::Running;
            }
            Mode::Running => {}
        }
    }

    fn pause(&mut self) {
        if self.mode == Mode::Running {
            self.mode = Mode::Paused;
            self.status = Status::Paused;
        }
    }

    fn step_once(&mut self, now: f64) {
        match self.mode {
            Mode::Idle => {
                if self.start(Mode::Paused) {
                    self.advance(now, true);
                }
            }
            Mode::Running => self.pause(),
            Mode::Paused => {
                if self.anim.is_none() {
                    self.advance(now, true);
                }
            }
        }
    }

    fn stop(&mut self) {
        if self.mode != Mode::Idle {
            self.finish(Status::Stopped);
        }
    }

    fn reset(&mut self) {
        self.vm = None;
        self.mode = Mode::Idle;
        self.anim = None;
        self.line = None;
        self.error_line = None;
        self.crashed = false;
        self.world = World::new(self.s.cols, self.s.rows);
        self.status = Status::Ready;
    }

    fn check(&mut self) {
        self.error_line = None;
        self.analyze_now();
        self.status = Status::Checked(self.analysis.errors.len(), self.analysis.warnings.len());
    }

    fn finish(&mut self, status: Status) {
        self.vm = None;
        self.mode = Mode::Idle;
        self.anim = None;
        self.line = None;
        self.status = status;
    }

    fn step_duration(&self) -> f64 {
        0.9 * 0.68f64.powf(self.s.speed as f64 - 1.0)
    }

    /// Execută până la următoarea acțiune a robotului.
    fn advance(&mut self, now: f64, animate: bool) {
        let Some(vm) = &mut self.vm else { return };
        let lines_before = self.world.segments.len();
        let was_destroyed = self.world.destroyed;
        match vm.tick(&mut self.world, 50_000) {
            Tick::Moved(mv, line) => {
                self.line = Some(line);
                if animate {
                    let step = self.step_duration();
                    let dur = match mv.action {
                        Action::Destroy | Action::Rebuild => field::DESTROY_SECS.min(step),
                        Action::SetColor(_) | Action::ColorUp | Action::ColorDown => step * 0.3,
                        _ => step,
                    };
                    self.anim = Some(Anim {
                        mv,
                        start: now,
                        dur,
                        new_line: self.world.segments.len() > lines_before,
                        was_destroyed,
                    });
                }
            }
            Tick::Busy => {}
            Tick::Finished => self.finish(Status::Finished),
            Tick::Failed(e, line) => {
                self.error_line = Some(line);
                self.crashed = e == RuntimeError::OutOfField;
                self.finish(Status::Runtime(e, line));
            }
        }
    }

    fn drive(&mut self, ctx: &egui::Context) {
        let now = ctx.input(|i| i.time);
        if self.anim.as_ref().is_some_and(|a| now >= a.start + a.dur) {
            self.anim = None;
        }
        if self.mode == Mode::Running && self.anim.is_none() {
            if self.s.instant {
                let deadline = std::time::Instant::now() + std::time::Duration::from_millis(12);
                while self.mode == Mode::Running && std::time::Instant::now() < deadline {
                    for _ in 0..200 {
                        self.advance(now, false);
                        if self.mode != Mode::Running {
                            break;
                        }
                    }
                }
            } else {
                self.advance(now, true);
            }
        }
        if self.mode == Mode::Running || self.anim.is_some() {
            ctx.request_repaint();
        }
    }

    // --------------------------------------------------------- fișiere ---

    fn file_name(&self) -> String {
        self.tab_label(self.active)
    }

    /// Deschide un fișier în tab-ul potrivit (vezi `tab_for`). Dacă fișierul e deja
    /// deschis și are modificări nesalvate, doar comută pe el: nu-l recitește de pe disc.
    fn open_path(&mut self, path: &Path) {
        let path = path.to_path_buf();
        self.tab_for(Some(&path), None);
        if self.s.path.as_ref() == Some(&path) && self.s.dirty {
            return;
        }
        self.load_file(&path);
    }

    fn load_file(&mut self, path: &Path) {
        match std::fs::read(path) {
            Ok(bytes) => {
                self.s.code = rbc::read(&bytes);
                self.saved = false;
                self.example = None;
                self.scroll_top = true;
                self.cursor = None;
                self.s.path = Some(path.to_path_buf());
                self.s.dirty = false;
                self.reset();
            }
            Err(e) => self.status = Status::File(format!("{}: {e}", self.t().file_error)),
        }
    }

    fn save(&mut self, save_as: bool) -> bool {
        let path = match (&self.s.path, save_as) {
            (Some(p), false) => Some(p.clone()),
            _ => rfd::FileDialog::new()
                .add_filter(self.t().rbc_files, &["rbc"])
                .set_file_name(format!("{}.rbc", self.file_name().trim_end_matches(".rbc")))
                .save_file(),
        };
        let Some(mut path) = path else { return false };
        if path.extension().is_none() {
            path.set_extension("rbc");
        }
        match std::fs::write(&path, lang::to_rbc(&self.s.code)) {
            Ok(()) => {
                self.s.path = Some(path);
                self.s.dirty = false;
                self.saved = true;
                true
            }
            Err(e) => {
                self.status = Status::File(format!("{}: {e}", self.t().file_error));
                false
            }
        }
    }

    /// Fișier → Salvează imaginea…: alege fișierul și scrie PNG-ul câmpului.
    fn save_picture(&mut self) {
        let name = format!("{}.png", self.file_name().trim_end_matches(".rbc"));
        if let Some(mut path) = rfd::FileDialog::new()
            .add_filter(self.t().png_files, &["png"])
            .set_file_name(name)
            .save_file()
        {
            if path.extension().is_none() {
                path.set_extension("png");
            }
            self.save_picture_to(&path);
        }
    }

    fn save_picture_to(&mut self, path: &Path) -> bool {
        match std::fs::write(path, crate::picture::png(&self.world)) {
            Ok(()) => true,
            Err(e) => {
                self.status = Status::File(format!("{}: {e}", self.t().file_error));
                false
            }
        }
    }

    fn request(&mut self, p: Pending, ctx: &egui::Context) {
        let ask = match p {
            // Fișierele noi se deschid în alt tab: nimic nu se pierde.
            Pending::New | Pending::Open | Pending::Example(_) => false,
            Pending::CloseTab(i) => {
                if self.tab_dirty(i) {
                    // Dialogul salvează tab-ul activ, deci îl aducem în față.
                    self.switch_tab(i);
                    true
                } else {
                    false
                }
            }
            Pending::Quit | Pending::Restart => {
                if let Some(i) = (0..self.tab_count()).find(|&i| self.tab_dirty(i)) {
                    self.switch_tab(i);
                    true
                } else {
                    false
                }
            }
        };
        if ask {
            self.pending = Some(p);
        } else {
            self.perform(p, ctx);
        }
    }

    fn perform(&mut self, p: Pending, ctx: &egui::Context) {
        match p {
            Pending::New => self.new_tab(),
            Pending::Open => {
                if let Some(path) = rfd::FileDialog::new()
                    .add_filter(self.t().rbc_files, &["rbc", "txt"])
                    .pick_file()
                {
                    self.open_path(&path);
                }
            }
            Pending::CloseTab(i) => self.close_tab(i),
            Pending::Example(i) => {
                self.tab_for(None, Some(i));
                if self.example == Some(i) && self.s.path.is_none() && !self.s.code.is_empty() {
                    return;
                }
                self.example = Some(i);
                self.s.code = rbc::read(EXAMPLES[i].1);
                self.saved = false;
                self.scroll_top = true;
                self.cursor = None;
                self.s.path = None;
                self.s.dirty = false;
                self.reset();
            }
            Pending::Quit if (0..self.tab_count()).any(|i| self.tab_dirty(i)) => {
                // Mai sunt tab-uri nesalvate: întrebăm și pentru ele, pe rând.
                self.request(Pending::Quit, ctx);
            }
            Pending::Quit => {
                self.allow_close = true;
                ctx.send_viewport_cmd(ViewportCommand::Close);
            }
            Pending::Restart => {
                #[cfg(test)]
                {
                    self.restarted_for_test = true;
                }
                #[cfg(not(test))]
                match self.updater.restart() {
                    Ok(()) => {
                        self.allow_close = true;
                        ctx.send_viewport_cmd(ViewportCommand::Close);
                    }
                    Err(e) => {
                        let texts = app_update::texts(self.s.lang.update_lang());
                        let msg = texts.error(&e).unwrap_or_else(|| e.to_string());
                        self.status = Status::File(msg);
                    }
                }
            }
        }
    }

    /// Formatează programul; cursorul rămâne lângă același cuvânt, iar
    /// schimbarea se anulează cu un singur Ctrl+Z.
    fn format_code(&mut self, ctx: &egui::Context) {
        let new = lang::format_program(&self.s.code);
        if new != self.s.code {
            let sel = self.cursor.clone().unwrap_or_default();
            let map = |at| respaced_cursor(&self.s.code, &new, at);
            let cursor = map(sel.start)..map(sel.end);
            let id = egui::Id::unique(EDITOR_ID);
            let mut state = egui::text_edit::TextEditState::load(ctx, id).unwrap_or_default();
            // Două puncte de anulare: textul vechi și cel formatat.
            let mut undoer = state.undoer();
            let old_range = state.cursor.char_range().unwrap_or_default();
            undoer.add_undo(&(old_range, self.s.code.clone()));
            let range = CCursorRange::two(CCursor::new(cursor.start), CCursor::new(cursor.end));
            undoer.add_undo(&(range, new.clone()));
            state.set_undoer(undoer);
            state.cursor.set_char_range(Some(range));
            state.store(ctx, id);
            self.s.code = new;
            self.s.dirty = true;
            self.cursor = Some(cursor);
        }
        self.focus_editor = true;
    }

    /// Scrie comanda `before` + `demo` + `after` în program. Selecția e
    /// înlocuită de comandă; fără selecție, comanda ocupă rândul gol al
    /// cursorului sau un rând nou, deasupra ori dedesubtul lui. Rândurile noi
    /// primesc indentarea blocului în care ajung, iar exemplul din interiorul
    /// comenzii (`demo`) rămâne selectat, ca următoarea comandă să-l înlocuiască.
    /// După o comandă fără exemplu, cursorul trece pe un rând nou.
    fn insert_snippet(&mut self, snippet: &Snippet) {
        let Snippet {
            before,
            demo,
            after,
        } = snippet;
        let (before, demo, after) = (before.as_str(), demo.as_str(), after.as_str());
        let code = &self.s.code;
        let byte = |c: usize| code.char_indices().nth(c).map_or(code.len(), |(b, _)| b);
        // Fără cursor, comanda se adaugă înaintea sfârșitului algoritmului.
        let default = lang::main_end(code).unwrap_or(code.len());
        let sel = match &self.cursor {
            Some(r) => byte(r.start)..byte(r.end),
            None => default..default,
        };
        let line_start = code[..sel.start].rfind('\n').map_or(0, |i| i + 1);
        let line_end = code[sel.start..]
            .find('\n')
            .map_or(code.len(), |i| sel.start + i);
        let (range, prefix, suffix) = if !sel.is_empty() {
            (sel, "", "")
        } else if code[line_start..line_end].trim().is_empty() {
            (line_start..line_end, "", "")
        } else if code[line_start..sel.start].trim().is_empty() {
            (line_start..line_start, "", "\n")
        } else {
            (line_end..line_end, "\n", "")
        };
        // Rândul nou primește un cuvânt provizoriu, ca formatarea să-i dea
        // indentarea; cuvântul e scos apoi.
        let rest = &code[range.end..];
        let mut lines = rest.split('\n');
        let line_rest_blank = lines.next().unwrap_or("").trim().is_empty();
        // Comanda a înlocuit-o pe cea de după DACĂ: urmează ALTFEL și comanda
        // lui, care e selectată în loc să se facă un rând nou.
        let else_follows = demo.is_empty()
            && line_rest_blank
            && lines.next().is_some_and(|l| lang::is_else(l.trim()))
            && lines.next().is_some_and(|l| {
                let l = l.trim();
                !l.is_empty() && !l.contains(char::is_whitespace)
            });
        let new_line = demo.is_empty() && line_rest_blank && !else_follows;
        let placeholder = if new_line { "\n_" } else { "" };

        let new = [
            &code[..range.start],
            prefix,
            before,
            demo,
            after,
            placeholder,
            suffix,
            rest,
        ]
        .concat();
        // Indentarea rândurilor atinse vine din formatare; restul rămâne.
        let first = code[..range.start].matches('\n').count() + prefix.len();
        let last = first
            + [before, demo, after, placeholder]
                .concat()
                .matches('\n')
                .count();
        let code = reindent_lines(&new, first..=last);

        let start = new[..range.start].chars().count() + prefix.len() + before.chars().count();
        let end = start + demo.chars().count();
        let (a, b) = if demo.is_empty() {
            let at = end + after.chars().count() + placeholder.len().saturating_sub(1);
            (at, at)
        } else {
            (start, end)
        };
        let mut cursor = reindented_cursor(&new, &code, a)..reindented_cursor(&new, &code, b);
        if else_follows {
            let at = code
                .char_indices()
                .nth(cursor.end)
                .map_or(code.len(), |(b, _)| b);
            let line = code[at..].split('\n').nth(2).unwrap_or("");
            let line_start: usize = code[at..]
                .split('\n')
                .take(2)
                .map(|l| l.chars().count() + 1)
                .sum::<usize>()
                + cursor.end;
            let indent = line.chars().take_while(|c| c.is_whitespace()).count();
            let start = line_start + indent;
            cursor = start..start + line.trim().chars().count();
        }
        let mut code = code;
        if new_line {
            let at = code
                .char_indices()
                .nth(cursor.start)
                .map_or(code.len(), |(b, _)| b);
            code.remove(at);
        }
        self.s.code = code;
        self.s.dirty = true;
        self.cursor = Some(cursor);
        self.focus_editor = true;
    }

    /// Enter: textul de după cursor trece pe un rând nou, cu indentarea
    /// blocului; rândul părăsit e reindentat și el (SFÎRȘITUL, ALTFEL se
    /// aliniază cu începutul blocului). Întoarce noua poziție a cursorului.
    fn new_line(&mut self, sel: Range<usize>) -> usize {
        let code = &self.s.code;
        let byte = |c: usize| code.char_indices().nth(c).map_or(code.len(), |(b, _)| b);
        let (a, b) = (byte(sel.start), byte(sel.end));
        let rest = code[b..].trim_start_matches([' ', '\t']);
        // Pe un rând gol, cuvântul provizoriu îi dă indentarea la formatare.
        let placeholder = if rest.split('\n').next().unwrap_or("").trim().is_empty() {
            "_"
        } else {
            ""
        };
        let new = [&code[..a], "\n", placeholder, rest].concat();
        let line = code[..a].matches('\n').count();
        let mut out = reindent_lines(&new, line..=line + 1);
        let at = reindented_cursor(&new, &out, code[..a].chars().count() + 1);
        if !placeholder.is_empty() {
            let b = out.char_indices().nth(at).map_or(out.len(), |(b, _)| b);
            out.remove(b);
        }
        self.s.code = out;
        self.cursor = Some(at..at);
        at
    }

    /// Variantele care continuă comanda `typed` scrisă la începutul rândului;
    /// `before` e textul programului de dinaintea ei.
    fn suggestions(&self, typed: &str, before: &str) -> Vec<Snippet> {
        let key = |s: &str| {
            lang::normalize(s)
                .split_whitespace()
                .collect::<Vec<_>>()
                .join(" ")
        };
        let typed_key = key(typed);
        if !typed_key.chars().any(char::is_alphanumeric) {
            return Vec::new();
        }
        let kw = self.t().kw;
        let n = typed
            .split_whitespace()
            .nth(2)
            .filter(|a| a.chars().all(|c| c.is_ascii_digit()))
            .unwrap_or("4");
        let mut all = vec![
            Snippet::word(kw.step),
            Snippet::word(kw.jump),
            Snippet::word(kw.rotate45),
            Snippet::word(kw.rotate90),
            Snippet::word(kw.destroy),
            Snippet::word(kw.rebuild),
            Snippet::color(kw, crate::world::Color::Red),
            Snippet::word(&format!("{}+", kw.color)),
            Snippet::word(&format!("{}-", kw.color)),
            Snippet::block(
                &format!("{} {n} {}", kw.repeat, kw.times),
                kw.step,
                kw.end_cycle,
            ),
        ];
        for c in [kw.not_border, kw.border, kw.not_line, kw.line] {
            all.push(Snippet::block(
                &format!("{} {c}", kw.while_),
                kw.step,
                kw.end_cycle,
            ));
        }
        for c in [kw.border, kw.not_border, kw.line, kw.not_line] {
            all.push(Snippet::if_else(kw, c));
        }
        all.push(Snippet::word(kw.then));
        all.push(Snippet::word(kw.else_));
        all.push(Snippet::block(kw.begin, kw.step, kw.end));
        all.push(Snippet::block(
            &format!("{} {}", kw.procedure, kw.name),
            kw.step,
            kw.end_procedure,
        ));
        let procs = lang::procedure_names(&self.s.code);
        if procs.is_empty() {
            all.push(Snippet {
                before: format!("{} ", kw.execute),
                demo: kw.name.into(),
                after: String::new(),
            });
        }
        for p in procs {
            all.push(Snippet::word(&format!("{} {p}", kw.execute)));
        }
        // Sfârșitul blocului deschis e propus primul.
        let mut ends = [
            (lang::BlockKind::Cycle, kw.end_cycle),
            (lang::BlockKind::Condition, kw.end_if),
            (lang::BlockKind::Procedure, kw.end_procedure),
            (lang::BlockKind::Main, kw.end),
        ];
        let open = lang::open_block(before);
        ends.sort_by_key(|(kind, _)| Some(*kind) != open);
        all.extend(ends.map(|(_, end)| Snippet::word(end)));

        // Rămân variantele care adaugă ceva în afara exemplului: după
        // „DACĂ E_MARGINE” Enter face rând nou, nu alege DACĂ pe un rând.
        all.retain(|s| {
            let first = key(s.text().split('\n').next().unwrap_or(""));
            first.starts_with(&typed_key) && first != typed_key && key(&s.before) != typed_key
        });
        all
    }

    /// Deschide lista de variante pentru comanda scrisă înaintea cursorului.
    fn update_completion(&mut self) {
        self.completion = None;
        let Some(cursor) = self.cursor.clone().filter(|r| r.is_empty()) else {
            return;
        };
        let code = &self.s.code;
        let end = code
            .char_indices()
            .nth(cursor.end)
            .map_or(code.len(), |(b, _)| b);
        let line_start = code[..end].rfind('\n').map_or(0, |i| i + 1);
        let typed = code[line_start..end].trim_start();
        let start = end - typed.len();
        let items = self.suggestions(typed, &code[..start]);
        if !items.is_empty() {
            self.completion = Some(Completion {
                range: code[..start].chars().count()..cursor.end,
                items,
                selected: 0,
                rect: None,
            });
        }
    }

    fn accept_completion(&mut self, i: usize) {
        if let Some(c) = self.completion.take() {
            self.cursor = Some(c.range);
            self.insert_snippet(&c.items[i]);
        }
    }

    // ------------------------------------------------------------- UI ---

    fn shortcuts(&mut self, ctx: &egui::Context) {
        let now = ctx.input(|i| i.time);
        let (f5, f6, f7, esc) = ctx.input(|i| {
            (
                i.key_pressed(Key::F5),
                i.key_pressed(Key::F6),
                i.key_pressed(Key::F7),
                i.key_pressed(Key::Escape),
            )
        });
        let shortcut = |k| {
            ctx.input_mut(|i| i.consume_shortcut(&KeyboardShortcut::new(Modifiers::COMMAND, k)))
        };
        if f5 {
            if self.mode == Mode::Running {
                self.pause()
            } else {
                self.run()
            }
        }
        if f6 {
            self.step_once(now);
        }
        if f7 {
            self.check();
        }
        if esc {
            self.stop();
        }
        if shortcut(Key::S) {
            self.save(false);
        }
        if shortcut(Key::O) {
            self.request(Pending::Open, ctx);
        }
        if shortcut(Key::N) {
            self.request(Pending::New, ctx);
        }
        if shortcut(Key::W) {
            self.request(Pending::CloseTab(self.active), ctx);
        }
        let format = KeyboardShortcut::new(Modifiers::COMMAND | Modifiers::SHIFT, Key::F);
        if ctx.input_mut(|i| i.consume_shortcut(&format)) && self.mode == Mode::Idle {
            self.format_code(ctx);
        }

        let dropped: Vec<PathBuf> = ctx.input(|i| {
            i.raw
                .dropped_files
                .iter()
                .map(|f| f.path().to_path_buf())
                .collect()
        });
        if let Some(p) = dropped.into_iter().next()
            && !self.s.dirty
        {
            self.load_file(&p);
        }

        if ctx.input(|i| i.viewport().close_requested()) && self.s.dirty && !self.allow_close {
            ctx.send_viewport_cmd(ViewportCommand::CancelClose);
            self.pending = Some(Pending::Quit);
        }

        let title = format!(
            "{} — {}{}",
            self.t().title,
            self.file_name(),
            if self.s.dirty { " •" } else { "" }
        );
        if title != self.title {
            ctx.send_viewport_cmd(ViewportCommand::Title(title.clone()));
            self.title = title;
        }
    }

    fn top_bar(&mut self, ui: &mut Ui) {
        let t = self.t();
        let ctx = ui.ctx().clone();
        egui::Panel::top("top")
            .frame(
                egui::Frame::new()
                    .fill(ui.visuals().panel_fill)
                    .inner_margin(Margin::symmetric(12, 8)),
            )
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.add(
                        egui::Image::new(self.sprites.logo.at(30.0 * ui.pixels_per_point()))
                            .fit_to_exact_size(vec2(30.0, 30.0)),
                    );
                    ui.label(RichText::new(t.title).size(20.0).family(bold()));
                    ui.add_space(12.0);

                    if ui
                        .button(format!("🗋  {}", t.new))
                        .on_hover_text("Ctrl+N")
                        .clicked()
                    {
                        self.request(Pending::New, &ctx);
                    }
                    if ui
                        .button(format!("🗁  {}", t.open))
                        .on_hover_text("Ctrl+O")
                        .clicked()
                    {
                        self.request(Pending::Open, &ctx);
                    }
                    if ui
                        .button(format!("💾  {}", t.save))
                        .on_hover_text("Ctrl+S")
                        .clicked()
                    {
                        self.save(false);
                    }
                    if ui.button(t.save_as.to_string()).clicked() {
                        self.save(true);
                    }
                    if ui.button("🖼").on_hover_text(t.save_picture).clicked() {
                        self.save_picture();
                    }
                    ui.menu_button(format!("📚  {}", t.examples), |ui| {
                        for (i, (name, _)) in EXAMPLES.iter().enumerate() {
                            if ui.button(*name).clicked() {
                                self.request(Pending::Example(i), &ctx);
                            }
                        }
                    });

                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if ui.button(format!("❓  {}", t.help)).clicked() {
                            self.show_help = !self.show_help;
                        }
                        // Setările rămân deschise cât timp se bifează; se închid la click în afară.
                        egui::containers::menu::MenuButton::new(format!("⚙  {}", t.settings))
                            .config(
                                egui::containers::menu::MenuConfig::new()
                                    .close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside),
                            )
                            .ui(ui, |ui| self.settings_menu(ui));
                        ui.menu_button(format!("🌐  {}", self.s.lang.name()), |ui| {
                            for l in Lang::ALL {
                                ui.selectable_value(&mut self.s.lang, l, l.name());
                            }
                        });
                    });
                });
            });
    }

    fn settings_menu(&mut self, ui: &mut Ui) {
        let t = self.t();
        ui.set_min_width(220.0);
        ui.label(RichText::new(t.theme).strong());
        let before = self.s.theme;
        ui.horizontal(|ui| {
            ui.selectable_value(&mut self.s.theme, ThemeChoice::System, t.theme_system);
            ui.selectable_value(
                &mut self.s.theme,
                ThemeChoice::Light,
                format!("☀ {}", t.theme_light),
            );
            ui.selectable_value(
                &mut self.s.theme,
                ThemeChoice::Dark,
                format!("🌙 {}", t.theme_dark),
            );
        });
        if before != self.s.theme {
            self.apply_theme(ui.ctx());
        }
        ui.separator();
        ui.label(RichText::new(t.field).strong());
        let (c, r) = (self.s.cols, self.s.rows);
        ui.add(egui::Slider::new(&mut self.s.cols, 5..=40).text(t.columns));
        ui.add(egui::Slider::new(&mut self.s.rows, 5..=40).text(t.rows));
        if (c, r) != (self.s.cols, self.s.rows) {
            self.reset();
        }
        ui.checkbox(&mut self.s.show_grid, t.show_grid);
        ui.checkbox(&mut self.s.show_jumps, t.show_jumps);
        ui.separator();
        ui.checkbox(&mut self.s.live_check, t.live_check);
        ui.checkbox(&mut self.s.advanced, t.advanced);
        ui.separator();
        ui.label(RichText::new(format!("{} {}", ROBOCERT.display_name, ROBOCERT.version)).weak());
        let check = app_update::texts(self.s.lang.update_lang()).check_button;
        // Portocaliu plin, ca butonul „Execută”.
        let accent = Pal::new(ui.visuals().dark_mode).accent;
        let b = egui::Button::new(
            RichText::new(format!("🔄  {check}"))
                .color(Color32::WHITE)
                .strong(),
        )
        .fill(accent);
        // Spațiu liber înaintea iconului.
        ui.spacing_mut().button_padding.x = 10.0;
        if ui.add_enabled(!self.updater.is_busy(), b).clicked() {
            self.updater.check(ui.ctx());
            ui.close();
        }
    }

    fn status_bar(&mut self, ui: &mut Ui) {
        let t = self.t();
        let pal = Pal::new(ui.visuals().dark_mode);
        let info = status::StatusInfo::new(self);
        egui::Panel::bottom("status")
            .frame(
                egui::Frame::new()
                    .fill(ui.visuals().panel_fill)
                    .inner_margin(Margin::symmetric(14, 6)),
            )
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    let (icon, color, text) = self.status_text(&pal);
                    ui.label(RichText::new(format!("{icon}  {text}")).color(color));
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        // De la dreapta la stânga: ultima celulă din captura originalului e prima aici.
                        for (i, cell) in info.cells(t).into_iter().rev().enumerate() {
                            if i > 0 {
                                ui.separator();
                            }
                            ui.label(RichText::new(cell).color(pal.muted));
                        }
                    });
                });
            });
    }

    fn status_text(&self, pal: &Pal) -> (&'static str, Color32, String) {
        let t = self.t();
        let lang = self.s.lang;
        match &self.status {
            Status::Ready => ("●", pal.muted, t.ready.into()),
            Status::Running => ("▶", pal.accent, t.running.into()),
            Status::Paused => ("⏸", pal.accent, t.paused.into()),
            Status::Finished => ("✔", pal.ok, t.finished.into()),
            Status::Stopped => ("⏹", pal.muted, t.stopped.into()),
            Status::Checked(0, 0) => ("✔", pal.ok, t.no_errors.into()),
            Status::Checked(0, w) => ("✔", pal.ok, (t.summary)(0, *w)),
            Status::Checked(e, w) => ("✖", pal.err, (t.summary)(*e, *w)),
            Status::Compile(e, total) => {
                let more = if *total > 1 {
                    format!("  ({})", (t.summary)(*total, 0))
                } else {
                    String::new()
                };
                (
                    "✖",
                    pal.err,
                    format!(
                        "{} {}: {}{more}",
                        t.error_line,
                        e.line,
                        t.compile_error(lang, &e.kind)
                    ),
                )
            }
            Status::ManualOn => ("✋", pal.accent, t.manual.into()),
            Status::Manual(e) => ("✖", pal.err, t.runtime_error(lang, *e).into()),
            Status::Runtime(e, line) => (
                "✖",
                pal.err,
                format!("{} {line}: {}", t.error_line, t.runtime_error(lang, *e)),
            ),
            Status::File(msg) => ("✖", pal.err, msg.clone()),
        }
    }

    fn editor_panel(&mut self, ui: &mut Ui) {
        let t = self.t();
        let kw = t.kw;
        let ctx = ui.ctx().clone();
        let pal = Pal::new(ui.visuals().dark_mode);
        let editable = self.mode == Mode::Idle;

        egui::Panel::left("editor_panel")
            .default_size(430.0)
            .size_range(300.0..=900.0)
            .frame(
                egui::Frame::new()
                    .fill(ui.visuals().panel_fill)
                    .inner_margin(Margin::same(12)),
            )
            .show(ui, |ui| {
                let (title, format) = ui
                    .horizontal(|ui| {
                        let title = ui.label(RichText::new(t.program).size(16.0).family(bold()));
                        ui.label(
                            RichText::new(format!(
                                "{}{}",
                                self.file_name(),
                                if self.s.dirty { " •" } else { "" }
                            ))
                            .color(pal.muted),
                        );
                        let format = ui
                            .with_layout(Layout::right_to_left(Align::Center), |ui| {
                                ui.add_enabled(
                                    editable,
                                    egui::Button::new(format!("⇥  {}", t.format)),
                                )
                                .on_hover_text("Ctrl+Shift+F")
                                .clicked()
                            })
                            .inner;
                        (title.id, format)
                    })
                    .inner;
                if format {
                    self.format_code(&ctx);
                }
                ui.add_space(6.0);

                // Butoane pentru inserarea comenzilor: întâi cele simple, apoi
                // (dacă sunt arătate) ciclurile, condiția și procedurile.
                let simple: [(String, Color32, Snippet); 6] = [
                    (kw.step.into(), pal.action, Snippet::word(kw.step)),
                    (kw.jump.into(), pal.action, Snippet::word(kw.jump)),
                    (kw.rotate45.into(), pal.action, Snippet::word(kw.rotate45)),
                    (kw.rotate90.into(), pal.action, Snippet::word(kw.rotate90)),
                    (kw.destroy.into(), pal.cond, Snippet::word(kw.destroy)),
                    (kw.rebuild.into(), pal.cond, Snippet::word(kw.rebuild)),
                ];
                let advanced: [(String, Color32, Snippet); 6] = [
                    (
                        format!("{} …", kw.begin),
                        pal.bracket,
                        Snippet::block(kw.begin, kw.step, kw.end),
                    ),
                    (
                        format!("{} N", kw.repeat),
                        pal.control,
                        Snippet::block(
                            &format!("{} 4 {}", kw.repeat, kw.times),
                            kw.step,
                            kw.end_cycle,
                        ),
                    ),
                    (
                        kw.while_.into(),
                        pal.control,
                        Snippet::block(
                            &format!("{} {}", kw.while_, kw.not_border),
                            kw.step,
                            kw.end_cycle,
                        ),
                    ),
                    (kw.if_.into(), pal.control, Snippet::if_else(kw, kw.border)),
                    (
                        kw.procedure.into(),
                        pal.control,
                        Snippet::block(
                            &format!("{} {}", kw.procedure, kw.name),
                            kw.step,
                            kw.end_procedure,
                        ),
                    ),
                    (
                        kw.execute.into(),
                        pal.control,
                        Snippet {
                            before: format!("{} ", kw.execute),
                            demo: kw.name.into(),
                            after: String::new(),
                        },
                    ),
                ];
                let button = |ui: &mut Ui, label: &str, color: Color32| {
                    ui.add(egui::Button::new(
                        RichText::new(label).color(color).family(FontFamily::Monospace),
                    ))
                };
                ui.add_enabled_ui(editable, |ui| {
                    ui.spacing_mut().item_spacing = vec2(6.0, 6.0);
                    ui.horizontal_wrapped(|ui| {
                        for (label, color, snippet) in &simple {
                            if button(ui, label, *color).on_hover_text(snippet.text()).clicked() {
                                self.insert_snippet(snippet);
                            }
                        }
                        // Culorile: un meniu cu cele 16, plus + și −.
                        let mut chosen = None;
                        ui.menu_button(
                            RichText::new(format!("{} ▾", kw.color))
                                .color(pal.cond)
                                .family(FontFamily::Monospace),
                            |ui| {
                                for c in crate::world::Color::ALL {
                                    ui.horizontal(|ui| {
                                        let (swatch, _) = ui.allocate_exact_size(
                                            vec2(14.0, 14.0),
                                            Sense::hover(),
                                        );
                                        ui.painter().rect_filled(swatch, 3.0, field::ink(c, &pal));
                                        ui.painter().rect_stroke(
                                            swatch,
                                            3.0,
                                            Stroke::new(1.0, pal.muted),
                                            egui::StrokeKind::Middle,
                                        );
                                        let label = format!(
                                            "{}  ({})",
                                            kw.colors[c as usize],
                                            t.color_names[c as usize]
                                        );
                                        if ui.add(egui::Button::new(label).frame(false)).clicked() {
                                            chosen = Some(Snippet::color(kw, c));
                                            ui.close();
                                        }
                                    });
                                }
                                ui.separator();
                                for sign in ["+", "-"] {
                                    if ui.button(format!("{}{sign}", kw.color)).clicked() {
                                        chosen = Some(Snippet::word(&format!("{}{sign}", kw.color)));
                                        ui.close();
                                    }
                                }
                            },
                        );
                        if let Some(snippet) = chosen {
                            self.insert_snippet(&snippet);
                        }
                    });
                    if self.s.advanced {
                        ui.horizontal_wrapped(|ui| {
                            for (label, color, snippet) in &advanced {
                                if button(ui, label, *color).on_hover_text(snippet.text()).clicked() {
                                    self.insert_snippet(snippet);
                                }
                            }
                        });
                    }
                });
                ui.add_space(8.0);
                self.problems_panel(ui, &pal);
                egui::Panel::bottom("tab_strip")
                    .frame(egui::Frame::new().inner_margin(Margin::symmetric(0, 4)))
                    .show(ui, |ui| self.tab_strip(ui));

                let frame_fill = if ui.visuals().dark_mode {
                    Color32::from_rgb(0x17, 0x1A, 0x20)
                } else {
                    Color32::WHITE
                };
                egui::Frame::new()
                    .fill(frame_fill)
                    .stroke(ui.visuals().widgets.noninteractive.bg_stroke)
                    .corner_radius(10)
                    .inner_margin(Margin::same(4))
                    .show(ui, |ui| {
                        let mut area = egui::ScrollArea::both().auto_shrink([false, false]);
                        if std::mem::take(&mut self.scroll_top) {
                            area = area.scroll_offset(Vec2::ZERO);
                        }
                        area.show(ui, |ui| {
                            self.code_editor(ui, &pal, editable, title);
                        });
                    });
            });
    }

    fn problems_panel(&mut self, ui: &mut Ui, pal: &Pal) {
        let t = self.t();
        let diags = self.diagnostics();
        let (errors, warnings) = (self.analysis.errors.len(), self.analysis.warnings.len());
        let mut fix = None;
        // Aproximativ o treime din înălțimea disponibilă sub butoane.
        let height = (ui.available_height() * 0.32).clamp(90.0, 280.0);
        egui::Panel::bottom("problems")
            .resizable(false)
            .exact_size(height)
            .frame(egui::Frame::new().inner_margin(Margin {
                left: 0,
                right: 0,
                top: 8,
                bottom: 0,
            }))
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.label(RichText::new(t.problems).size(15.0).family(bold()));
                    if errors > 0 {
                        ui.label(RichText::new(format!("✖ {errors}")).color(pal.err));
                    }
                    if warnings > 0 {
                        ui.label(RichText::new(format!("⚠ {warnings}")).color(pal.warn));
                    }
                });
                ui.add_space(2.0);
                if self.analyzed.is_none() {
                    ui.label(RichText::new(format!("F7 — {}", t.check)).color(pal.muted));
                    return;
                }
                if diags.is_empty() {
                    ui.label(RichText::new(format!("✔  {}", t.no_problems)).color(pal.ok));
                    return;
                }
                egui::ScrollArea::vertical()
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        for d in &diags {
                            ui.horizontal_top(|ui| {
                                let (icon, color) = if d.error {
                                    ("✖", pal.err)
                                } else {
                                    ("⚠", pal.warn)
                                };
                                ui.label(RichText::new(icon).color(color));
                                ui.vertical(|ui| {
                                    let text = RichText::new(format!(
                                        "{} {}: {}",
                                        t.line_short, d.line, d.message
                                    ))
                                    .color(pal.text);
                                    let r = ui
                                        .add(egui::Label::new(text).wrap().sense(Sense::click()))
                                        .on_hover_cursor(egui::CursorIcon::PointingHand);
                                    if r.clicked() {
                                        self.jump_to = Some(d.span.clone());
                                    }
                                    if let Some(h) = &d.hint {
                                        let b = ui
                                            .small_button(
                                                RichText::new(format!("{} → {h}", t.fix))
                                                    .color(pal.ok),
                                            )
                                            .on_hover_text(format!("{} „{h}”?", t.did_you_mean));
                                        if b.clicked() {
                                            fix = Some((d.span.clone(), h.clone()));
                                        }
                                    }
                                });
                            });
                            ui.add_space(2.0);
                        }
                    });
            });
        if let Some((span, hint)) = fix {
            self.apply_fix(span, &hint);
        }
    }

    /// Pune selecția `self.cursor` în starea editorului.
    fn store_cursor(&self, ctx: &egui::Context) {
        if let Some(sel) = &self.cursor {
            let id = egui::Id::unique(EDITOR_ID);
            let mut state = egui::text_edit::TextEditState::load(ctx, id).unwrap_or_default();
            state.cursor.set_char_range(Some(CCursorRange::two(
                CCursor::new(sel.start),
                CCursor::new(sel.end),
            )));
            state.store(ctx, id);
        }
    }

    /// Lista de variante sub comanda scrisă: se deschide când elevul scrie și
    /// se închide când cursorul pleacă sau editorul pierde focusul.
    fn completion_list(&mut self, ui: &Ui, out: &egui::text_edit::TextEditOutput, edited: bool) {
        if out.response.changed() && !edited {
            self.update_completion();
        }
        let Some(c) = &mut self.completion else {
            return;
        };
        let on_list = c
            .rect
            .zip(ui.input(|i| i.pointer.latest_pos()))
            .is_some_and(|(r, p)| r.contains(p));
        let focused = out.response.response.has_focus() || self.focus_editor;
        if self.cursor != Some(c.range.end..c.range.end) || (!focused && !on_list) {
            self.completion = None;
            return;
        }

        let at = out.galley.pos_from_cursor(CCursor::new(c.range.start));
        let pos = out.galley_pos + at.left_bottom().to_vec2() + vec2(0.0, 2.0);
        let mut clicked = None;
        let area = egui::Area::new(out.response.response.id.with("completion"))
            .order(egui::Order::Foreground)
            .fixed_pos(pos)
            .show(ui.ctx(), |ui| {
                egui::Frame::popup(ui.style()).show(ui, |ui| {
                    // Fiecare variantă pe un singur rând, oricât de îngust e panoul.
                    ui.style_mut().wrap_mode = Some(egui::TextWrapMode::Extend);
                    for (i, s) in c.items.iter().enumerate() {
                        let text = RichText::new(s.label()).family(FontFamily::Monospace);
                        if ui.selectable_label(i == c.selected, text).clicked() {
                            clicked = Some(i);
                        }
                    }
                });
            });
        c.rect = Some(area.response.rect);
        if let Some(i) = clicked {
            self.accept_completion(i);
        }
    }

    fn code_editor(&mut self, ui: &mut Ui, pal: &Pal, editable: bool, label: egui::Id) {
        let mono = FontId::monospace(15.0);
        let gutter = 44.0;
        let mut layouter = |ui: &Ui, buf: &dyn TextBuffer, _wrap: f32| {
            let text = buf.as_str();
            let mut job = LayoutJob::default();
            for (range, class) in lang::highlight(text) {
                job.append(
                    &text[range],
                    0.0,
                    TextFormat {
                        font_id: mono.clone(),
                        color: pal.token(class),
                        italics: class == TokenClass::Comment,
                        ..Default::default()
                    },
                );
            }
            job.wrap.max_width = f32::INFINITY;
            ui.fonts_mut(|f| f.layout_job(job))
        };

        let id = egui::Id::unique(EDITOR_ID);
        let mut scroll_to = None;
        if let Some(span) = self.jump_to.take() {
            let a = char_index(&self.s.code, span.start);
            let b = char_index(&self.s.code, span.end);
            self.cursor = Some(a..b);
            self.focus_editor = true;
            scroll_to = Some(a);
        }

        let mut edited = false;
        // Tastele listei de variante: ↑/↓ aleg, Enter/Tab inserează, Esc închide.
        let focused = ui.memory(|m| m.has_focus(id));
        if !editable {
            self.completion = None;
        }
        // La Esc egui scoate deja focusul din editor, la începutul cadrului.
        let esc = ui.input(|i| i.key_pressed(Key::Escape));
        if (focused || esc)
            && let Some(c) = &mut self.completion
        {
            let n = c.items.len();
            let (up, down, accept, close) = ui.input_mut(|i| {
                (
                    i.consume_key(Modifiers::NONE, Key::ArrowUp),
                    i.consume_key(Modifiers::NONE, Key::ArrowDown),
                    i.consume_key(Modifiers::NONE, Key::Enter)
                        || i.consume_key(Modifiers::NONE, Key::Tab),
                    i.consume_key(Modifiers::NONE, Key::Escape),
                )
            });
            if up {
                c.selected = (c.selected + n - 1) % n;
            }
            if down {
                c.selected = (c.selected + 1) % n;
            }
            let selected = c.selected;
            if close {
                self.completion = None;
                self.focus_editor = true;
            } else if accept {
                self.accept_completion(selected);
                self.store_cursor(ui.ctx());
                edited = true;
            }
        }

        // Enter e tratat aici, ca rândul nou să primească indentarea blocului.
        if editable
            && ui.memory(|m| m.has_focus(id))
            && let Some(mut state) = egui::text_edit::TextEditState::load(ui.ctx(), id)
            && let Some(range) = state.cursor.char_range()
            && ui.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Enter))
        {
            let r = range.as_sorted_char_range();
            let at = self.new_line(r.start.into()..r.end.into());
            state
                .cursor
                .set_char_range(Some(CCursorRange::one(CCursor::new(at))));
            state.store(ui.ctx(), id);
            edited = true;
        }

        let bg = ui.painter().add(Shape::Noop);
        let out = egui::TextEdit::multiline(&mut self.s.code)
            .id(id)
            .font(mono.clone())
            .code_editor()
            .frame(egui::Frame::NONE.inner_margin(Margin {
                left: gutter as i8,
                right: 8,
                top: 6,
                bottom: 6,
            }))
            .lock_focus(true)
            .interactive(editable)
            .desired_width(f32::INFINITY)
            .desired_rows(30)
            .layouter(&mut layouter)
            .show(ui);
        let _ = out.response.response.clone().labelled_by(label);

        if out.response.changed() || edited {
            self.s.dirty = true;
            if !matches!(self.status, Status::Ready) {
                self.status = Status::Ready;
                self.error_line = None;
            }
        }
        if let Some(r) = out.cursor_range {
            let r = r.as_sorted_char_range();
            self.cursor = Some(r.start.into()..r.end.into());
        }
        if std::mem::take(&mut self.focus_editor) {
            // Fără focus, egui strânge selecția la cursor: o pune la loc.
            self.store_cursor(ui.ctx());
            out.response.response.request_focus();
        }
        self.completion_list(ui, &out, edited);

        let diags = if self.analyzed.as_ref() == Some(&self.s.code) {
            self.diagnostics()
        } else {
            Vec::new()
        };
        let error_lines: std::collections::HashSet<usize> =
            diags.iter().filter(|d| d.error).map(|d| d.line).collect();
        let warning_lines: std::collections::HashSet<usize> =
            diags.iter().filter(|d| !d.error).map(|d| d.line).collect();

        // Numerele rândurilor și evidențierea rândului curent / cu eroare.
        let painter = ui.painter().clone();
        let full = out.response.rect;
        let mut line = 1;
        let mut first_row = true;
        let mut highlight = Vec::new();
        for row in &out.galley.rows {
            let r = row.rect().translate(out.galley_pos.to_vec2());
            if first_row {
                let marked = error_lines.contains(&line) || Some(line) == self.error_line;
                let color = if Some(line) == self.line || marked {
                    pal.text
                } else {
                    pal.muted
                };
                painter.text(
                    pos2(full.left() + gutter - 12.0, r.center().y),
                    Align2::RIGHT_CENTER,
                    line.to_string(),
                    FontId::monospace(12.5),
                    color,
                );
                if Some(line) == self.line {
                    painter.text(
                        pos2(full.left() + 4.0, r.center().y),
                        Align2::LEFT_CENTER,
                        "▶",
                        FontId::proportional(11.0),
                        pal.accent,
                    );
                } else if marked {
                    painter.circle_filled(pos2(full.left() + 9.0, r.center().y), 4.0, pal.err);
                } else if warning_lines.contains(&line) {
                    let c = pos2(full.left() + 9.0, r.center().y);
                    let tri = vec![c + vec2(0.0, -4.5), c + vec2(4.5, 3.5), c + vec2(-4.5, 3.5)];
                    painter.add(Shape::convex_polygon(tri, pal.warn, Stroke::NONE));
                }
            }
            let fill = if Some(line) == self.error_line || error_lines.contains(&line) {
                Some(pal.error_line)
            } else if Some(line) == self.line {
                Some(pal.current_line)
            } else {
                None
            };
            if let Some(fill) = fill {
                let rect = Rect::from_x_y_ranges(
                    full.left()..=full.right().max(ui.clip_rect().right()),
                    r.y_range(),
                );
                highlight.push(Shape::rect_filled(rect, 3.0, fill));
            }
            first_row = row.ends_with_newline;
            if row.ends_with_newline {
                line += 1;
            }
        }
        ui.painter().set(bg, Shape::Vec(highlight));

        // Sublinierea ondulată a cuvintelor greșite, cu explicație la hover.
        let gp = out.galley_pos.to_vec2();
        let hover = out.response.response.hover_pos();
        let mut tooltip = None;
        for d in &diags {
            let a = char_index(&self.s.code, d.span.start);
            let b = char_index(&self.s.code, d.span.end).max(a);
            let ra = out.galley.pos_from_cursor(CCursor::new(a)).translate(gp);
            let rb = out.galley.pos_from_cursor(CCursor::new(b)).translate(gp);
            let same_row = (ra.center().y - rb.center().y).abs() < 1.0;
            let x1 = if same_row && b > a {
                rb.left()
            } else {
                ra.left() + 10.0
            };
            let color = if d.error { pal.err } else { pal.warn };
            wavy_underline(&painter, ra.left(), x1, ra.bottom() - 1.0, color);
            let hit =
                Rect::from_x_y_ranges(ra.left() - 2.0..=x1 + 2.0, ra.top()..=ra.bottom() + 2.0);
            if hover.is_some_and(|p| hit.contains(p)) {
                tooltip = Some(d);
            }
        }
        if let Some(d) = tooltip {
            let t = self.t();
            let _ = out.response.response.clone().on_hover_ui_at_pointer(|ui| {
                ui.label(RichText::new(&d.message).color(if d.error { pal.err } else { pal.warn }));
                if let Some(h) = &d.hint {
                    ui.label(format!("{} „{h}”?", t.did_you_mean));
                }
            });
        }
        if let Some(a) = scroll_to {
            let r = out.galley.pos_from_cursor(CCursor::new(a)).translate(gp);
            ui.scroll_to_rect(r.expand(40.0), None);
        }

        // Derulează la rândul care se execută.
        if let (Some(cur), Mode::Running | Mode::Paused) = (self.line, self.mode) {
            let mut l = 1;
            for row in &out.galley.rows {
                if l == cur {
                    let r = row.rect().translate(out.galley_pos.to_vec2());
                    ui.scroll_to_rect(r.expand(30.0), None);
                    break;
                }
                if row.ends_with_newline {
                    l += 1;
                }
            }
        }
    }

    fn controls(&mut self, ui: &mut Ui) {
        let t = self.t();
        let pal = Pal::new(ui.visuals().dark_mode);
        let now = ui.input(|i| i.time);
        // Se rupe pe două rânduri când fereastra e îngustă.
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().button_padding = vec2(9.0, 7.0);
            if self.mode == Mode::Running {
                let b = egui::Button::new(
                    RichText::new(format!("⏸  {}", t.pause))
                        .color(Color32::WHITE)
                        .strong(),
                )
                .fill(pal.accent);
                if ui.add(b).on_hover_text("F5").clicked() {
                    self.pause();
                }
            } else {
                let b = egui::Button::new(
                    RichText::new(format!("▶  {}", t.run))
                        .color(Color32::WHITE)
                        .strong(),
                )
                .fill(pal.accent);
                if ui.add(b).on_hover_text("F5").clicked() {
                    self.run();
                }
            }
            if ui
                .button(format!("⏭  {}", t.step_once))
                .on_hover_text("F6")
                .clicked()
            {
                self.step_once(now);
            }
            if ui
                .add_enabled(
                    self.mode != Mode::Idle,
                    egui::Button::new(format!("⏹  {}", t.stop)),
                )
                .on_hover_text("Esc")
                .clicked()
            {
                self.stop();
            }
            if ui.button(format!("↺  {}", t.reset)).clicked() {
                self.reset();
            }
            if ui
                .button(format!("✔  {}", t.check))
                .on_hover_text("F7")
                .clicked()
            {
                self.check();
            }

            if ui
                .add(egui::Button::selectable(self.manual, "✋"))
                .on_hover_text(t.manual)
                .clicked()
            {
                self.toggle_manual();
            }

            ui.add_space(4.0);
            // Viteza: un glisor cu iepure / broască țestoasă la capete ar cere fonturi în plus;
            // eticheta apare la hover, ca să încapă totul pe un rând la 1280 px.
            ui.label(RichText::new("🐢").color(pal.muted));
            ui.spacing_mut().slider_width = 70.0;
            ui.add_enabled(
                !self.s.instant,
                egui::Slider::new(&mut self.s.speed, 1.0..=10.0)
                    .step_by(1.0)
                    .show_value(false),
            )
            .on_hover_text(t.speed);
            ui.toggle_value(&mut self.s.instant, "⚡").on_hover_text(t.instant);
        });
    }

    fn help_window(&mut self, ctx: &egui::Context) {
        let t = self.t();
        let pal = Pal::new(ctx.global_style().visuals.dark_mode);
        let mut open = self.show_help;
        egui::Window::new(format!("❓ {}", t.help))
            .open(&mut open)
            .default_size([560.0, 600.0])
            .default_pos(ctx.content_rect().right_top() + vec2(-600.0, 70.0))
            .resizable(true)
            .collapsible(false)
            .show(ctx, |ui| {
                egui::ScrollArea::vertical().show(ui, |ui| {
                    for (syntax, desc) in t.help_text {
                        ui.add_space(4.0);
                        ui.label(
                            RichText::new(*syntax)
                                .family(FontFamily::Monospace)
                                .color(pal.control)
                                .size(14.5),
                        );
                        ui.label(*desc);
                    }
                    ui.add_space(10.0);
                    ui.separator();
                    egui::Grid::new("kw_table")
                        .striped(true)
                        .spacing([18.0, 6.0])
                        .show(ui, |ui| {
                            for l in Lang::ALL {
                                ui.label(RichText::new(l.name()).strong());
                            }
                            ui.end_row();
                            let rows: [fn(&Keywords) -> &'static str; 20] = [
                                |k| k.begin,
                                |k| k.end,
                                |k| k.step,
                                |k| k.jump,
                                |k| k.rotate45,
                                |k| k.color,
                                |k| k.destroy,
                                |k| k.rebuild,
                                |k| k.repeat,
                                |k| k.times,
                                |k| k.while_,
                                |k| k.end_cycle,
                                |k| k.if_,
                                |k| k.then,
                                |k| k.else_,
                                |k| k.end_if,
                                |k| k.not_border,
                                |k| k.not_line,
                                |k| k.procedure,
                                |k| k.execute,
                            ];
                            for f in rows {
                                for l in Lang::ALL {
                                    ui.label(
                                        RichText::new(f(l.t().kw)).family(FontFamily::Monospace),
                                    );
                                }
                                ui.end_row();
                            }
                        });
                    ui.add_space(10.0);
                    ui.separator();
                    ui.label(RichText::new(t.shortcuts).color(pal.muted));
                    ui.add_space(6.0);
                    ui.label(RichText::new(t.about).color(pal.muted));
                    ui.add_space(10.0);
                    ui.separator();
                    ui.add_space(4.0);
                    egui::Grid::new("author")
                        .num_columns(2)
                        .spacing([10.0, 6.0])
                        .show(ui, |ui| {
                            ui.label(RichText::new(format!("{}:", t.author)).color(pal.muted));
                            ui.label(RichText::new("Nicolae Postica").strong());
                            ui.end_row();
                            for (label, text, url) in [
                                (
                                    t.website,
                                    "https://nazdravan.github.io/robocert/",
                                    "https://nazdravan.github.io/robocert/",
                                ),
                                (
                                    t.email,
                                    "nicolae.postica2@gmail.com",
                                    "mailto:nicolae.postica2@gmail.com",
                                ),
                                (
                                    t.source,
                                    "https://github.com/nazdravan/robocert",
                                    "https://github.com/nazdravan/robocert",
                                ),
                            ] {
                                ui.label(RichText::new(format!("{label}:")).color(pal.muted));
                                ui.hyperlink_to(RichText::new(text).underline(), url);
                                ui.end_row();
                            }
                        });
                    ui.add_space(4.0);
                    ui.label(
                        RichText::new(concat!("v", env!("CARGO_PKG_VERSION")))
                            .color(pal.muted)
                            .small(),
                    );
                });
            });
        self.show_help = open;
    }

    fn unsaved_dialog(&mut self, ctx: &egui::Context) {
        let Some(p) = self.pending else { return };
        let t = self.t();
        let mut choice = None;
        egui::Modal::new(egui::Id::unique("unsaved")).show(ctx, |ui| {
            ui.set_width(360.0);
            ui.heading(t.unsaved_title);
            ui.add_space(6.0);
            ui.label(t.unsaved_text);
            ui.add_space(12.0);
            ui.horizontal(|ui| {
                if ui.button(format!("💾  {}", t.save)).clicked() {
                    choice = Some(0);
                }
                if ui.button(t.discard).clicked() {
                    choice = Some(1);
                }
                if ui.button(t.cancel).clicked() {
                    choice = Some(2);
                }
            });
        });
        match choice {
            Some(0) => {
                self.pending = None;
                if self.save(false) {
                    self.perform(p, ctx);
                }
            }
            Some(1) => {
                self.pending = None;
                self.s.dirty = false;
                self.perform(p, ctx);
            }
            Some(_) => self.pending = None,
            None => {}
        }
    }
}

impl eframe::App for RobocertApp {
    fn logic(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.shortcuts(ctx);
        self.manual_keys(ctx);
        self.refresh_analysis();
        self.drive(ctx);
    }

    fn ui(&mut self, ui: &mut Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        self.top_bar(ui);
        self.status_bar(ui);
        self.editor_panel(ui);
        egui::CentralPanel::default()
            .frame(
                egui::Frame::new()
                    .fill(ui.visuals().extreme_bg_color)
                    .inner_margin(Margin::same(14)),
            )
            .show(ui, |ui| {
                self.controls(ui);
                self.manual_panel(ui);
                ui.add_space(8.0);
                self.field(ui);
            });

        self.help_window(&ctx);
        self.unsaved_dialog(&ctx);
        let lang = self.s.lang.update_lang();
        if let Some(app_update::UpdaterEvent::RestartRequested) = self.updater.show(&ctx, lang) {
            self.request(Pending::Restart, &ctx);
        }
    }

    fn save(&mut self, storage: &mut dyn eframe::Storage) {
        self.s.tabs = self.tabs_for_storage();
        self.s.active_tab = self.active;
        eframe::set_value(storage, STORAGE_KEY, &self.s);
        self.s.tabs.clear();
    }
}

/// Indexul caracterului (pentru cursorul editorului) la o poziție în octeți.
fn char_index(s: &str, byte: usize) -> usize {
    let mut b = byte.min(s.len());
    while !s.is_char_boundary(b) {
        b -= 1;
    }
    s[..b].chars().count()
}

/// Poziția cursorului (în caractere) după o formatare care schimbă doar
/// spațiile și rândurile: rămâne lângă același caracter vizibil.
fn respaced_cursor(old: &str, new: &str, at: usize) -> usize {
    let visible = old.chars().take(at).filter(|c| !c.is_whitespace()).count();
    // Lipit de textul din stânga rămâne după el; altfel trece la textul următor.
    let after_text = at > 0 && old.chars().nth(at - 1).is_some_and(|c| !c.is_whitespace());
    let mut seen = 0;
    for (i, c) in new.chars().enumerate() {
        if seen == visible && (after_text || !c.is_whitespace()) {
            return i;
        }
        if !c.is_whitespace() {
            seen += 1;
        }
    }
    new.chars().count()
}

/// Pune pe rândurile `lines` indentarea dată de formatare; restul rămâne.
fn reindent_lines(code: &str, lines: std::ops::RangeInclusive<usize>) -> String {
    let formatted = lang::format(code);
    let out: Vec<&str> = code
        .split('\n')
        .zip(formatted.split('\n'))
        .enumerate()
        .map(|(i, (old, f))| if lines.contains(&i) { f } else { old })
        .collect();
    out.join("\n")
}

/// Poziția cursorului (în caractere) după reindentare: rămâne pe același
/// caracter din rând; din spațiile de la început trece la primul cuvânt.
fn reindented_cursor(old: &str, new: &str, at: usize) -> usize {
    let indent = |l: &str| l.chars().take_while(|c| c.is_whitespace()).count();
    let (mut old_start, mut new_start) = (0, 0);
    for (o, n) in old.split('\n').zip(new.split('\n')) {
        let (old_len, new_len) = (o.chars().count(), n.chars().count());
        if at <= old_start + old_len {
            let col = (at - old_start).saturating_sub(indent(o)) + indent(n);
            return new_start + col.min(new_len);
        }
        old_start += old_len + 1;
        new_start += new_len + 1;
    }
    new.chars().count()
}

fn wavy_underline(painter: &egui::Painter, x0: f32, x1: f32, y: f32, color: Color32) {
    let mut points = Vec::new();
    let mut x = x0;
    while x <= x1 {
        let phase = ((x - x0) / 2.0) as i32 % 2;
        points.push(pos2(x, y + if phase == 0 { -1.2 } else { 1.2 }));
        x += 2.0;
    }
    if points.len() >= 2 {
        painter.add(Shape::line(points, Stroke::new(1.3, color)));
    }
}

fn ease(t: f32) -> f32 {
    t * t * (3.0 - 2.0 * t)
}

fn bold() -> FontFamily {
    FontFamily::Name("bold".into())
}


fn setup_style(ctx: &egui::Context) {
    let mut fonts = egui::FontDefinitions::default();
    let data = |b: &'static [u8]| Arc::new(egui::FontData::from_static(b));
    fonts.font_data.insert(
        "noto".into(),
        data(include_bytes!("../assets/fonts/NotoSans-Regular.ttf")),
    );
    fonts.font_data.insert(
        "noto-bold".into(),
        data(include_bytes!("../assets/fonts/NotoSans-Bold.ttf")),
    );
    fonts.font_data.insert(
        "fira".into(),
        data(include_bytes!("../assets/fonts/FiraCode-Regular.ttf")),
    );
    let prop = fonts.families.entry(FontFamily::Proportional).or_default();
    prop.insert(0, "noto".into());
    // Fira Code are săgețile și simbolurile care lipsesc din Noto Sans.
    prop.push("fira".into());
    let mut bold_family = vec!["noto-bold".to_string()];
    bold_family.extend(prop.iter().cloned());
    fonts
        .families
        .entry(FontFamily::Monospace)
        .or_default()
        .insert(0, "fira".into());
    fonts.families.insert(bold(), bold_family);
    ctx.set_fonts(fonts);

    ctx.all_styles_mut(|style| {
        use egui::TextStyle::*;
        style.text_styles.insert(Body, FontId::proportional(14.5));
        style.text_styles.insert(Button, FontId::proportional(14.5));
        style.text_styles.insert(Heading, FontId::new(19.0, bold()));
        style.text_styles.insert(Small, FontId::proportional(12.0));
        style.text_styles.insert(Monospace, FontId::monospace(14.5));
        style.spacing.item_spacing = vec2(8.0, 6.0);
        style.spacing.button_padding = vec2(10.0, 5.0);
        style.spacing.interact_size.y = 28.0;
        style.spacing.slider_width = 140.0;
        let r = CornerRadius::same(8);
        let v = &mut style.visuals;
        v.widgets.noninteractive.corner_radius = r;
        v.widgets.inactive.corner_radius = r;
        v.widgets.hovered.corner_radius = r;
        v.widgets.active.corner_radius = r;
        v.widgets.open.corner_radius = r;
        v.window_corner_radius = CornerRadius::same(12);
        v.menu_corner_radius = CornerRadius::same(10);
    });

    ctx.style_mut_of(Theme::Light, |s| {
        let v = &mut s.visuals;
        v.panel_fill = Color32::from_rgb(0xF7, 0xF5, 0xF1);
        v.extreme_bg_color = Color32::from_rgb(0xEE, 0xEB, 0xE4);
        v.window_fill = Color32::from_rgb(0xFF, 0xFE, 0xFB);
        v.widgets.inactive.weak_bg_fill = Color32::from_rgb(0xEA, 0xE6, 0xDE);
        v.widgets.inactive.bg_fill = Color32::from_rgb(0xEA, 0xE6, 0xDE);
        v.widgets.hovered.weak_bg_fill = Color32::from_rgb(0xE0, 0xDB, 0xD0);
        v.selection.bg_fill = Color32::from_rgb(0xF9, 0xC8, 0x9B);
        v.selection.stroke = Stroke::new(1.0, Color32::from_rgb(0xC2, 0x55, 0x0C));
        v.hyperlink_color = Color32::from_rgb(0xC2, 0x55, 0x0C);
    });
    ctx.style_mut_of(Theme::Dark, |s| {
        let v = &mut s.visuals;
        v.panel_fill = Color32::from_rgb(0x1C, 0x1F, 0x26);
        v.extreme_bg_color = Color32::from_rgb(0x14, 0x16, 0x1B);
        v.window_fill = Color32::from_rgb(0x22, 0x26, 0x2E);
        v.widgets.inactive.weak_bg_fill = Color32::from_rgb(0x2C, 0x31, 0x3B);
        v.widgets.inactive.bg_fill = Color32::from_rgb(0x2C, 0x31, 0x3B);
        v.widgets.hovered.weak_bg_fill = Color32::from_rgb(0x38, 0x3E, 0x4A);
        v.selection.bg_fill = Color32::from_rgb(0x8A, 0x4A, 0x1A);
        v.selection.stroke = Stroke::new(1.0, Color32::from_rgb(0xF0, 0x8A, 0x3C));
        v.hyperlink_color = Color32::from_rgb(0xF0, 0x8A, 0x3C);
    });
}

mod doc;
mod field;
mod manual;
mod status;

#[cfg(test)]
mod tests {
    use super::*;

    /// Robotul din colțul (0, 0), la mărimea maximă, încape în zona câmpului.
    #[test]
    fn robot_fits_in_top_left_corner() {
        for area in [
            Rect::from_min_size(pos2(500.0, 140.0), vec2(1500.0, 1050.0)),
            Rect::from_min_size(pos2(0.0, 0.0), vec2(800.0, 600.0)),
        ] {
            let (origin, cell) = field_layout(area, 16.0, 20.0);
            let half = sprite_size(cell) / 2.0;
            assert!(origin.y - half >= area.top(), "robotul iese sus");
            assert!(origin.x - half >= area.left(), "robotul iese în stânga");
            assert!(origin.y + cell * 20.0 <= area.bottom());
        }
    }

    #[test]
    fn examples_compile() {
        for (name, bytes) in EXAMPLES {
            assert!(lang::compile(&rbc::read(bytes)).is_ok(), "{name}");
        }
        assert!(lang::compile(DEFAULT_PROGRAM).is_ok());
    }

    /// Teste de interfață fără fereastră: apasă butoanele reale și,
    /// dacă `ROBOCERT_SHOTS` e setat, salvează capturi PNG în acel director.
    mod ui {
        use super::*;
        use egui_kittest::Harness;
        use egui_kittest::kittest::Queryable;

        fn harness<'a>() -> Harness<'a, RobocertApp> {
            Harness::builder()
                .with_size(vec2(1280.0, 800.0))
                .wgpu()
                .build_eframe(|cc| RobocertApp::new(cc, None))
        }

        fn shot(h: &mut Harness<'_, RobocertApp>, name: &str) {
            if let Ok(dir) = std::env::var("ROBOCERT_SHOTS") {
                h.render()
                    .unwrap()
                    .save(format!("{dir}/{name}.png"))
                    .unwrap();
            }
        }

        fn run_until_idle(h: &mut Harness<'_, RobocertApp>) {
            for _ in 0..20_000 {
                h.step();
                if h.state().mode == Mode::Idle && h.state().anim.is_none() {
                    break;
                }
            }
            h.step();
        }

        fn example(name: &str) -> String {
            rbc::read(EXAMPLES.iter().find(|(n, _)| *n == name).unwrap().1)
        }

        #[test]
        fn settings_stay_open_after_checkbox() {
            let mut h = harness();
            h.run_steps(3);
            h.get_by_label("⚙  Setări").click();
            h.run_steps(3);
            let grid = h.state().s.show_grid;
            h.get_by_label("Arată grila").click();
            h.run_steps(3);
            assert_eq!(h.state().s.show_grid, !grid);
            h.get_by_label("Arată comenzile avansate").click();
            h.run_steps(3);
            assert!(!h.state().s.advanced);
            assert!(
                h.query_by_label("Arată grila").is_some(),
                "setările s-au închis"
            );
        }

        #[test]
        fn settings_has_update_button() {
            for (lang, label, menu) in [
                (Lang::Ro, "🔄  Caută actualizări", "⚙  Setări"),
                (Lang::En, "🔄  Check for updates", "⚙  Settings"),
            ] {
                let mut h = harness();
                h.state_mut().s.lang = lang;
                h.run_steps(3);
                h.get_by_label(menu).click();
                h.run_steps(3);
                h.get_by_label(label);
            }
        }

        #[test]
        fn restart_asks_about_unsaved() {
            let mut h = harness();
            h.run_steps(3);
            h.state_mut().s.dirty = true;
            h.state_mut()
                .updater
                .set_state_for_test(app_update::State::Ready {
                    version: "9.9.9".into(),
                });
            h.run_steps(3);
            h.get_by_label("Repornește").click();
            h.run_steps(3);
            assert!(matches!(h.state().pending, Some(Pending::Restart)));
            h.get_by_label("Anulare").click();
            h.run_steps(3);
            assert!(h.state().pending.is_none());
            assert!(!h.state().restarted_for_test);
        }

        #[test]
        fn help_shows_author_links_apart() {
            for (lang, labels) in [
                (Lang::Ro, ["Pagina web:", "Email:", "Cod sursă:"]),
                (Lang::En, ["Website:", "Email:", "Source:"]),
                (Lang::Ru, ["Сайт:", "Почта:", "Исходный код:"]),
            ] {
                let mut h = harness();
                h.ctx.set_theme(ThemePreference::Light);
                h.state_mut().s.lang = lang;
                h.state_mut().show_help = true;
                h.run_steps(3);
                for l in labels {
                    h.get_by_label(l);
                }
                for link in [
                    "https://nazdravan.github.io/robocert/",
                    "nicolae.postica2@gmail.com",
                    "https://github.com/nazdravan/robocert",
                ] {
                    h.get_by_role_and_label(egui::accesskit::Role::Link, link)
                        .scroll_to_me();
                }
                h.run_steps(3);
                shot(&mut h, &format!("help-author-{lang:?}"));
            }
        }

        #[test]
        fn status_bar_shows_robot_and_conditions() {
            let mut h = harness();
            h.run_steps(3);
            for label in [
                "Câmp: 16 × 20",
                "Robot: x=0, y=0",
                "Linie [0]",
                "Margine [0]",
                "Total rânduri: 7",
            ] {
                h.get_by_label(label);
            }
            h.state_mut().world.apply(Action::Rotate90).unwrap();
            h.state_mut().world.apply(Action::Rotate90).unwrap();
            h.run_steps(2);
            h.get_by_label("Linie [1]");
            h.get_by_label("Margine [1]");
            h.state_mut().s.lang = Lang::Ru;
            h.run_steps(2);
            h.get_by_label("Поле: 16 × 20");
            h.get_by_label("Край [1]");
        }

        #[test]
        fn open_example_runs_instant_and_draws() {
            let mut h = harness();
            h.ctx.set_theme(ThemePreference::Light);
            h.run_steps(3);
            let ctx = h.ctx.clone();
            h.state_mut().perform(Pending::Example(0), &ctx);
            h.state_mut().s.instant = true;
            h.run_steps(2);
            h.get_by_label("▶  Execută").click();
            run_until_idle(&mut h);
            assert!(matches!(h.state().status, Status::Finished));
            assert_eq!(h.state().world.segments.len(), 196);
            shot(&mut h, "screenshot");
        }

        #[test]
        fn save_writes_rbc_rtf() {
            let dir = std::env::temp_dir().join(format!("robocert-test-{}", std::process::id()));
            std::fs::create_dir_all(&dir).unwrap();
            let path = dir.join("program.rbc");
            let mut h = harness();
            h.run_steps(2);
            h.state_mut().s.code = "INCEPUT DE ALGORITM\nPAS\nCULOARE=ROȘU\nSFIRSIT DE ALGORITM".into();
            h.state_mut().s.path = Some(path.clone());
            assert!(h.state_mut().save(false));
            let bytes = std::fs::read(&path).unwrap();
            assert!(bytes.starts_with(b"{\\rtf1"));
            assert_eq!(rbc::read(&bytes), h.state().s.code);
            h.state_mut().load_file(&path);
            assert_eq!(h.state().s.code, "INCEPUT DE ALGORITM\nPAS\nCULOARE=ROȘU\nSFIRSIT DE ALGORITM");
            std::fs::remove_dir_all(dir).unwrap();
        }

        #[test]
        fn save_picture_writes_png() {
            let dir = std::env::temp_dir().join(format!("robocert-pic-{}", std::process::id()));
            std::fs::create_dir_all(&dir).unwrap();
            let path = dir.join("camp.png");
            let mut h = harness();
            h.run_steps(2);
            h.get_by_label("🖼");
            h.state_mut().world.apply(Action::Step).unwrap();
            assert!(h.state_mut().save_picture_to(&path));
            let bytes = std::fs::read(&path).unwrap();
            assert!(bytes.starts_with(b"\x89PNG"));
            std::fs::remove_dir_all(dir).unwrap();
        }

        fn open_example(h: &mut Harness<'_, RobocertApp>, i: usize) {
            let ctx = h.ctx.clone();
            h.state_mut().request(Pending::Example(i), &ctx);
            h.run_steps(2);
        }

        #[test]
        fn opening_second_file_adds_tab() {
            let mut h = harness();
            h.run_steps(2);
            assert_eq!(h.state().tab_count(), 1);
            // Primul exemplu înlocuiește programul neatins de la pornire.
            open_example(&mut h, 0);
            assert_eq!(h.state().tab_count(), 1);
            open_example(&mut h, 1);
            assert_eq!(h.state().tab_count(), 2);
            assert_eq!(h.state().active, 1);
            assert_eq!(h.state().s.code, rbc::read(EXAMPLES[1].1));
            assert_eq!(h.state().file_name(), EXAMPLES[1].0);
            // Tab-urile se văd sub editor, cu numele exemplelor.
            assert_eq!(h.query_all_by_label(EXAMPLES[0].0).count(), 1);
            // Al doilea apare și în tab, și în titlul editorului.
            assert_eq!(h.query_all_by_label(EXAMPLES[1].0).count(), 2);
            // Același exemplu deschis a doua oară activează tab-ul existent.
            open_example(&mut h, 0);
            assert_eq!(h.state().tab_count(), 2);
            assert_eq!(h.state().active, 0);
        }

        #[test]
        fn tabs_keep_their_own_field() {
            let mut h = harness();
            h.state_mut().s.instant = true;
            open_example(&mut h, 0);
            h.state_mut().start(Mode::Running);
            run_until_idle(&mut h);
            assert_eq!(h.state().world.segments.len(), 196);
            open_example(&mut h, 2);
            assert!(h.state().world.segments.is_empty());
            h.get_by_label(EXAMPLES[0].0).click();
            h.run_steps(2);
            assert_eq!(h.state().active, 0);
            assert_eq!(h.state().world.segments.len(), 196);
            assert_eq!(h.state().s.code, rbc::read(EXAMPLES[0].1));
            shot(&mut h, "11-tabs");
        }

        #[test]
        fn running_tab_pauses_when_switching() {
            let mut h = harness();
            open_example(&mut h, 0);
            h.state_mut().start(Mode::Running);
            h.run_steps(5);
            open_example(&mut h, 1);
            assert_eq!(h.state().mode, Mode::Idle);
            h.state_mut().switch_tab(0);
            h.run_steps(2);
            assert_eq!(h.state().mode, Mode::Paused);
        }

        #[test]
        fn new_button_opens_tab_and_ctrl_w_closes_it() {
            let mut h = harness();
            h.run_steps(2);
            h.get_by_label("🗋  Nou").click();
            h.run_steps(2);
            assert_eq!(h.state().tab_count(), 2);
            assert_eq!(h.state().s.code, "INCEPUT DE ALGORITM\n\nSFIRSIT DE ALGORITM\n");
            h.key_press_modifiers(Modifiers::COMMAND, Key::W);
            h.run_steps(2);
            assert_eq!(h.state().tab_count(), 1);
            assert_eq!(h.state().s.code, DEFAULT_PROGRAM);
        }

        #[test]
        fn reopening_modified_file_keeps_edits() {
            let dir = std::env::temp_dir().join(format!("robocert-reopen-{}", std::process::id()));
            std::fs::create_dir_all(&dir).unwrap();
            let path = dir.join("z.rbc");
            std::fs::write(&path, lang::to_rbc("INCEPUT DE ALGORITM\nPAS\nSFIRSIT DE ALGORITM")).unwrap();
            let mut h = harness();
            h.run_steps(2);
            h.state_mut().open_path(&path);
            h.state_mut().s.code.push_str("\nSALT");
            h.state_mut().s.dirty = true;
            h.state_mut().new_tab();
            h.state_mut().open_path(&path);
            assert_eq!(h.state().tab_count(), 2);
            assert!(h.state().s.dirty, "modificările nesalvate s-au pierdut");
            assert!(h.state().s.code.ends_with("SALT"));
            std::fs::remove_dir_all(dir).unwrap();
        }

        #[test]
        fn closing_modified_tab_asks() {
            let mut h = harness();
            h.run_steps(2);
            h.state_mut().new_tab();
            h.state_mut().s.code.push_str("PAS\n");
            h.state_mut().s.dirty = true;
            h.run_steps(2);
            let ctx = h.ctx.clone();
            h.state_mut().request(Pending::CloseTab(1), &ctx);
            h.run_steps(2);
            assert!(matches!(h.state().pending, Some(Pending::CloseTab(1))));
            h.get_by_label("Nu salva").click();
            h.run_steps(2);
            assert_eq!(h.state().tab_count(), 1);
            assert_eq!(h.state().s.code, DEFAULT_PROGRAM);
            // Ultimul tab nu se închide, ci se golește.
            h.state_mut().request(Pending::CloseTab(0), &ctx);
            h.run_steps(2);
            assert_eq!(h.state().tab_count(), 1);
            assert_eq!(h.state().s.code, "INCEPUT DE ALGORITM\n\nSFIRSIT DE ALGORITM\n");
        }

        #[test]
        fn manual_moves_robot() {
            let mut h = harness();
            h.run_steps(2);
            let code = h.state().s.code.clone();
            h.get_by_label("✋").click();
            h.run_steps(2);
            assert!(h.state().manual);
            h.get_by_label("↑ PAS").click();
            h.run_steps(30);
            assert_eq!(h.state().world.pos, (1, 0));
            assert_eq!(h.state().world.segments.len(), 1);
            assert_eq!(h.state().s.code, code, "fără înregistrare editorul nu se schimbă");
            // Execută e oprit cât e regimul manual pornit.
            h.get_by_label("▶  Execută").click();
            h.run_steps(2);
            assert_eq!(h.state().mode, Mode::Idle);
            shot(&mut h, "12-manual");
        }

        #[test]
        fn manual_records_commands() {
            let mut h = harness();
            h.state_mut().s.code = String::new();
            h.run_steps(2);
            h.get_by_label("✋").click();
            h.run_steps(2);
            h.get_by_label("Înregistrează algoritmul").click();
            h.run_steps(2);
            for b in ["↑ PAS", "↻ ROTIRE 90", "↗ SALT", "↻ ROTIRE 45", "↑ PAS"] {
                h.get_by_label(b).click();
                h.run_steps(30);
            }
            assert_eq!(
                h.state().s.code,
                "INCEPUT DE ALGORITM\nPAS\nROTIRE 90\nSALT\nROTIRE 45\nPAS\nSFIRSIT DE ALGORITM\n"
            );
            // Programul înregistrat, rulat, ajunge în aceeași stare.
            let (pos, dir, segs) = {
                let w = &h.state().world;
                (w.pos, w.dir, w.segments.len())
            };
            let mut vm = crate::vm::Vm::new(lang::compile(&h.state().s.code).unwrap());
            let mut w = World::new(16, 20);
            while let crate::vm::Tick::Moved(..) = vm.tick(&mut w, 1000) {}
            assert_eq!((w.pos, w.dir, w.segments.len()), (pos, dir, segs));
        }

        #[test]
        fn manual_out_of_field_shows_error_not_panic() {
            let mut h = harness();
            h.run_steps(2);
            h.state_mut().toggle_manual();
            h.state_mut().s.record = true;
            h.run_steps(2);
            for b in ["↻ ROTIRE 90", "↻ ROTIRE 90", "↻ ROTIRE 90", "↗ SALT"] {
                h.get_by_label(b).click();
                h.run_steps(30);
            }
            assert_eq!(h.state().world.pos, (0, 0));
            assert!(matches!(h.state().status, Status::Manual(RuntimeError::OutOfField)));
            // Pasul greșit nu se înregistrează.
            assert!(!h.state().s.code.contains("SALT"));
        }

        #[test]
        fn manual_arrow_keys() {
            let mut h = harness();
            h.run_steps(2);
            h.state_mut().toggle_manual();
            h.run_steps(2);
            h.key_press(Key::ArrowUp);
            h.run_steps(30);
            h.key_press(Key::ArrowRight);
            h.run_steps(30);
            h.key_press_modifiers(Modifiers::SHIFT, Key::ArrowUp);
            h.run_steps(30);
            assert_eq!(h.state().world.pos, (2, 1));
            assert_eq!(h.state().world.segments.len(), 1);
        }

        #[test]
        fn command_buttons_insert_keywords_in_ui_language() {
            for (lang, step, menu) in [(Lang::Ro, "PAS", "⚙  Setări"), (Lang::Ru, "ШАГ", "⚙  Настройки")] {
                let mut h = harness();
                h.state_mut().s.lang = lang;
                h.state_mut().s.code = String::new();
                h.run_steps(2);
                let _ = menu;
                h.get_by_label(step).click();
                h.run_steps(2);
                assert!(h.state().s.code.starts_with(step), "{:?}", h.state().s.code);
            }
        }

        #[test]
        fn snippet_buttons_insert_before_algorithm_end() {
            let mut h = harness();
            h.state_mut().s.code = "INCEPUT DE ALGORITM\nPAS\nSFIRSIT DE ALGORITM\n".into();
            h.run_steps(2);
            h.get_by_label("ROTIRE 90").click();
            h.run_steps(2);
            h.get_by_label("CICLU. EXECUTA N").click();
            h.run_steps(2);
            // Cursorul rămâne în editor după click pe buton.
            let editor = egui::Id::unique(EDITOR_ID);
            assert!(h.ctx.memory(|m| m.has_focus(editor)));
            assert_eq!(
                h.state().s.code,
                "INCEPUT DE ALGORITM\nPAS\nROTIRE 90\nCICLU. EXECUTA 4 ORI\n    PAS\nSFIRSIT CICLU\nSFIRSIT DE ALGORITM\n"
            );
            assert!(h.state().s.dirty);
            assert!(lang::compile(&h.state().s.code).is_ok());
            // Exemplul din interior e selectat și e înlocuit de următoarea comandă.
            h.get_by_label("SALT").click();
            h.run_steps(2);
            assert!(h.state().s.code.contains("    SALT\n    \nSFIRSIT CICLU"), "{}", h.state().s.code);
            h.get_by_label("CONDITIA. DACA").click();
            h.run_steps(2);
            assert_eq!(
                h.state().s.code,
                "INCEPUT DE ALGORITM\nPAS\nROTIRE 90\nCICLU. EXECUTA 4 ORI\n    SALT\n    CONDITIA. DACA MARGINE\n    ATUNCI\n        ROTIRE 90\n    ALTFEL\n        PAS\n    SFIRSIT DACA\nSFIRSIT CICLU\nSFIRSIT DE ALGORITM\n"
            );
            assert!(lang::compile(&h.state().s.code).is_ok());
        }

        #[test]
        fn color_menu_inserts_original_name() {
            let mut h = harness();
            h.state_mut().s.code = "INCEPUT DE ALGORITM\nSFIRSIT DE ALGORITM\n".into();
            h.run_steps(2);
            h.get_by_label("CULOARE ▾").click();
            h.run_steps(2);
            h.get_by_label("TUROCOAZ  (turcoaz)").click();
            h.run_steps(2);
            assert!(h.state().s.code.contains("CULOARE=TUROCOAZ"), "{}", h.state().s.code);
            assert!(lang::compile(&h.state().s.code).is_ok());
        }

        #[test]
        fn enter_keeps_block_indentation() {
            let mut h = harness();
            let src = "INCEPUT DE ALGORITM\nCICLU. EXECUTA 2 ORI\nSFIRSIT DE ALGORITM\n";
            h.state_mut().s.code = src.into();
            let at = "INCEPUT DE ALGORITM\nCICLU. EXECUTA 2 ORI".chars().count();
            h.state_mut().cursor = Some(at..at);
            h.state_mut().focus_editor = true;
            h.run_steps(2);
            let typed = |h: &mut Harness<'_, RobocertApp>, text: &str| {
                h.event(egui::Event::Text(text.into()));
                h.run_steps(1);
                h.key_press(Key::Enter);
                h.run_steps(1);
            };
            typed(&mut h, "");
            typed(&mut h, "PAS");
            assert_eq!(
                h.state().s.code,
                "INCEPUT DE ALGORITM\nCICLU. EXECUTA 2 ORI\n    PAS\n    \nSFIRSIT DE ALGORITM\n"
            );
            // SFIRSIT CICLU se aliniază cu CICLU după Enter.
            typed(&mut h, "SFIRSIT CICLU");
            assert_eq!(
                h.state().s.code,
                "INCEPUT DE ALGORITM\nCICLU. EXECUTA 2 ORI\n    PAS\nSFIRSIT CICLU\n\nSFIRSIT DE ALGORITM\n"
            );
        }

        #[test]
        fn completion_while_typing() {
            let mut h = harness();
            h.ctx.set_theme(ThemePreference::Light);
            h.state_mut().s.code = "INCEPUT DE ALGORITM\n\nSFIRSIT DE ALGORITM\n".into();
            let at = "INCEPUT DE ALGORITM\n".chars().count();
            h.state_mut().cursor = Some(at..at);
            h.state_mut().focus_editor = true;
            h.run_steps(2);
            let labels = |h: &Harness<'_, RobocertApp>| -> Vec<String> {
                h.state()
                    .completion
                    .as_ref()
                    .map(|c| c.items.iter().map(Snippet::label).collect())
                    .unwrap_or_default()
            };

            h.event(egui::Event::Text("ciclu. executa p".into()));
            h.run_steps(2);
            assert_eq!(
                labels(&h),
                [
                    "CICLU. EXECUTA PINA CIND NU E MARGINE …",
                    "CICLU. EXECUTA PINA CIND MARGINE …",
                    "CICLU. EXECUTA PINA CIND NU E LINIE …",
                    "CICLU. EXECUTA PINA CIND LINIE …"
                ]
            );
            shot(&mut h, "10-completion");
            h.key_press(Key::ArrowDown);
            h.run_steps(1);
            h.key_press(Key::Enter);
            h.run_steps(2);
            assert_eq!(
                h.state().s.code,
                "INCEPUT DE ALGORITM\nCICLU. EXECUTA PINA CIND MARGINE\n    PAS\nSFIRSIT CICLU\nSFIRSIT DE ALGORITM\n"
            );
            assert!(h.state().completion.is_none());

            // În interiorul ciclului: „s” înlocuiește PAS selectat; sfârșitul
            // ciclului e propus înaintea celorlalte.
            h.event(egui::Event::Text("s".into()));
            h.run_steps(2);
            assert_eq!(
                labels(&h),
                [
                    "SALT",
                    "SFIRSIT CICLU",
                    "SFIRSIT DACA",
                    "SFIRSIT PROCEDURA",
                    "SFIRSIT DE ALGORITM"
                ]
            );
            h.key_press(Key::Escape);
            h.run_steps(1);
            assert!(h.state().completion.is_none());
        }

        #[test]
        fn completion_click() {
            let mut h = harness();
            h.state_mut().s.code =
                "PROCEDURA Patrat\nPAS\nSFIRSIT PROCEDURA\nINCEPUT DE ALGORITM\n\nSFIRSIT DE ALGORITM\n".into();
            let at = h.state().s.code.chars().count() - "\nSFIRSIT DE ALGORITM\n".chars().count();
            h.state_mut().cursor = Some(at..at);
            h.state_mut().focus_editor = true;
            h.run_steps(2);
            h.event(egui::Event::Text("exe".into()));
            h.run_steps(2);
            h.get_by_label("EXECUTA Patrat").click();
            h.step();
            h.run_steps(3);
            assert!(
                h.state().s.code.ends_with("INCEPUT DE ALGORITM\nEXECUTA Patrat\n\nSFIRSIT DE ALGORITM\n"),
                "{}",
                h.state().s.code
            );
            let editor = egui::Id::unique(EDITOR_ID);
            assert!(h.ctx.memory(|m| m.has_focus(editor)));
        }

        #[test]
        fn format_button_and_undo() {
            let mut h = harness();
            h.ctx.set_theme(ThemePreference::Light);
            let src = "INCEPUT DE ALGORITM\nCICLU. EXECUTA 4 ORI\nPAS\nCONDITIA. DACA MARGINE\nATUNCI\nROTIRE 90\nSFIRSIT DACA\nSFIRSIT CICLU\nSFIRSIT DE ALGORITM\n";
            let formatted = "INCEPUT DE ALGORITM\nCICLU. EXECUTA 4 ORI\n    PAS\n    CONDITIA. DACA MARGINE\n    ATUNCI\n        ROTIRE 90\n    SFIRSIT DACA\nSFIRSIT CICLU\nSFIRSIT DE ALGORITM\n";
            h.state_mut().s.code = src.into();
            h.run_steps(2);
            h.get_by_label("⇥  Formatează").click();
            h.run_steps(2);
            assert_eq!(h.state().s.code, formatted);
            let editor = egui::Id::unique(EDITOR_ID);
            assert!(h.ctx.memory(|m| m.has_focus(editor)));
            shot(&mut h, "9-formatted");

            // Formatarea se anulează cu un singur Ctrl+Z.
            h.key_press_modifiers(Modifiers::COMMAND, Key::Z);
            h.run_steps(2);
            assert_eq!(h.state().s.code, src);

            h.key_press_modifiers(Modifiers::COMMAND | Modifiers::SHIFT, Key::F);
            h.run_steps(2);
            assert_eq!(h.state().s.code, formatted);
        }

        /// Un program cu trei greșeli și două avertismente, în fiecare limbă.
        const BAD: [(Lang, &str); 3] = [
            (
                Lang::Ro,
                "PROCEDURA Patrat\nCICLU. EXECUTA 4 ORI\n    PAS\n    ROTRE 90\nSFIRSIT CICLU\nSFIRSIT PROCEDURA\nINCEPUT DE ALGORITM\nSARI\nEXECUTA Patat\nCICLU. EXECUTA PINA CIND NU E MARGINE\n    ROTIRE 90\nSFIRSIT CICLU\nSFIRSIT DE ALGORITM\n",
            ),
            (
                Lang::En,
                "PROCEDURE Square\nCYCLE. EXECUTE 4 TIMES\n    STEP\n    ROTAE 90\nEND OF CYCLE\nEND OF PROCEDURE\nALGORITHM BEGIN\nJUMPP\nEXECUTE Sqare\nCYCLE. EXECUTE WHILE NOT BORDER\n    ROTATE 90\nEND OF CYCLE\nALGORITHM END\n",
            ),
            (
                Lang::Ru,
                "ПРОЦЕДУРА Квадрат\nЦИКЛ. ВЫПОЛНИТЬ 4 РАЗ\n    ШАГ\n    ПОВРОТ 90\nКОНЕЦ ЦИКЛА\nКОНЕЦ ПРОЦЕДУРЫ\nНАЧАЛО АЛГОРИТМА\nПРЫЖК\nВЫПОЛНИТЬ Квдрат\nЦИКЛ. ВЫПОЛНЯТЬ ПОКА НЕ КРАЙ\n    ПОВОРОТ 90\nКОНЕЦ ЦИКЛА\nКОНЕЦ АЛГОРИТМА\n",
            ),
        ];

        /// „Floare” (scris în rusă în original) cu cuvintele-cheie ale limbii date,
        /// ca fiecare limbă a paginii web să arate cod în limba ei.
        fn flower_in(lang: Lang) -> String {
            let ru = &lang::RU;
            let (kw, title, name) = match lang {
                Lang::Ru => return example("Floare"),
                Lang::Ro => (&lang::RO, "Programul „FLOARE”", "p9994"),
                Lang::En => (&lang::EN, "The \"FLOWER\" program", "p9994"),
            };
            let mut words = vec![
                ("Программа \"ЦВЕТОК\"", title),
                ("п9994", name),
                ("П9994", name),
                (ru.begin, kw.begin),
                (ru.end, kw.end),
                (ru.step, kw.step),
                (ru.jump, kw.jump),
                (ru.rotate45, kw.rotate45),
                (ru.rotate90, kw.rotate90),
                (ru.color, kw.color),
                (ru.destroy, kw.destroy),
                (ru.procedure, kw.procedure),
                (ru.end_procedure, kw.end_procedure),
                (ru.execute, kw.execute),
                (ru.repeat, kw.repeat),
                (ru.times, kw.times),
                (ru.end_cycle, kw.end_cycle),
            ];
            words.extend(ru.colors.into_iter().zip(kw.colors));
            // Întâi expresiile lungi: „ЦИКЛ. ВЫПОЛНИТЬ” înaintea lui „ВЫПОЛНИТЬ”.
            words.sort_by_key(|(from, _)| std::cmp::Reverse(from.len()));
            let code = words
                .iter()
                .fold(example("Floare"), |code, (from, to)| code.replace(from, to));
            assert!(
                !code.chars().any(|c| ('А'..='я').contains(&c)),
                "au rămas cuvinte netraduse:\n{code}"
            );
            code
        }

        /// Capturile pentru pagina web, în fiecare limbă:
        /// `ROBOCERT_SHOTS=docs/assets cargo test --release site_screenshots`.
        #[test]
        fn site_screenshots() {
            let mut drawings = Vec::new();
            for (lang, bad) in BAD {
                let suffix = match lang {
                    Lang::Ro => "",
                    Lang::En => "-en",
                    Lang::Ru => "-ru",
                };
                let mut h = harness();
                h.ctx.set_theme(ThemePreference::Light);
                h.state_mut().s.lang = lang;
                h.state_mut().s.code = flower_in(lang);
                h.state_mut().s.instant = true;
                h.run_steps(3);
                h.state_mut().start(Mode::Running);
                run_until_idle(&mut h);
                assert!(matches!(h.state().status, Status::Finished), "{lang:?}");
                drawings.push(format!("{:?}", h.state().world.segments));
                shot(&mut h, &format!("screenshot{suffix}"));

                let mut h = harness();
                h.ctx.set_theme(ThemePreference::Light);
                h.state_mut().s.lang = lang;
                h.state_mut().s.code = bad.into();
                h.run_steps(3);
                let errs: Vec<usize> = h.state().analysis.errors.iter().map(|e| e.line).collect();
                assert_eq!(errs, vec![4, 8, 9], "{lang:?}");
                assert_eq!(h.state().analysis.warnings.len(), 2, "{lang:?}");
                shot(&mut h, &format!("analizor{suffix}"));
            }
            assert!(drawings.windows(2).all(|d| d[0] == d[1]), "traducerea a schimbat desenul");
        }

        #[test]
        fn live_analysis_and_quick_fix() {
            let mut h = harness();
            h.ctx.set_theme(ThemePreference::Light);
            h.state_mut().s.code = BAD[0].1.into();
            h.run_steps(3);
            // Analiza rulează singură, fără „Verifică”.
            let errs: Vec<usize> = h.state().analysis.errors.iter().map(|e| e.line).collect();
            assert_eq!(errs, vec![4, 8, 9]);
            shot(&mut h, "7-problems");

            // Rularea e blocată și arată prima eroare.
            h.get_by_label("▶  Execută").click();
            h.run_steps(2);
            assert!(matches!(h.state().status, Status::Compile(_, 3)));
            assert_eq!(h.state().mode, Mode::Idle);

            for fix in [
                "Corectează → ROTIRE",
                "Corectează → SALT",
                "Corectează → Patrat",
            ] {
                h.get_by_label(fix).click();
                h.run_steps(3);
            }
            assert!(
                h.state().analysis.errors.is_empty(),
                "{:?}",
                h.state().analysis.errors
            );
            assert!(
                h.state().s.code.contains("    ROTIRE 90\n")
                    && h.state().s.code.contains("EXECUTA Patrat")
            );
            shot(&mut h, "8-fixed");
        }

        #[test]
        fn errors_and_dark_theme() {
            let mut h = harness();
            h.ctx.set_theme(ThemePreference::Dark);
            h.state_mut().s.code =
                "INCEPUT DE ALGORITM\nPAS\nCICLU. EXECUTA 3 ORI\n    PAS\n    SARI\nSFIRSIT CICLU\nSFIRSIT DE ALGORITM\n".into();
            h.run_steps(2);
            h.get_by_label("✔  Verifică").click();
            h.run_steps(3);
            assert!(matches!(h.state().status, Status::Checked(1, 0)));
            assert_eq!(h.state().analysis.errors[0].line, 5);
            shot(&mut h, "4-compile-error");

            h.state_mut().s.code =
                "INCEPUT DE ALGORITM\nCICLU. EXECUTA 30 ORI\n    PAS\nSFIRSIT CICLU\nSFIRSIT DE ALGORITM\n".into();
            h.state_mut().s.instant = true;
            h.get_by_label("▶  Execută").click();
            run_until_idle(&mut h);
            assert!(matches!(
                h.state().status,
                Status::Runtime(RuntimeError::OutOfField, 3)
            ));
            assert!(h.state().crashed);
            shot(&mut h, "5-runtime-error");
        }

        #[test]
        fn russian_flower_step_by_step() {
            let mut h = harness();
            h.ctx.set_theme(ThemePreference::Dark);
            h.state_mut().s.lang = Lang::Ru;
            h.state_mut().s.code = example("Floare");
            h.state_mut().s.show_jumps = true;
            h.run_steps(2);
            for _ in 0..60 {
                h.get_by_label("⏭  По шагам").click();
                h.run_steps(2);
            }
            assert_eq!(h.state().mode, Mode::Paused);
            assert_eq!(h.state().world.step_count, 60);
            h.get_by_label("❓  Помощь").click();
            h.run_steps(3);
            shot(&mut h, "6-russian-help");
        }
    }
}
