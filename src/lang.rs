//! Limbajul Robocertului: o comandă pe rând, cuvinte-cheie în română, rusă și
//! engleză (cu sau fără diacritice), compilat în instrucțiuni pentru `vm.rs`.
//!
//! La execuție, SFÎRȘIT CICLU închide ciclul deschis cel mai recent (stiva din `vm.rs`).
//! Ciclurile și condițiile se potrivesc **prin text**, ca în Robocert 1.10:
//! `SFIRSIT CICLU` închide ultimul ciclu deschis chiar dacă între ei a rămas
//! o condiție deschisă (vezi `examples/zigzag2.rbc`).


use std::collections::HashMap;
use std::ops::Range;

use crate::check::{Warning, WarningKind, suggest};
pub use crate::world::{Action, Color, Cond, CondKind};

// ------------------------------------------------------- Cuvintele-cheie ----

/// Formele canonice ale comenzilor într-o limbă: cele pe care le scriu
/// butoanele și sugestiile. Cele românești sunt exact ca în Robocert 1.10
/// (fără diacritice), ca fișierele salvate să ruleze și în programul vechi.
pub struct Keywords {
    pub begin: &'static str,
    pub end: &'static str,
    pub step: &'static str,
    pub jump: &'static str,
    pub rotate45: &'static str,
    pub rotate90: &'static str,
    pub color: &'static str,
    pub destroy: &'static str,
    pub rebuild: &'static str,
    pub procedure: &'static str,
    pub end_procedure: &'static str,
    pub execute: &'static str,
    pub repeat: &'static str,
    pub times: &'static str,
    pub while_: &'static str,
    pub end_cycle: &'static str,
    pub if_: &'static str,
    pub then: &'static str,
    pub else_: &'static str,
    pub end_if: &'static str,
    pub border: &'static str,
    pub not_border: &'static str,
    pub line: &'static str,
    pub not_line: &'static str,
    /// Cele 16 culori, în ordinea din `Color::ALL`.
    pub colors: [&'static str; 16],
    /// Numele propus pentru o procedură nouă.
    pub name: &'static str,
}

pub const RO: Keywords = Keywords {
    begin: "INCEPUT DE ALGORITM",
    end: "SFIRSIT DE ALGORITM",
    step: "PAS",
    jump: "SALT",
    rotate45: "ROTIRE 45",
    rotate90: "ROTIRE 90",
    color: "CULOARE",
    destroy: "ANULEAZA",
    rebuild: "RESTITUIE",
    procedure: "PROCEDURA",
    end_procedure: "SFIRSIT PROCEDURA",
    execute: "EXECUTA",
    repeat: "CICLU. EXECUTA",
    times: "ORI",
    while_: "CICLU. EXECUTA PINA CIND",
    end_cycle: "SFIRSIT CICLU",
    if_: "CONDITIA. DACA",
    then: "ATUNCI",
    else_: "ALTFEL",
    end_if: "SFIRSIT DACA",
    border: "MARGINE",
    not_border: "NU E MARGINE",
    line: "LINIE",
    not_line: "NU E LINIE",
    // Ca în Robocert 1.10, cu tot cu „TUROCOAZ” și „LBASTRU-DESCHIS”:
    // altfel programul vechi n-ar recunoaște culorile.
    colors: [
        "NEGRU",
        "BRUN",
        "VERDE INTUNECAT",
        "BEJ",
        "ALBASTRU INTUNECAT",
        "VIOLET",
        "TUROCOAZ",
        "GRI",
        "ARGINTIU",
        "ROSU",
        "VERDE",
        "GALBEN",
        "ALBASTRU",
        "LILIACHIU",
        "LBASTRU-DESCHIS",
        "STRAVEZIU",
    ],
    name: "Figura",
};

pub const RU: Keywords = Keywords {
    begin: "НАЧАЛО АЛГОРИТМА",
    end: "КОНЕЦ АЛГОРИТМА",
    step: "ШАГ",
    jump: "ПРЫЖОК",
    rotate45: "ПОВОРОТ 45",
    rotate90: "ПОВОРОТ 90",
    color: "ЦВЕТ",
    destroy: "УНИЧТОЖИТЬ",
    rebuild: "ВОССТАНОВИТЬ",
    procedure: "ПРОЦЕДУРА",
    end_procedure: "КОНЕЦ ПРОЦЕДУРЫ",
    execute: "ВЫПОЛНИТЬ",
    repeat: "ЦИКЛ. ВЫПОЛНИТЬ",
    times: "РАЗ",
    while_: "ЦИКЛ. ВЫПОЛНЯТЬ ПОКА",
    end_cycle: "КОНЕЦ ЦИКЛА",
    if_: "УСЛОВИЕ. ЕСЛИ",
    then: "ТОГДА",
    else_: "ИНАЧЕ",
    end_if: "КОНЕЦ УСЛОВИЯ",
    border: "КРАЙ",
    not_border: "НЕ КРАЙ",
    line: "ЛИНИЯ",
    not_line: "НЕ ЛИНИЯ",
    colors: [
        "ЧЕРНЫЙ",
        "КОРИЧНЕВЫЙ",
        "ТЕМНО-ЗЕЛЕНЫЙ",
        "БЕЖЕВЫЙ",
        "ТЕМНО-СИНИЙ",
        "ФИОЛЕТОВЫЙ",
        "БИРЮЗОВЫЙ",
        "СЕРЫЙ",
        "СЕРЕБРЯНЫЙ",
        "КРАСНЫЙ",
        "ЗЕЛЕНЫЙ",
        "ЖЕЛТЫЙ",
        "СИНИЙ",
        "СИРЕНЕВЫЙ",
        "ГОЛУБОЙ",
        "ПРОЗРАЧНЫЙ",
    ],
    name: "Фигура",
};

pub const EN: Keywords = Keywords {
    begin: "ALGORITHM BEGIN",
    end: "ALGORITHM END",
    step: "STEP",
    jump: "JUMP",
    rotate45: "ROTATE 45",
    rotate90: "ROTATE 90",
    color: "COLOR",
    destroy: "DESTROY",
    rebuild: "REBUILD",
    procedure: "PROCEDURE",
    end_procedure: "END OF PROCEDURE",
    execute: "EXECUTE",
    repeat: "CYCLE. EXECUTE",
    times: "TIMES",
    while_: "CYCLE. EXECUTE WHILE",
    end_cycle: "END OF CYCLE",
    if_: "CONDITION. IF",
    then: "THEN",
    else_: "ELSE",
    end_if: "END OF CONDITION",
    border: "BORDER",
    not_border: "NOT BORDER",
    line: "LINE",
    not_line: "NOT LINE",
    colors: [
        "BLACK",
        "MAROON",
        "GREEN",
        "OLIVE",
        "NAVY",
        "PURPLE",
        "TEAL",
        "GRAY",
        "SILVER",
        "RED",
        "LIME",
        "YELLOW",
        "BLUE",
        "FUCHSIA",
        "AQUA",
        "TRANSPARENT",
    ],
    name: "Figure",
};

/// Denumiri în plus pentru culori (forme corecte ale greșelilor din original, sinonime).
const COLOR_ALIASES: &[(&str, Color)] = &[
    ("TURCOAZ", Color::Teal),
    ("ALBASTRU-DESCHIS", Color::Aqua),
    ("TRANSPARENT", Color::Transparent),
    ("LILIAC", Color::Fuchsia),
    ("MARO", Color::Maroon),
    ("GREY", Color::Gray),
    ("ТЁМНО-ЗЕЛЕНЫЙ", Color::Green),
    ("ТЁМНО-СИНИЙ", Color::Navy),
];

/// Aduce un cuvânt la forma canonică: majuscule, fără diacritice.
pub fn normalize(word: &str) -> String {
    word.chars()
        .flat_map(char::to_uppercase)
        .map(|c| match c {
            'Ă' | 'Â' => 'A',
            'Î' => 'I',
            'Ș' | 'Ş' => 'S',
            'Ț' | 'Ţ' => 'T',
            'Ё' => 'Е',
            c => c,
        })
        .collect()
}

/// Cheia unei culori: normalizată, fără spații și cratime.
fn color_key(s: &str) -> String {
    normalize(s).chars().filter(|c| !c.is_whitespace() && *c != '-').collect()
}

fn color_by_name(name: &str) -> Option<Color> {
    let k = color_key(name);
    for kw in [&RO, &RU, &EN] {
        if let Some(i) = kw.colors.iter().position(|c| color_key(c) == k) {
            return Some(Color::ALL[i]);
        }
    }
    COLOR_ALIASES
        .iter()
        .find(|(n, _)| color_key(n) == k)
        .map(|&(_, c)| c)
}

fn color_names() -> Vec<String> {
    [&RO, &RU, &EN]
        .iter()
        .flat_map(|kw| kw.colors.iter().map(|c| color_key(c)))
        .collect()
}

/// Cuvintele cu care poate începe o comandă (pentru sugestii).
pub const COMMAND_WORDS: &[&str] = &[
    "INCEPUT", "SFIRSIT", "PAS", "SALT", "ROTIRE", "CULOARE", "ANULEAZA", "RESTITUIE",
    "PROCEDURA", "EXECUTA", "CICLU", "CONDITIA", "ATUNCI", "ALTFEL", "НАЧАЛО", "КОНЕЦ",
    "ШАГ", "ПРЫЖОК", "ПОВОРОТ", "ЦВЕТ", "УНИЧТОЖИТЬ", "ВОССТАНОВИТЬ", "ПРОЦЕДУРА",
    "ВЫПОЛНИТЬ", "ЦИКЛ", "УСЛОВИЕ", "ТОГДА", "ИНАЧЕ", "ALGORITHM", "STEP", "JUMP", "ROTATE",
    "COLOR", "DESTROY", "REBUILD", "PROCEDURE", "EXECUTE", "CYCLE", "CONDITION", "THEN",
    "ELSE", "END",
];

pub const CONDITION_WORDS: &[&str] = &["MARGINE", "LINIE", "КРАЙ", "ЛИНИЯ", "BORDER", "LINE"];

// ------------------------------------------------------------ Rândurile ----

/// Ce conține un rând, după recunoaștere.
#[derive(Clone, Debug, PartialEq)]
enum Kind {
    Blank,
    Comment,
    Begin,
    End,
    Act(Action),
    /// Numele așa cum e scris și cheia lui (normalizată).
    Proc(String, String),
    EndProc,
    Call(String, String),
    Repeat(u32),
    While(Cond),
    EndCycle,
    If(Cond),
    Then,
    Else,
    EndIf,
    /// Eroare pe rând: tipul, porțiunea (relativă la începutul rândului) și sugestia.
    Bad(ErrorKind, Range<usize>, Option<String>),
}

/// Rândul gata de analiză: textul normalizat, cu spații simple și puncte lipite.
fn canonical(text: &str) -> String {
    let spaced = normalize(text).replace('.', " . ");
    let mut words: Vec<&str> = Vec::new();
    for w in spaced.split_whitespace() {
        let w = match w {
            "SFARSIT" | "SFIRSITUL" | "SFARSITUL" => "SFIRSIT",
            "PANA" => "PINA",
            "CAND" => "CIND",
            "ВЫПОЛНИ" => "ВЫПОЛНИТЬ",
            "РАЗА" => "РАЗ",
            "CONDITIE" => "CONDITIA",
            w => w,
        };
        words.push(w);
    }
    words.join(" ").replace(" .", ".")
}

/// Textul de după `phrase` (dacă rândul începe cu ea, ca întreg de cuvinte).
fn after<'a>(c: &'a str, phrase: &str) -> Option<&'a str> {
    let rest = c.strip_prefix(phrase)?;
    if rest.is_empty() {
        Some("")
    } else {
        rest.strip_prefix(' ')
    }
}

fn after_any<'a>(c: &'a str, phrases: &[&str]) -> Option<&'a str> {
    phrases.iter().find_map(|p| after(c, p))
}

const BEGIN: &[&str] = &["INCEPUT DE ALGORITM", "INCEPUTUL ALGORITMULUI", "НАЧАЛО АЛГОРИТМА", "ALGORITHM BEGIN", "BEGIN OF ALGORITHM"];
const END: &[&str] = &["SFIRSIT DE ALGORITM", "SFIRSIT ALGORITM", "SFIRSIT ALGORITMULUI", "КОНЕЦ АЛГОРИТМА", "ALGORITHM END", "END OF ALGORITHM"];
const END_PROC: &[&str] = &["SFIRSIT PROCEDURA", "SFIRSIT DE PROCEDURA", "SFIRSIT PROCEDURII", "КОНЕЦ ПРОЦЕДУРЫ", "END OF PROCEDURE", "END PROCEDURE"];
const END_CYCLE: &[&str] = &["SFIRSIT CICLU", "SFIRSIT DE CICLU", "SFIRSIT CICLULUI", "КОНЕЦ ЦИКЛА", "END OF CYCLE", "END CYCLE"];
const END_IF: &[&str] = &["SFIRSIT DACA", "SFIRSIT CONDITIA", "SFIRSIT DE CONDITIA", "КОНЕЦ УСЛОВИЯ", "END OF CONDITION", "END IF"];
const THEN: &[&str] = &["ATUNCI", "ТОГДА", "THEN"];
const ELSE: &[&str] = &["ALTFEL", "ИНАЧЕ", "ELSE"];
const WHILE: &[&str] = &[
    "CICLU. EXECUTA PINA CIND", "CICLU. EXECUTA CIT", "CICLU. CIT", "ЦИКЛ. ВЫПОЛНЯТЬ ПОКА",
    "ЦИКЛ. ВЫПОЛНИТЬ ПОКА", "ЦИКЛ. ПОКА", "CYCLE. EXECUTE WHILE", "CYCLE. EXECUTE UNTIL", "CYCLE. WHILE",
];
const REPEAT: &[&str] = &["CICLU. EXECUTA", "ЦИКЛ. ВЫПОЛНИТЬ", "CYCLE. EXECUTE"];
const TIMES: &[&str] = &["ORI", "РАЗ", "TIMES"];
const IF: &[&str] = &["CONDITIA. DACA", "УСЛОВИЕ. ЕСЛИ", "CONDITION. IF", "DACA", "ЕСЛИ", "IF"];
const PROC: &[&str] = &["PROCEDURA", "ПРОЦЕДУРА", "PROCEDURE"];
const CALL: &[&str] = &["EXECUTA", "ВЫПОЛНИТЬ", "EXECUTE"];
const STEP: &[&str] = &["PAS", "ШАГ", "STEP"];
const JUMP: &[&str] = &["SALT", "ПРЫЖОК", "JUMP"];
const ROTATE: &[&str] = &["ROTIRE", "ПОВОРОТ", "ROTATE"];
const COLOR: &[&str] = &["CULOARE", "ЦВЕТ", "COLOR", "COLOUR"];
const DESTROY: &[&str] = &["ANULEAZA", "DISTRUGE", "УНИЧТОЖИТЬ", "DESTROY"];
const REBUILD: &[&str] = &["RESTITUIE", "RESTABILESTE", "ВОССТАНОВИТЬ", "REBUILD", "RESTORE"];

/// Porțiunea primului cuvânt din rând (relativă).
fn first_word(text: &str) -> Range<usize> {
    let end = text
        .char_indices()
        .find(|&(_, c)| c.is_whitespace() || c == '.' || c == '=')
        .map_or(text.len(), |(i, _)| i);
    0..end
}

/// Porțiunea ultimului cuvânt din rând (relativă).
fn last_word(text: &str) -> Range<usize> {
    let t = text.trim_end();
    let start = t
        .char_indices()
        .rev()
        .find(|&(_, c)| c.is_whitespace() || c == '.')
        .map_or(0, |(i, c)| i + c.len_utf8());
    start..t.len()
}

/// O condiție: `[NU [E]] MARGINE`, `НЕ КРАЙ`, `NOT LINE`…; restul poate fi ATUNCI.
fn parse_cond(rest: &str) -> Result<(Cond, &str), Option<String>> {
    let (negated, rest) = match after_any(rest, &["NU E", "NU", "НЕ", "NOT"]) {
        Some(r) => (true, r),
        None => (false, after(rest, "E").unwrap_or(rest)),
    };
    let mut words = rest.splitn(2, ' ');
    let word = words.next().unwrap_or("");
    let tail = words.next().unwrap_or("");
    let kind = match word {
        "MARGINE" | "MARGINEA" | "КРАЙ" | "BORDER" | "EDGE" => CondKind::Border,
        "LINIE" | "LINIA" | "ЛИНИЯ" | "LINE" => CondKind::Line,
        "" => return Err(None),
        w => return Err(Some(w.to_string())),
    };
    Ok((Cond { negated, kind }, tail))
}

fn parse_line(text: &str) -> Kind {
    let t = text.trim();
    if t.is_empty() {
        return Kind::Blank;
    }
    if t.starts_with('*') || t.starts_with("//") {
        return Kind::Comment;
    }
    let c = canonical(t);
    let whole = 0..t.len();
    let bad = |k: ErrorKind, r: Range<usize>| Kind::Bad(k, r, None);

    // Culoarea, înainte de împărțirea pe cuvinte („CULOARE-”, „ТЕМНО-ЗЕЛЕНЫЙ”).
    let flat = normalize(t);
    for w in COLOR {
        if let Some(rest) = flat.strip_prefix(w) {
            let rest = rest.trim();
            if rest == "+" {
                return Kind::Act(Action::ColorUp);
            }
            if rest == "-" {
                return Kind::Act(Action::ColorDown);
            }
            if let Some(name) = rest.strip_prefix('=') {
                let name = name.trim();
                return match color_by_name(name) {
                    Some(col) => Kind::Act(Action::SetColor(col)),
                    None => {
                        let shown = t[t.find('=').map_or(0, |i| i + 1)..].trim();
                        let start = t.rfind(shown).unwrap_or(0);
                        let keys = color_names();
                        let keys: Vec<&str> = keys.iter().map(String::as_str).collect();
                        let hint = suggest(&color_key(name), shown, &keys);
                        Kind::Bad(
                            ErrorKind::UnknownColor(shown.to_string()),
                            start..start + shown.len(),
                            hint,
                        )
                    }
                };
            }
            if rest.is_empty() || !rest.starts_with(|ch: char| ch.is_alphanumeric()) {
                return bad(ErrorKind::UnknownColor(String::new()), whole);
            }
        }
    }

    if BEGIN.contains(&c.as_str()) {
        return Kind::Begin;
    }
    if END.contains(&c.as_str()) {
        return Kind::End;
    }
    if END_PROC.contains(&c.as_str()) {
        return Kind::EndProc;
    }
    if END_CYCLE.contains(&c.as_str()) {
        return Kind::EndCycle;
    }
    if END_IF.contains(&c.as_str()) {
        return Kind::EndIf;
    }
    if THEN.contains(&c.as_str()) {
        return Kind::Then;
    }
    if ELSE.contains(&c.as_str()) {
        return Kind::Else;
    }
    if let Some(rest) = after_any(&c, WHILE) {
        return match parse_cond(rest) {
            Ok((cond, "")) => Kind::While(cond),
            Ok(_) => bad(ErrorKind::UnknownCommand(t.to_string()), whole),
            Err(None) => bad(ErrorKind::ExpectedCondition, whole),
            Err(Some(w)) => unknown_cond(t, &w),
        };
    }
    if let Some(rest) = after_any(&c, REPEAT) {
        let mut words = rest.split(' ').filter(|w| !w.is_empty());
        let n = words.next().and_then(|w| w.parse::<u32>().ok());
        let tail: Vec<&str> = words.collect();
        let tail_ok = tail.is_empty() || (tail.len() == 1 && TIMES.contains(&tail[0]));
        return match n {
            Some(n) if n > 0 && tail_ok => Kind::Repeat(n),
            _ => bad(ErrorKind::BadCount, whole),
        };
    }
    if let Some(rest) = after_any(&c, IF) {
        return match parse_cond(rest) {
            Ok((cond, tail)) if tail.is_empty() || THEN.contains(&tail) => Kind::If(cond),
            Ok(_) => bad(ErrorKind::UnknownCommand(t.to_string()), whole),
            Err(None) => bad(ErrorKind::ExpectedCondition, whole),
            Err(Some(w)) => unknown_cond(t, &w),
        };
    }
    if let Some(rest) = after_any(&c, PROC) {
        let name = t[first_word(t).end..].trim();
        if rest.is_empty() || name.is_empty() {
            return bad(ErrorKind::BadProcedureName, whole);
        }
        if name.starts_with(|ch: char| ch.is_ascii_digit()) {
            let start = t.len() - name.len();
            return bad(ErrorKind::BadProcedureName, start..t.len());
        }
        return Kind::Proc(name.to_string(), proc_key(name));
    }
    if let Some(rest) = after_any(&c, CALL) {
        let name = t[first_word(t).end..].trim();
        if rest.is_empty() || name.is_empty() {
            return bad(ErrorKind::BadProcedureName, whole);
        }
        return Kind::Call(name.to_string(), proc_key(name));
    }
    let simple = |list: &[&str]| list.contains(&c.as_str());
    if simple(STEP) {
        return Kind::Act(Action::Step);
    }
    if simple(JUMP) {
        return Kind::Act(Action::Jump);
    }
    if simple(DESTROY) {
        return Kind::Act(Action::Destroy);
    }
    if simple(REBUILD) {
        return Kind::Act(Action::Rebuild);
    }
    if let Some(rest) = after_any(&c, ROTATE) {
        return match rest {
            "45" => Kind::Act(Action::Rotate45),
            "90" => Kind::Act(Action::Rotate90),
            _ => bad(ErrorKind::BadAngle, whole),
        };
    }
    let fw = first_word(t);
    let word = &t[fw.clone()];
    let hint = suggest(&normalize(word), word, COMMAND_WORDS);
    Kind::Bad(ErrorKind::UnknownCommand(word.to_string()), fw, hint)
}

fn unknown_cond(t: &str, w: &str) -> Kind {
    let r = t
        .char_indices()
        .map(|(i, _)| i)
        .find(|&i| normalize(&t[i..]).starts_with(w))
        .map_or_else(|| last_word(t), |i| {
            let len = t[i..]
                .char_indices()
                .find(|&(_, ch)| ch.is_whitespace())
                .map_or(t.len() - i, |(j, _)| j);
            i..i + len
        });
    let shown = &t[r.clone()];
    let hint = suggest(w, shown, CONDITION_WORDS);
    Kind::Bad(ErrorKind::UnknownCondition(shown.to_string()), r, hint)
}

fn proc_key(name: &str) -> String {
    normalize(name).split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Programul cu aceleași comenzi, scrise cu cuvintele-cheie `kw`.
///
/// Se schimbă doar comenzile recunoscute; indentarea, comentariile, numele
/// procedurilor și rândurile greșite rămân cum sunt.
pub fn translate(src: &str, kw: &Keywords) -> String {
    let cond = |c: &Cond| match (c.kind, c.negated) {
        (CondKind::Border, false) => kw.border,
        (CondKind::Border, true) => kw.not_border,
        (CondKind::Line, false) => kw.line,
        (CondKind::Line, true) => kw.not_line,
    };
    let command = |line: &str| -> Option<String> {
        Some(match parse_line(line) {
            Kind::Blank | Kind::Comment | Kind::Bad(..) => return None,
            Kind::Begin => kw.begin.into(),
            Kind::End => kw.end.into(),
            Kind::Act(a) => match a {
                Action::Step => kw.step.into(),
                Action::Jump => kw.jump.into(),
                Action::Rotate45 => kw.rotate45.into(),
                Action::Rotate90 => kw.rotate90.into(),
                Action::Destroy => kw.destroy.into(),
                Action::Rebuild => kw.rebuild.into(),
                Action::ColorUp => format!("{}+", kw.color),
                Action::ColorDown => format!("{}-", kw.color),
                Action::SetColor(c) => {
                    let i = Color::ALL.iter().position(|x| *x == c)?;
                    format!("{}={}", kw.color, kw.colors[i])
                }
            },
            Kind::Proc(name, _) => format!("{} {name}", kw.procedure),
            Kind::EndProc => kw.end_procedure.into(),
            Kind::Call(name, _) => format!("{} {name}", kw.execute),
            Kind::Repeat(n) => format!("{} {n} {}", kw.repeat, kw.times),
            Kind::While(c) => format!("{} {}", kw.while_, cond(&c)),
            Kind::EndCycle => kw.end_cycle.into(),
            // ATUNCI de pe același rând rămâne pe același rând.
            Kind::If(c) => {
                let then = canonical(line)
                    .split(' ')
                    .next_back()
                    .is_some_and(|w| THEN.contains(&w));
                let tail = if then { format!(" {}", kw.then) } else { String::new() };
                format!("{} {}{tail}", kw.if_, cond(&c))
            }
            Kind::Then => kw.then.into(),
            Kind::Else => kw.else_.into(),
            Kind::EndIf => kw.end_if.into(),
        })
    };
    src.split('\n')
        .map(|line| match command(line) {
            Some(c) => {
                let indent = &line[..line.len() - line.trim_start().len()];
                format!("{indent}{c}")
            }
            None => line.to_string(),
        })
        .collect::<Vec<_>>()
        .join("\n")
}

/// Categoria unui rând (culoarea lui în editor și în fișierul `.rbc`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LineClass {
    Comment,
    Begin,
    Simple,
    Cycle,
    Condition,
    Procedure,
    Color,
    Special,
    Unknown,
}

impl LineClass {
    /// Indicele culorii în tabelul RTF scris de `rbc::write_with`.
    pub fn rtf_color(self) -> u8 {
        match self {
            LineClass::Comment => 1,
            LineClass::Begin => 2,
            LineClass::Simple => 3,
            LineClass::Cycle => 4,
            LineClass::Condition => 5,
            LineClass::Procedure => 6,
            LineClass::Color => 7,
            LineClass::Special => 8,
            LineClass::Unknown => 9,
        }
    }
}

fn class_of(k: &Kind) -> LineClass {
    match k {
        Kind::Comment => LineClass::Comment,
        Kind::Begin | Kind::End => LineClass::Begin,
        Kind::Act(Action::SetColor(_) | Action::ColorUp | Action::ColorDown) => LineClass::Color,
        Kind::Act(Action::Destroy | Action::Rebuild) => LineClass::Special,
        Kind::Act(_) => LineClass::Simple,
        Kind::Proc(..) | Kind::EndProc | Kind::Call(..) => LineClass::Procedure,
        Kind::Repeat(_) | Kind::While(_) | Kind::EndCycle => LineClass::Cycle,
        Kind::If(_) | Kind::Then | Kind::Else | Kind::EndIf => LineClass::Condition,
        Kind::Blank | Kind::Bad(..) => LineClass::Unknown,
    }
}

pub fn line_class(line: &str) -> LineClass {
    class_of(&parse_line(line))
}

/// Programul ca `.rbc`, cu rândurile colorate ca în Robocert 1.10.
pub fn to_rbc(src: &str) -> Vec<u8> {
    crate::rbc::write_with(src, |l| line_class(l).rtf_color())
}

// --------------------------------------------------------------- Erori ----

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ErrorKind {
    UnknownCommand(String),
    UnknownCondition(String),
    ExpectedCondition,
    UnknownColor(String),
    /// Numărul de repetări lipsește, e 0 sau nu e un număr întreg.
    BadCount,
    /// Rotirea e doar cu 45 sau 90 de grade.
    BadAngle,
    BadProcedureName,
    MissingBegin,
    MissingEnd,
    /// ÎNCEPUT (SFÎRȘIT) DE ALGORITM apare de mai multe ori.
    DuplicateBegin,
    TextAfterEnd,
    CommandBeforeBegin,
    ProcedureWithoutEnd,
    StrayEndProcedure,
    EndProcedureInMain,
    ProcedureInMain,
    DuplicateProcedure(String),
    UnknownProcedure(String),
    StrayEndCycle,
    StrayEndCondition,
    StrayElse,
    UnclosedCycle,
    UnclosedCondition,
}

/// O eroare găsită înainte de rulare.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CompileError {
    pub line: usize,
    /// Poziția în text (octeți); poate fi goală la sfârșitul textului.
    pub span: Range<usize>,
    pub kind: ErrorKind,
    /// Cuvântul care probabil trebuia scris în loc (corectare rapidă).
    pub hint: Option<String>,
}

// ---------------------------------------------------------- Compilarea ----

/// Instrucțiuni pentru mașina virtuală (vezi `vm.rs`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Instr {
    Act(Action),
    /// Începutul unui ciclu cu număr: pune ciclul (cu N repetări) pe stiva de cicluri.
    LoopCount(u32),
    /// Începutul unui ciclu „cît timp”: dacă condiția e adevărată pune ciclul pe stivă,
    /// altfel sare după sfârșitul lui din text.
    LoopWhile(Cond, usize),
    /// SFÎRȘIT CICLU: ia ciclul din vârful stivei (ca în Robocert 1.10, nu perechea
    /// din text) și sare înapoi la începutul lui sau, dacă s-a terminat, merge mai departe.
    EndLoop,
    Jump(usize),
    /// Sare la țintă dacă condiția este falsă.
    JumpUnless(Cond, usize),
    Call(usize),
    Return,
    Halt,
}

#[derive(Clone, Debug)]
pub struct Program {
    pub code: Vec<Instr>,
    /// Rândul din sursă (de la 1) pentru fiecare instrucțiune.
    pub lines: Vec<usize>,
    pub entry: usize,
}

/// Blocul deschis (pentru completarea automată).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BlockKind {
    Main,
    Procedure,
    Cycle,
    Condition,
}

#[derive(Default)]
pub struct Analysis {
    pub errors: Vec<CompileError>,
    pub warnings: Vec<Warning>,
    pub program: Option<Program>,
}

struct Line {
    kind: Kind,
    /// Rândul (de la 1).
    no: usize,
    /// Textul rândului fără spațiile de la capete, în octeți din sursă.
    span: Range<usize>,
}

fn lines(src: &str) -> Vec<Line> {
    let mut out = Vec::new();
    let mut start = 0;
    for (i, raw) in src.split('\n').enumerate() {
        let lead = raw.len() - raw.trim_start().len();
        let text = raw.trim();
        let s = start + lead;
        out.push(Line {
            kind: parse_line(text),
            no: i + 1,
            span: s..s + text.len(),
        });
        start += raw.len() + 1;
    }
    out
}

/// Perechile găsite prin numărare textuală, pentru un corp (procedură sau program).
#[derive(Default)]
struct Pairs {
    /// Sfârșitul ciclului pentru fiecare început de ciclu (indici de rând).
    cycle_end: HashMap<usize, usize>,
    cycle_start: HashMap<usize, usize>,
    /// ALTFEL (opțional) și SFÎRȘIT DACĂ pentru fiecare DACĂ.
    if_else: HashMap<usize, usize>,
    if_end: HashMap<usize, usize>,
    else_end: HashMap<usize, usize>,
}

#[derive(Clone, Copy, PartialEq)]
enum Open {
    Cycle(usize),
    If(usize),
}

struct Checker<'a> {
    src: &'a str,
    lines: &'a [Line],
    errors: Vec<CompileError>,
    warnings: Vec<Warning>,
    pairs: Pairs,
}

impl Checker<'_> {
    fn err(&mut self, i: usize, kind: ErrorKind) {
        let l = &self.lines[i];
        self.errors.push(CompileError {
            line: l.no,
            span: l.span.clone(),
            kind,
            hint: None,
        });
    }

    fn warn(&mut self, i: usize, kind: WarningKind) {
        let l = &self.lines[i];
        self.warnings.push(Warning {
            line: l.no,
            span: l.span.clone(),
            kind,
        });
    }

    /// Potrivește ciclurile și condițiile din corpul `body` (indici de rând).
    fn body(&mut self, body: Range<usize>) {
        let mut stack: Vec<Open> = Vec::new();
        let mut crossed = false;
        for i in body {
            // Un rând greșit care începe ca un ciclu / o condiție deschide totuși
            // blocul, ca SFÎRȘITUL lui să nu fie raportat a doua oară.
            let opens = match &self.lines[i].kind {
                Kind::Bad(..) => {
                    let c = canonical(&self.src[self.lines[i].span.clone()]);
                    if after_any(&c, REPEAT).is_some() || after_any(&c, WHILE).is_some() {
                        Some(Open::Cycle(i))
                    } else if after_any(&c, IF).is_some() {
                        Some(Open::If(i))
                    } else {
                        None
                    }
                }
                _ => None,
            };
            if let Some(o) = opens {
                stack.push(o);
                continue;
            }
            match self.lines[i].kind {
                Kind::Repeat(_) | Kind::While(_) => stack.push(Open::Cycle(i)),
                Kind::If(_) => stack.push(Open::If(i)),
                Kind::EndCycle => {
                    match stack.iter().rposition(|o| matches!(o, Open::Cycle(_))) {
                        Some(p) => {
                            let Open::Cycle(s) = stack.remove(p) else { unreachable!() };
                            if p != stack.len() && !crossed {
                                crossed = true;
                                self.warn(i, WarningKind::CycleClosedInsideCondition);
                            }
                            self.pairs.cycle_end.insert(s, i);
                            self.pairs.cycle_start.insert(i, s);
                        }
                        None => self.err(i, ErrorKind::StrayEndCycle),
                    }
                }
                Kind::Else => {
                    let open = stack
                        .iter()
                        .rev()
                        .find_map(|o| match o {
                            Open::If(s) => Some(*s),
                            Open::Cycle(_) => None,
                        })
                        .filter(|s| !self.pairs.if_else.contains_key(s));
                    match open {
                        Some(s) => {
                            // Un ciclu deschis după DACĂ rămâne deschis peste ALTFEL.
                            if stack.last() != Some(&Open::If(s)) && !crossed {
                                crossed = true;
                                self.warn(i, WarningKind::CycleClosedInsideCondition);
                            }
                            self.pairs.if_else.insert(s, i);
                        }
                        None => self.err(i, ErrorKind::StrayElse),
                    }
                }
                Kind::EndIf => match stack.iter().rposition(|o| matches!(o, Open::If(_))) {
                    Some(p) => {
                        let Open::If(s) = stack.remove(p) else { unreachable!() };
                        if p != stack.len() && !crossed {
                            crossed = true;
                            self.warn(i, WarningKind::CycleClosedInsideCondition);
                        }
                        self.pairs.if_end.insert(s, i);
                        if let Some(&e) = self.pairs.if_else.get(&s) {
                            self.pairs.else_end.insert(e, i);
                        }
                    }
                    None => self.err(i, ErrorKind::StrayEndCondition),
                },
                _ => {}
            }
        }
        for o in stack {
            let (Open::Cycle(s) | Open::If(s)) = o;
            if matches!(self.lines[s].kind, Kind::Bad(..)) {
                continue;
            }
            match o {
                Open::Cycle(s) => self.err(s, ErrorKind::UnclosedCycle),
                Open::If(s) => self.err(s, ErrorKind::UnclosedCondition),
            }
        }
    }

    /// Un ciclu „cît timp” fără mișcare sau apel în corp.
    fn loop_warnings(&mut self) {
        let mut found = Vec::new();
        for (&s, &e) in &self.pairs.cycle_end {
            if matches!(self.lines[s].kind, Kind::While(_))
                && !self.lines[s + 1..e].iter().any(|l| {
                    matches!(l.kind, Kind::Act(Action::Step | Action::Jump) | Kind::Call(..))
                })
            {
                found.push(s);
            }
        }
        found.sort_unstable();
        for s in found {
            self.warn(s, WarningKind::LoopWithoutMovement);
        }
    }
}

pub fn analyze(src: &str) -> Analysis {
    let lines = lines(src);
    let mut ck = Checker {
        src,
        lines: &lines,
        errors: Vec::new(),
        warnings: Vec::new(),
        pairs: Pairs::default(),
    };

    // Erorile de pe rânduri.
    for l in &lines {
        if let Kind::Bad(k, r, hint) = &l.kind {
            let s = l.span.start;
            ck.errors.push(CompileError {
                line: l.no,
                span: s + r.start..s + r.end,
                kind: k.clone(),
                hint: hint.clone(),
            });
        }
    }

    // Structura: proceduri, apoi ÎNCEPUT … SFÎRȘIT DE ALGORITM.
    #[derive(PartialEq)]
    enum Phase {
        Before,
        Proc(usize),
        Main,
        After,
    }
    let mut phase = Phase::Before;
    let mut procs: Vec<(usize, Range<usize>)> = Vec::new(); // antet, corp
    let mut main: Option<Range<usize>> = None;
    let mut begin = None;
    let mut seen_end = false;
    for (i, l) in lines.iter().enumerate() {
        match (&phase, &l.kind) {
            // Un antet de procedură greșit deschide totuși procedura.
            (Phase::Before, Kind::Bad(..))
                if after_any(&canonical(&src[l.span.clone()]), PROC).is_some() =>
            {
                phase = Phase::Proc(i);
            }
            (_, Kind::Bad(..)) | (_, Kind::Blank | Kind::Comment) => {}
            (Phase::Before, Kind::Proc(..)) => phase = Phase::Proc(i),
            (Phase::Before, Kind::EndProc) => ck.err(i, ErrorKind::StrayEndProcedure),
            (Phase::Before, Kind::Begin) => {
                begin = Some(i);
                phase = Phase::Main;
            }
            (Phase::Before, Kind::End) => {
                ck.err(i, ErrorKind::MissingBegin);
                seen_end = true;
                phase = Phase::After;
            }
            (Phase::Before, _) => ck.err(i, ErrorKind::CommandBeforeBegin),
            (Phase::Proc(h), Kind::EndProc) => {
                procs.push((*h, h + 1..i));
                phase = Phase::Before;
            }
            (Phase::Proc(h), Kind::Proc(..)) => {
                ck.err(*h, ErrorKind::ProcedureWithoutEnd);
                procs.push((*h, h + 1..i));
                phase = Phase::Proc(i);
            }
            (Phase::Proc(h), Kind::Begin) => {
                ck.err(*h, ErrorKind::ProcedureWithoutEnd);
                procs.push((*h, h + 1..i));
                begin = Some(i);
                phase = Phase::Main;
            }
            (Phase::Proc(_), _) => {}
            (Phase::Main, Kind::Begin) => ck.err(i, ErrorKind::DuplicateBegin),
            (Phase::Main, Kind::End) => {
                let b = begin.expect("început");
                main = Some(b + 1..i);
                seen_end = true;
                phase = Phase::After;
            }
            (Phase::Main, Kind::EndProc) => ck.err(i, ErrorKind::EndProcedureInMain),
            (Phase::Main, Kind::Proc(..)) => ck.err(i, ErrorKind::ProcedureInMain),
            (Phase::Main, _) => {}
            (Phase::After, Kind::Begin | Kind::End) => ck.err(i, ErrorKind::DuplicateBegin),
            (Phase::After, _) => ck.err(i, ErrorKind::TextAfterEnd),
        }
    }
    let end_span = src.len()..src.len();
    let last_line = lines.len();
    match phase {
        Phase::Proc(h) => {
            ck.err(h, ErrorKind::ProcedureWithoutEnd);
            procs.push((h, h + 1..lines.len()));
            if begin.is_none() && !seen_end {
                ck.errors.push(CompileError {
                    line: last_line,
                    span: end_span.clone(),
                    kind: ErrorKind::MissingBegin,
                    hint: None,
                });
            }
        }
        Phase::Before if !seen_end => ck.errors.push(CompileError {
            line: last_line,
            span: end_span.clone(),
            kind: ErrorKind::MissingBegin,
            hint: None,
        }),
        Phase::Main => {
            ck.errors.push(CompileError {
                line: last_line,
                span: end_span,
                kind: ErrorKind::MissingEnd,
                hint: None,
            });
            main = begin.map(|b| b + 1..lines.len());
        }
        _ => {}
    }

    // Procedurile: nume unice.
    let mut names: HashMap<String, usize> = HashMap::new();
    for &(h, _) in &procs {
        if let Kind::Proc(name, key) = &lines[h].kind {
            if names.contains_key(key) {
                ck.err(h, ErrorKind::DuplicateProcedure(name.clone()));
            } else {
                names.insert(key.clone(), h);
            }
        }
    }

    // Ciclurile și condițiile din fiecare corp.
    for (_, body) in &procs {
        ck.body(body.clone());
    }
    if let Some(m) = &main {
        ck.body(m.clone());
    }

    // Apelurile.
    let keys: Vec<String> = names.keys().cloned().collect();
    let key_refs: Vec<&str> = keys.iter().map(String::as_str).collect();
    let mut called: Vec<String> = Vec::new();
    for (i, l) in lines.iter().enumerate() {
        if let Kind::Call(name, key) = &l.kind {
            if names.contains_key(key) {
                called.push(key.clone());
            } else {
                let hint = suggest(key, name, &key_refs);
                let s = l.span.end - name.len();
                ck.errors.push(CompileError {
                    line: lines[i].no,
                    span: s..l.span.end,
                    kind: ErrorKind::UnknownProcedure(name.clone()),
                    hint,
                });
            }
        }
    }

    // Avertismente.
    ck.loop_warnings();
    for &(h, ref body) in &procs {
        let Kind::Proc(name, key) = &lines[h].kind else { continue };
        if !called.contains(key) {
            ck.warn(h, WarningKind::UnusedProcedure(name.clone()));
        }
        let mut depth = 0i32;
        for i in body.clone() {
            match &lines[i].kind {
                Kind::Repeat(_) | Kind::While(_) | Kind::If(_) => depth += 1,
                Kind::EndCycle | Kind::EndIf => depth -= 1,
                Kind::Call(_, k) if k == key && depth <= 0 => {
                    ck.warn(i, WarningKind::EndlessRecursion(name.clone()));
                    break;
                }
                _ => {}
            }
        }
    }
    if let Some(m) = &main
        && !lines[m.clone()]
            .iter()
            .any(|l| matches!(l.kind, Kind::Act(_) | Kind::Call(..)))
    {
        let b = begin.expect("început");
        ck.warn(b, WarningKind::EmptyProgram);
    }

    ck.errors.sort_by_key(|e| (e.line, e.span.start));
    ck.warnings.sort_by_key(|w| (w.line, w.span.start));
    let program = if ck.errors.is_empty() {
        Some(generate(&lines, &ck.pairs, &names, begin.expect("început")))
    } else {
        None
    };
    Analysis {
        errors: ck.errors,
        warnings: ck.warnings,
        program,
    }
}

/// Câte instrucțiuni produce un rând.
fn size(k: &Kind) -> usize {
    match k {
        Kind::Act(_)
        | Kind::Call(..)
        | Kind::Repeat(_)
        | Kind::While(_)
        | Kind::EndCycle
        | Kind::If(_)
        | Kind::Else
        | Kind::EndProc
        | Kind::End => 1,
        _ => 0,
    }
}

fn generate(lines: &[Line], p: &Pairs, names: &HashMap<String, usize>, begin: usize) -> Program {
    // Prima instrucțiune a fiecărui rând (și una în plus la sfârșit).
    let mut at = Vec::with_capacity(lines.len() + 1);
    let mut n = 0;
    for l in lines {
        at.push(n);
        n += size(&l.kind);
    }
    at.push(n);
    let mut code = Vec::with_capacity(n);
    let mut nos = Vec::with_capacity(n);
    for (i, l) in lines.iter().enumerate() {
        let mut emit = |ins: Instr| {
            code.push(ins);
            nos.push(l.no);
        };
        match &l.kind {
            Kind::Act(a) => emit(Instr::Act(*a)),
            Kind::Call(_, key) => emit(Instr::Call(at[names[key] + 1])),
            Kind::Repeat(count) => emit(Instr::LoopCount(*count)),
            Kind::While(c) => emit(Instr::LoopWhile(*c, at[p.cycle_end[&i]] + 1)),
            Kind::EndCycle => emit(Instr::EndLoop),
            Kind::If(c) => {
                let target = match p.if_else.get(&i) {
                    Some(&e) => at[e] + 1,
                    None => at[p.if_end[&i]],
                };
                emit(Instr::JumpUnless(*c, target));
            }
            Kind::Else => emit(Instr::Jump(at[p.else_end[&i]])),
            Kind::EndProc => emit(Instr::Return),
            Kind::End => emit(Instr::Halt),
            _ => {}
        }
    }
    Program {
        code,
        lines: nos,
        entry: at[begin + 1],
    }
}

/// Prima eroare sau programul compilat.
pub fn compile(src: &str) -> Result<Program, CompileError> {
    let a = analyze(src);
    match a.errors.into_iter().next() {
        Some(e) => Err(e),
        None => Ok(a.program.expect("program fără erori")),
    }
}

// ------------------------------------------------------------- Editorul ----

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TokenClass {
    Plain,
    Action,
    Control,
    Condition,
    Number,
    Bracket,
    Comment,
}

/// Împarte textul în segmente colorate pentru editor (nu dă erori).
/// Segmentele acoperă tot textul, în ordine; spațiile sunt `Plain`.
pub fn highlight(src: &str) -> Vec<(Range<usize>, TokenClass)> {
    let mut out = Vec::new();
    let mut at = 0;
    for (r, c) in words_highlight(src) {
        if r.start > at {
            out.push((at..r.start, TokenClass::Plain));
        }
        at = r.end;
        out.push((r, c));
    }
    if at < src.len() {
        out.push((at..src.len(), TokenClass::Plain));
    }
    out
}

/// Cuvintele colorate (fără spațiile dintre ele).
fn words_highlight(src: &str) -> Vec<(Range<usize>, TokenClass)> {
    let mut out = Vec::new();
    for l in lines(src) {
        let text = &src[l.span.clone()];
        let base = match class_of(&l.kind) {
            LineClass::Comment => {
                out.push((l.span.clone(), TokenClass::Comment));
                continue;
            }
            LineClass::Begin => TokenClass::Bracket,
            LineClass::Simple | LineClass::Color | LineClass::Special => TokenClass::Action,
            LineClass::Cycle | LineClass::Condition | LineClass::Procedure => TokenClass::Control,
            LineClass::Unknown => TokenClass::Plain,
        };
        let is_named = matches!(l.kind, Kind::Proc(..) | Kind::Call(..));
        let mut first = true;
        for (i, w) in word_ranges(text) {
            let word = &text[i..i + w];
            let n = normalize(word);
            let class = if word.chars().all(|c| c.is_ascii_digit()) {
                TokenClass::Number
            } else if CONDITION_WORDS.contains(&n.as_str()) {
                TokenClass::Condition
            } else if is_named && !first {
                TokenClass::Plain
            } else {
                base
            };
            first = false;
            let s = l.span.start + i;
            out.push((s..s + w, class));
        }
    }
    out
}

/// Cuvintele unui rând: (început, lungime) în octeți.
fn word_ranges(text: &str) -> Vec<(usize, usize)> {
    let mut out = Vec::new();
    let mut start = None;
    for (i, c) in text.char_indices() {
        let sep = c.is_whitespace();
        match (start, sep) {
            (None, false) => start = Some(i),
            (Some(s), true) => {
                out.push((s, i - s));
                start = None;
            }
            _ => {}
        }
    }
    if let Some(s) = start {
        out.push((s, text.len() - s));
    }
    out
}

/// Începutul rândului cu SFÎRȘIT DE ALGORITM (octeți), unde se inserează comenzile
/// când editorul n-are cursor.
pub fn main_end(src: &str) -> Option<usize> {
    let mut start = 0;
    let mut found = None;
    for raw in src.split('\n') {
        if parse_line(raw) == Kind::End {
            found = Some(start);
        }
        start += raw.len() + 1;
    }
    found
}

/// Cuvântul este ALTFEL (în oricare limbă).
pub fn is_else(word: &str) -> bool {
    ELSE.contains(&normalize(word).as_str())
}

/// Numele procedurilor definite în program, așa cum sunt scrise.
pub fn procedure_names(src: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    let mut keys: Vec<String> = Vec::new();
    for l in lines(src) {
        if let Kind::Proc(name, key) = l.kind
            && !keys.contains(&key)
        {
            keys.push(key);
            out.push(name);
        }
    }
    out
}

/// Blocul cel mai interior rămas deschis la sfârșitul textului.
pub fn open_block(src: &str) -> Option<BlockKind> {
    let mut outer: Option<BlockKind> = None;
    let mut stack: Vec<BlockKind> = Vec::new();
    for l in lines(src) {
        match l.kind {
            Kind::Proc(..) => {
                outer = Some(BlockKind::Procedure);
                stack.clear();
            }
            Kind::Begin => {
                outer = Some(BlockKind::Main);
                stack.clear();
            }
            Kind::EndProc | Kind::End => {
                outer = None;
                stack.clear();
            }
            Kind::Repeat(_) | Kind::While(_) => stack.push(BlockKind::Cycle),
            Kind::If(_) => stack.push(BlockKind::Condition),
            Kind::EndCycle => {
                if let Some(p) = stack.iter().rposition(|b| *b == BlockKind::Cycle) {
                    stack.remove(p);
                }
            }
            Kind::EndIf => {
                if let Some(p) = stack.iter().rposition(|b| *b == BlockKind::Condition) {
                    stack.remove(p);
                }
            }
            _ => {}
        }
    }
    stack.last().copied().or(outer)
}

/// Reindentează programul: corpul procedurilor și al ciclurilor / condițiilor
/// cu câte 4 spații; ATUNCI și ALTFEL stau la nivelul condiției. Textul
/// rândurilor rămâne neschimbat (fără spațiile de la capete).
pub fn format_program(src: &str) -> String {
    let mut out = Vec::new();
    let mut base = 0usize;
    let mut stack: Vec<BlockKind> = Vec::new();
    for (raw, l) in src.split('\n').zip(lines(src)) {
        let text = raw.trim();
        let depth = match l.kind {
            Kind::Proc(..) | Kind::Begin => {
                stack.clear();
                base = 0;
                0
            }
            Kind::EndProc | Kind::End => {
                stack.clear();
                base = 0;
                0
            }
            Kind::EndCycle | Kind::EndIf => {
                let want = if l.kind == Kind::EndCycle {
                    BlockKind::Cycle
                } else {
                    BlockKind::Condition
                };
                if let Some(p) = stack.iter().rposition(|b| *b == want) {
                    stack.remove(p);
                }
                base + stack.len()
            }
            Kind::Then | Kind::Else => (base + stack.len()).saturating_sub(1),
            _ => base + stack.len(),
        };
        match l.kind {
            Kind::Proc(..) => base = 1,
            Kind::Repeat(_) | Kind::While(_) => stack.push(BlockKind::Cycle),
            Kind::If(_) => stack.push(BlockKind::Condition),
            _ => {}
        }
        if text.is_empty() {
            out.push(String::new());
        } else {
            out.push(format!("{}{}", "    ".repeat(depth), text));
        }
    }
    out.join("\n")
}

/// Reindentarea din timpul scrierii (aceeași regulă ca `format_program`).
pub fn format(src: &str) -> String {
    format_program(src)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::check::WarningKind;
    use crate::rbc;

    fn example(name: &str) -> String {
        let (_, b) = crate::EXAMPLES
            .iter()
            .find(|(n, _)| *n == name)
            .unwrap_or_else(|| panic!("{name}"));
        rbc::read(b)
    }

    fn kinds(src: &str) -> Vec<ErrorKind> {
        analyze(src).errors.into_iter().map(|e| e.kind).collect()
    }

    fn main(body: &str) -> String {
        format!("НАЧАЛО АЛГОРИТМА\n{body}\nКОНЕЦ АЛГОРИТМА")
    }

    #[test]
    fn all_examples_compile_without_errors() {
        for (n, b) in crate::EXAMPLES {
            let a = analyze(&rbc::read(b));
            assert!(a.errors.is_empty(), "{n}: {:?}", a.errors);
            assert!(a.program.is_some(), "{n}");
        }
    }

    #[test]
    fn translate_changes_only_commands() {
        let src = "* Notă\nПРОЦЕДУРА Pas\n    шаг\n  ЕСЛИ НЕ КРАЙ ТОГДА\nЦВЕТ=темно-зеленый\nЦВЕТ+\nШГ\n\nВЫПОЛНИТЬ Pas";
        assert_eq!(
            translate(src, &RO),
            "* Notă\nPROCEDURA Pas\n    PAS\n  CONDITIA. DACA NU E MARGINE ATUNCI\nCULOARE=VERDE INTUNECAT\nCULOARE+\nШГ\n\nEXECUTA Pas"
        );
        assert_eq!(translate(&translate(src, &EN), &RO), translate(src, &RO));
    }

    #[test]
    fn zigzag2_warns_cycle_closed_inside_condition() {
        let a = analyze(&example("Zigzag 2"));
        assert!(
            a.warnings
                .iter()
                .any(|w| w.kind == WarningKind::CycleClosedInsideCondition),
            "{:?}",
            a.warnings
        );
    }

    #[test]
    fn three_languages_same_program() {
        let ro = "INCEPUT DE ALGORITM\nCICLU. EXECUTA 4 ORI\nPAS\nROTIRE 90\nSFIRSIT CICLU\nSFIRSIT DE ALGORITM";
        let ru = "НАЧАЛО АЛГОРИТМА\nЦИКЛ. ВЫПОЛНИТЬ 4 РАЗ\nШАГ\nПОВОРОТ 90\nКОНЕЦ ЦИКЛА\nКОНЕЦ АЛГОРИТМА";
        let en = "ALGORITHM BEGIN\nCYCLE. EXECUTE 4 TIMES\nSTEP\nROTATE 90\nEND OF CYCLE\nALGORITHM END";
        let code = compile(ro).unwrap().code;
        assert_eq!(code, compile(ru).unwrap().code);
        assert_eq!(code, compile(en).unwrap().code);
    }

    #[test]
    fn diacritics_case_and_spacing() {
        let src = "Început de algoritm\nciclu.executa  2 ori\n\tpas\nsfîrșit ciclu\nCICLU . EXECUTĂ PÎNĂ CÎND NU E MARGINE\nPAS\nSFÂRȘIT CICLU\nSfîrșit de algoritm";
        assert!(compile(src).is_ok(), "{:?}", analyze(src).errors);
    }

    #[test]
    fn procedure_names_case_insensitive() {
        let src = "ПРОЦЕДУРА п9994\nПОВОРОТ 45\nКОНЕЦ ПРОЦЕДУРЫ\nНАЧАЛО АЛГОРИТМА\nВЫПОЛНИТЬ П9994\nКОНЕЦ АЛГОРИТМА";
        assert!(compile(src).is_ok(), "{:?}", analyze(src).errors);
        assert_eq!(procedure_names(src), vec!["п9994".to_string()]);
    }

    #[test]
    fn colors_all_languages_and_typos() {
        for c in [
            "ЦВЕТ=ЖЕЛТЫЙ",
            "ЦВЕТ=ТЕМНО-ЗЕЛЕНЫЙ",
            "CULOARE=GALBEN",
            "culoare=verde intunecat",
            "COLOR=YELLOW",
            "CULOARE = TUROCOAZ",
            "CULOARE=TURCOAZ",
            "CULOARE=LBASTRU-DESCHIS",
            "CULOARE=ALBASTRU-DESCHIS",
            "CULOARE=ROȘU",
            "ЦВЕТ+",
            "COLOR-",
            "CULOARE +",
        ] {
            let src = main(c);
            assert!(compile(&src).is_ok(), "{c}: {:?}", analyze(&src).errors);
        }
        assert_eq!(
            compile(&main("CULOARE=GALBEN")).unwrap().code,
            compile(&main("ЦВЕТ=ЖЕЛТЫЙ")).unwrap().code
        );
        assert_eq!(
            kinds(&main("ЦВЕТ=ЗЕЛЕНОВАТЫЙ")),
            vec![ErrorKind::UnknownColor("ЗЕЛЕНОВАТЫЙ".into())]
        );
    }

    #[test]
    fn simple_commands_compile_to_actions() {
        let p = compile(&main("ШАГ\nПРЫЖОК\nПОВОРОТ 45\nПОВОРОТ 90\nЦВЕТ=КРАСНЫЙ\nЦВЕТ+\nЦВЕТ-\nУНИЧТОЖИТЬ\nВОССТАНОВИТЬ")).unwrap();
        let acts: Vec<Action> = p
            .code
            .iter()
            .filter_map(|i| match i {
                Instr::Act(a) => Some(*a),
                _ => None,
            })
            .collect();
        assert_eq!(
            acts,
            vec![
                Action::Step,
                Action::Jump,
                Action::Rotate45,
                Action::Rotate90,
                Action::SetColor(Color::Red),
                Action::ColorUp,
                Action::ColorDown,
                Action::Destroy,
                Action::Rebuild
            ]
        );
        assert_eq!(p.code.last(), Some(&Instr::Halt));
    }

    #[test]
    fn original_structure_errors() {
        assert_eq!(kinds("ШАГ"), vec![ErrorKind::CommandBeforeBegin, ErrorKind::MissingBegin]);
        assert_eq!(
            kinds("НАЧАЛО АЛГОРИТМА\nНАЧАЛО АЛГОРИТМА\nКОНЕЦ АЛГОРИТМА"),
            vec![ErrorKind::DuplicateBegin]
        );
        assert_eq!(kinds(&format!("{}\nШАГ", main("ШАГ"))), vec![ErrorKind::TextAfterEnd]);
        assert_eq!(kinds("НАЧАЛО АЛГОРИТМА\nШАГ"), vec![ErrorKind::MissingEnd]);
        assert_eq!(kinds(&main("ЦИКЛ. ВЫПОЛНИТЬ 0 РАЗ\nШАГ\nКОНЕЦ ЦИКЛА")), vec![ErrorKind::BadCount]);
        assert_eq!(kinds(&main("ЦИКЛ. ВЫПОЛНИТЬ РАЗ\nШАГ\nКОНЕЦ ЦИКЛА")), vec![ErrorKind::BadCount]);
        assert_eq!(kinds(&main("ПОВОРОТ 30")), vec![ErrorKind::BadAngle]);
        assert_eq!(kinds(&main("КОНЕЦ ЦИКЛА")), vec![ErrorKind::StrayEndCycle]);
        assert_eq!(kinds(&main("ИНАЧЕ")), vec![ErrorKind::StrayElse]);
        assert_eq!(kinds(&main("КОНЕЦ УСЛОВИЯ")), vec![ErrorKind::StrayEndCondition]);
        assert_eq!(kinds(&main("ЦИКЛ. ВЫПОЛНИТЬ 2 РАЗ\nШАГ")), vec![ErrorKind::UnclosedCycle]);
        assert_eq!(kinds(&main("УСЛОВИЕ. ЕСЛИ КРАЙ\nШАГ")), vec![ErrorKind::UnclosedCondition]);
        assert_eq!(kinds(&main("УСЛОВИЕ. ЕСЛИ ЗАБОР\nКОНЕЦ УСЛОВИЯ")), vec![ErrorKind::UnknownCondition("ЗАБОР".into())]);
        assert_eq!(kinds(&main("ЦИКЛ. ВЫПОЛНЯТЬ ПОКА\nКОНЕЦ ЦИКЛА")), vec![ErrorKind::ExpectedCondition]);
        assert_eq!(kinds(&main("ВЫПОЛНИТЬ ФИГУРА")), vec![ErrorKind::UnknownProcedure("ФИГУРА".into())]);
        assert_eq!(
            kinds("ПРОЦЕДУРА А\nШАГ\nНАЧАЛО АЛГОРИТМА\nВЫПОЛНИТЬ А\nКОНЕЦ АЛГОРИТМА"),
            vec![ErrorKind::ProcedureWithoutEnd]
        );
        assert_eq!(kinds(&format!("КОНЕЦ ПРОЦЕДУРЫ\n{}", main("ШАГ"))), vec![ErrorKind::StrayEndProcedure]);
        assert_eq!(kinds(&main("ШАГ\nКОНЕЦ ПРОЦЕДУРЫ")), vec![ErrorKind::EndProcedureInMain]);
        assert_eq!(kinds(&format!("ПРОЦЕДУРА 9А\nКОНЕЦ ПРОЦЕДУРЫ\n{}", main("ШАГ"))), vec![ErrorKind::BadProcedureName]);
        assert_eq!(
            kinds(&format!("ПРОЦЕДУРА А\nШАГ\nКОНЕЦ ПРОЦЕДУРЫ\nПРОЦЕДУРА а\nШАГ\nКОНЕЦ ПРОЦЕДУРЫ\n{}", main("ВЫПОЛНИТЬ А"))),
            vec![ErrorKind::DuplicateProcedure("а".into())]
        );
    }

    #[test]
    fn errors_have_lines_and_spans() {
        let src = "НАЧАЛО АЛГОРИТМА\n  СЛАТ\nКОНЕЦ АЛГОРИТМА";
        let e = &analyze(src).errors[0];
        assert_eq!(e.line, 2);
        assert_eq!(&src[e.span.clone()], "СЛАТ");
    }

    #[test]
    fn misspelled_command_gets_hint() {
        let a = analyze(&main("SLAT"));
        assert_eq!(a.errors[0].kind, ErrorKind::UnknownCommand("SLAT".into()));
        assert_eq!(a.errors[0].hint.as_deref(), Some("SALT"));
        let a = analyze(&main("ПРЫЖК"));
        assert_eq!(a.errors[0].hint.as_deref(), Some("ПРЫЖОК"));
        let a = analyze("ПРОЦЕДУРА ФИГУРА\nШАГ\nКОНЕЦ ПРОЦЕДУРЫ\nНАЧАЛО АЛГОРИТМА\nВЫПОЛНИТЬ ФИГРА\nКОНЕЦ АЛГОРИТМА");
        assert_eq!(a.errors[0].hint.as_deref(), Some("ФИГУРА"));
    }

    #[test]
    fn warnings() {
        let w = |src: &str| -> Vec<WarningKind> {
            analyze(src).warnings.into_iter().map(|w| w.kind).collect()
        };
        assert_eq!(w(&main("")), vec![WarningKind::EmptyProgram]);
        assert_eq!(
            w(&main("ЦИКЛ. ВЫПОЛНЯТЬ ПОКА НЕ ЛИНИЯ\nПОВОРОТ 90\nКОНЕЦ ЦИКЛА")),
            vec![WarningKind::LoopWithoutMovement]
        );
        assert_eq!(
            w(&format!("ПРОЦЕДУРА А\nШАГ\nКОНЕЦ ПРОЦЕДУРЫ\n{}", main("ШАГ"))),
            vec![WarningKind::UnusedProcedure("А".into())]
        );
        assert_eq!(
            w(&format!("ПРОЦЕДУРА А\nШАГ\nВЫПОЛНИТЬ А\nКОНЕЦ ПРОЦЕДУРЫ\n{}", main("ВЫПОЛНИТЬ А"))),
            vec![WarningKind::EndlessRecursion("А".into())]
        );
    }

    #[test]
    fn counted_loop_and_condition_code() {
        // CICLU de 2 ori cu un PAS: LoopCount, Act, EndLoop, Halt.
        let p = compile(&main("ЦИКЛ. ВЫПОЛНИТЬ 2 РАЗ\nШАГ\nКОНЕЦ ЦИКЛА")).unwrap();
        assert_eq!(
            p.code,
            vec![
                Instr::LoopCount(2),
                Instr::Act(Action::Step),
                Instr::EndLoop,
                Instr::Halt
            ]
        );
        assert_eq!(p.lines, vec![2, 3, 4, 5]);
        let not_border = Cond { negated: true, kind: CondKind::Border };
        let p = compile(&main("УСЛОВИЕ. ЕСЛИ НЕ КРАЙ\nТОГДА\nШАГ\nИНАЧЕ\nПРЫЖОК\nКОНЕЦ УСЛОВИЯ")).unwrap();
        assert_eq!(
            p.code,
            vec![
                Instr::JumpUnless(not_border, 3),
                Instr::Act(Action::Step),
                Instr::Jump(4),
                Instr::Act(Action::Jump),
                Instr::Halt
            ]
        );
    }

    #[test]
    fn then_on_same_line() {
        assert!(compile(&main("CONDITIA. DACA NU E MARGINE ATUNCI\nPAS\nSFIRSIT DACA")).is_ok());
        assert!(compile(&main("DACA MARGINE\nROTIRE 90\nSFIRSIT DACA")).is_ok());
    }

    #[test]
    fn format_keeps_zigzag2_running() {
        let t = example("Zigzag 2");
        let f = format_program(&t);
        assert_eq!(compile(&f).unwrap().code, compile(&t).unwrap().code);
        assert!(f.lines().any(|l| l == "    ЦИКЛ. ВЫПОЛНЯТЬ ПОКА НЕ КРАЙ"), "{f}");
    }

    #[test]
    fn format_indents_blocks() {
        let src = "ПРОЦЕДУРА А\nШАГ\nКОНЕЦ ПРОЦЕДУРЫ\nНАЧАЛО АЛГОРИТМА\nЦИКЛ. ВЫПОЛНИТЬ 2 РАЗ\n  УСЛОВИЕ. ЕСЛИ КРАЙ\nТОГДА\nПОВОРОТ 90\nИНАЧЕ\nШАГ\nКОНЕЦ УСЛОВИЯ\nКОНЕЦ ЦИКЛА\nКОНЕЦ АЛГОРИТМА";
        let want = "ПРОЦЕДУРА А\n    ШАГ\nКОНЕЦ ПРОЦЕДУРЫ\nНАЧАЛО АЛГОРИТМА\nЦИКЛ. ВЫПОЛНИТЬ 2 РАЗ\n    УСЛОВИЕ. ЕСЛИ КРАЙ\n    ТОГДА\n        ПОВОРОТ 90\n    ИНАЧЕ\n        ШАГ\n    КОНЕЦ УСЛОВИЯ\nКОНЕЦ ЦИКЛА\nКОНЕЦ АЛГОРИТМА";
        assert_eq!(format_program(src), want);
    }

    #[test]
    fn line_class_matches_examples() {
        assert_eq!(line_class("ЦИКЛ. ВЫПОЛНИТЬ 8 РАЗ"), LineClass::Cycle);
        assert_eq!(line_class("* Программа"), LineClass::Comment);
        assert_eq!(line_class("НАЧАЛО АЛГОРИТМА"), LineClass::Begin);
        assert_eq!(line_class("  ШАГ"), LineClass::Simple);
        assert_eq!(line_class("ЦВЕТ=ЖЕЛТЫЙ"), LineClass::Color);
        assert_eq!(line_class("УНИЧТОЖИТЬ"), LineClass::Special);
        assert_eq!(line_class("ТОГДА"), LineClass::Condition);
        assert_eq!(line_class("ВЫПОЛНИТЬ П9994"), LineClass::Procedure);
        assert_eq!(line_class("бла"), LineClass::Unknown);
    }

    #[test]
    fn open_block_is_innermost() {
        assert_eq!(open_block("НАЧАЛО АЛГОРИТМА\nЦИКЛ. ВЫПОЛНИТЬ 2 РАЗ\nУСЛОВИЕ. ЕСЛИ КРАЙ"), Some(BlockKind::Condition));
        assert_eq!(open_block("НАЧАЛО АЛГОРИТМА\nЦИКЛ. ВЫПОЛНИТЬ 2 РАЗ"), Some(BlockKind::Cycle));
        assert_eq!(open_block("ПРОЦЕДУРА А\nШАГ"), Some(BlockKind::Procedure));
        assert_eq!(open_block("НАЧАЛО АЛГОРИТМА\nШАГ"), Some(BlockKind::Main));
        assert_eq!(open_block(&main("ШАГ")), None);
    }

    #[test]
    fn highlight_classes() {
        let src = "* x\nЦИКЛ. ВЫПОЛНИТЬ 8 РАЗ";
        let h = highlight(src);
        assert!(h.contains(&(0..3, TokenClass::Comment)));
        assert!(h.iter().any(|(r, c)| &src[r.clone()] == "8" && *c == TokenClass::Number));
    }

    #[test]
    fn keywords_tables_compile() {
        for kw in [&RO, &RU, &EN] {
            let lines = [
                format!("{} P", kw.procedure),
                kw.step.to_string(),
                kw.end_procedure.to_string(),
                kw.begin.to_string(),
                format!("{} 2 {}", kw.repeat, kw.times),
                kw.jump.to_string(),
                kw.end_cycle.to_string(),
                format!("{} {}", kw.while_, kw.not_border),
                kw.step.to_string(),
                kw.end_cycle.to_string(),
                format!("{} {}", kw.if_, kw.line),
                kw.then.to_string(),
                kw.rotate90.to_string(),
                kw.else_.to_string(),
                format!("{} P", kw.execute),
                kw.end_if.to_string(),
                format!("{} {}", kw.if_, kw.not_line),
                kw.rotate45.to_string(),
                kw.end_if.to_string(),
                format!("{}={}", kw.color, kw.colors[9]),
                format!("{}+", kw.color),
                kw.destroy.to_string(),
                kw.rebuild.to_string(),
                format!("{} {}", kw.if_, kw.border),
                kw.jump.to_string(),
                kw.end_if.to_string(),
                kw.end.to_string(),
            ];
            let src = lines.join("\n");
            let a = analyze(&src);
            assert!(a.errors.is_empty(), "{src}\n{:?}", a.errors);
            for c in kw.colors {
                assert!(compile(&main(&format!("{}={c}", kw.color))).is_ok(), "{c}");
            }
        }
    }

    #[test]
    fn main_end_is_start_of_end_line() {
        let src = "НАЧАЛО АЛГОРИТМА\nШАГ\n  КОНЕЦ АЛГОРИТМА\n";
        assert_eq!(main_end(src), Some(src.find("  КОНЕЦ").unwrap()));
        assert_eq!(main_end("ШАГ"), None);
    }

    #[test]
    fn highlight_covers_whole_text() {
        let src = "* x\nЦИКЛ. ВЫПОЛНИТЬ 8 РАЗ\n\n  ШАГ  \nбла бла";
        let h = highlight(src);
        let mut at = 0;
        for (r, _) in &h {
            assert_eq!(r.start, at, "{h:?}");
            at = r.end;
        }
        assert_eq!(at, src.len());
    }
}
