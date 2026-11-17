//! Textele interfeței în română, rusă și engleză.

use crate::check::WarningKind;
use crate::lang::{self, ErrorKind, Keywords};
use crate::vm::RuntimeError;

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Lang {
    Ro,
    Ru,
    En,
}

impl Lang {
    pub const ALL: [Lang; 3] = [Lang::Ro, Lang::Ru, Lang::En];

    /// Limba ferestrei de actualizare (biblioteca `app-update`).
    pub fn update_lang(self) -> app_update::Lang {
        match self {
            Lang::Ro => app_update::Lang::Ro,
            Lang::Ru => app_update::Lang::Ru,
            Lang::En => app_update::Lang::En,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Lang::Ro => "Română",
            Lang::Ru => "Русский",
            Lang::En => "English",
        }
    }

    pub fn t(self) -> &'static Strings {
        match self {
            Lang::Ro => &RO,
            Lang::Ru => &RU,
            Lang::En => &EN,
        }
    }
}

pub struct Strings {
    /// Cuvintele-cheie scrise de butoane și de sugestii.
    pub kw: &'static Keywords,
    pub title: &'static str,
    pub new: &'static str,
    pub open: &'static str,
    pub save: &'static str,
    pub save_as: &'static str,
    pub save_picture: &'static str,
    pub png_files: &'static str,
    pub close_tab: &'static str,
    pub examples: &'static str,
    pub help: &'static str,
    pub settings: &'static str,
    pub theme: &'static str,
    pub theme_system: &'static str,
    pub theme_light: &'static str,
    pub theme_dark: &'static str,
    pub run: &'static str,
    pub step_once: &'static str,
    pub pause: &'static str,
    pub stop: &'static str,
    pub reset: &'static str,
    pub check: &'static str,
    pub format: &'static str,
    pub manual: &'static str,
    pub manual_hint: &'static str,
    pub record: &'static str,
    pub advanced: &'static str,
    /// Numele culorilor, în ordinea din `Color::ALL`.
    pub color_names: [&'static str; 16],
    pub speed: &'static str,
    pub instant: &'static str,
    pub field: &'static str,
    /// „Câmp” din bara de stare.
    pub field_status: &'static str,
    pub columns: &'static str,
    pub rows: &'static str,
    pub show_jumps: &'static str,
    pub show_grid: &'static str,
    pub program: &'static str,
    pub untitled: &'static str,
    pub ready: &'static str,
    pub running: &'static str,
    pub paused: &'static str,
    pub finished: &'static str,
    pub stopped: &'static str,
    pub no_errors: &'static str,
    pub error_line: &'static str,
    pub state_empty: &'static str,
    pub state_loaded: &'static str,
    pub state_modified: &'static str,
    pub state_saved: &'static str,
    pub total_lines: &'static str,
    pub current_line: &'static str,
    pub robot: &'static str,
    pub line_cond: &'static str,
    pub border_cond: &'static str,
    pub unsaved_title: &'static str,
    pub unsaved_text: &'static str,
    pub discard: &'static str,
    pub cancel: &'static str,
    pub file_error: &'static str,
    pub rbc_files: &'static str,
    pub problems: &'static str,
    pub no_problems: &'static str,
    pub live_check: &'static str,
    pub did_you_mean: &'static str,
    pub fix: &'static str,
    pub line_short: &'static str,
    pub summary: fn(usize, usize) -> String,
    pub help_text: &'static [(&'static str, &'static str)],
    pub about: &'static str,
    /// „Autor” în fereastra de ajutor, urmat de nume și de linkuri.
    pub author: &'static str,
    /// Etichetele linkurilor de sub autor, în fereastra de ajutor.
    pub website: &'static str,
    pub email: &'static str,
    pub source: &'static str,
    pub shortcuts: &'static str,
}

impl Strings {
    pub fn compile_error(&self, lang: Lang, e: &ErrorKind) -> String {
        use ErrorKind::*;
        let k = self.kw;
        match lang {
            Lang::Ro => match e {
                UnknownCommand(w) => format!("Comandă necunoscută „{w}”"),
                UnknownCondition(w) => format!(
                    "Condiție necunoscută „{w}” (se poate {} sau {})",
                    k.border, k.line
                ),
                ExpectedCondition => format!("Lipsește condiția ({} sau {})", k.border, k.line),
                UnknownColor(w) if w.is_empty() => {
                    format!("După {} se scrie =culoare, + sau -", k.color)
                }
                UnknownColor(w) => format!("Culoare necunoscută „{w}”"),
                BadCount => format!(
                    "Numărul N trebuie să fie întreg și mai mare decât zero: {} N {}",
                    k.repeat, k.times
                ),
                BadAngle => "Rotirea se face doar cu 45 sau 90 de grade".into(),
                BadProcedureName => {
                    "Numele procedurii lipsește sau începe cu o cifră".into()
                }
                MissingBegin => format!("Nu se găsește începutul algoritmului ({})", k.begin),
                MissingEnd => format!("Nu se găsește sfârșitul algoritmului ({})", k.end),
                DuplicateBegin => format!(
                    "Programul poate avea un singur {} și un singur {}",
                    k.begin, k.end
                ),
                TextAfterEnd => "După sfârșitul algoritmului nu mai pot fi scrise alte comenzi".into(),
                CommandBeforeBegin => "Până la începutul algoritmului pot fi scrise doar proceduri".into(),
                ProcedureWithoutEnd => format!("În procedură lipsește comanda {}", k.end_procedure),
                StrayEndProcedure => format!(
                    "{} fără {} <nume> înainte",
                    k.end_procedure, k.procedure
                ),
                EndProcedureInMain => format!(
                    "{} nu poate sta între {} și {}",
                    k.end_procedure, k.begin, k.end
                ),
                ProcedureInMain => format!("Procedurile se scriu înainte de {}", k.begin),
                DuplicateProcedure(n) => format!("Procedura „{n}” este definită de două ori"),
                UnknownProcedure(n) => format!("Procedura „{n}” nu există"),
                StrayEndCycle => format!("{} fără ciclu deschis", k.end_cycle),
                StrayEndCondition => format!("{} fără condiție deschisă", k.end_if),
                StrayElse => format!("{} fără {}", k.else_, k.if_),
                UnclosedCycle => format!("Ciclul nu este închis cu {}", k.end_cycle),
                UnclosedCondition => format!("Condiția nu este închisă cu {}", k.end_if),
            },
            Lang::Ru => match e {
                UnknownCommand(w) => format!("Неизвестная команда «{w}»"),
                UnknownCondition(w) => format!(
                    "Неизвестное условие «{w}» (можно {} или {})",
                    k.border, k.line
                ),
                ExpectedCondition => format!("Нет условия ({} или {})", k.border, k.line),
                UnknownColor(w) if w.is_empty() => {
                    format!("После {} пишется =цвет, + или -", k.color)
                }
                UnknownColor(w) => format!("Неизвестный цвет «{w}»"),
                BadCount => format!(
                    "Число N должно быть целым и больше нуля: {} N {}",
                    k.repeat, k.times
                ),
                BadAngle => "Поворот возможен только на 45 или 90 градусов".into(),
                BadProcedureName => "Имя процедуры не указано или начинается с цифры".into(),
                MissingBegin => format!("Не найдено начало алгоритма ({})", k.begin),
                MissingEnd => format!("Не найден конец алгоритма ({})", k.end),
                DuplicateBegin => format!(
                    "Программа может иметь только одно {} и один {}",
                    k.begin, k.end
                ),
                TextAfterEnd => "После конца алгоритма ничего не должно быть".into(),
                CommandBeforeBegin => "До начала алгоритма ничего не должно быть, кроме процедур".into(),
                ProcedureWithoutEnd => format!("У процедуры нет команды {}", k.end_procedure),
                StrayEndProcedure => format!(
                    "{} без команды {} <имя> перед ней",
                    k.end_procedure, k.procedure
                ),
                EndProcedureInMain => format!(
                    "{} не может находиться между {} и {}",
                    k.end_procedure, k.begin, k.end
                ),
                ProcedureInMain => format!("Процедуры пишутся до команды {}", k.begin),
                DuplicateProcedure(n) => format!("Процедура «{n}» описана дважды"),
                UnknownProcedure(n) => format!("Процедура «{n}» не найдена"),
                StrayEndCycle => format!("{} без открытого цикла", k.end_cycle),
                StrayEndCondition => format!("{} без открытого условия", k.end_if),
                StrayElse => format!("{} без {}", k.else_, k.if_),
                UnclosedCycle => format!("Цикл не закрыт командой {}", k.end_cycle),
                UnclosedCondition => format!("Условие не закрыто командой {}", k.end_if),
            },
            Lang::En => match e {
                UnknownCommand(w) => format!("Unknown command \"{w}\""),
                UnknownCondition(w) => {
                    format!("Unknown condition \"{w}\" (use {} or {})", k.border, k.line)
                }
                ExpectedCondition => format!("Missing condition ({} or {})", k.border, k.line),
                UnknownColor(w) if w.is_empty() => {
                    format!("{} must be followed by =color, + or -", k.color)
                }
                UnknownColor(w) => format!("Unknown color \"{w}\""),
                BadCount => format!(
                    "N must be a whole number greater than zero: {} N {}",
                    k.repeat, k.times
                ),
                BadAngle => "The robot turns only by 45 or 90 degrees".into(),
                BadProcedureName => "The procedure name is missing or starts with a digit".into(),
                MissingBegin => format!("The algorithm has no beginning ({})", k.begin),
                MissingEnd => format!("The algorithm has no end ({})", k.end),
                DuplicateBegin => format!(
                    "A program has only one {} and one {}",
                    k.begin, k.end
                ),
                TextAfterEnd => "Nothing can stand after the end of the algorithm".into(),
                CommandBeforeBegin => {
                    "Only procedures can stand before the beginning of the algorithm".into()
                }
                ProcedureWithoutEnd => format!("The procedure has no {}", k.end_procedure),
                StrayEndProcedure => format!(
                    "{} without {} <name> before it",
                    k.end_procedure, k.procedure
                ),
                EndProcedureInMain => format!(
                    "{} cannot stand between {} and {}",
                    k.end_procedure, k.begin, k.end
                ),
                ProcedureInMain => format!("Procedures are written before {}", k.begin),
                DuplicateProcedure(n) => format!("Procedure \"{n}\" is defined twice"),
                UnknownProcedure(n) => format!("Procedure \"{n}\" does not exist"),
                StrayEndCycle => format!("{} without an open cycle", k.end_cycle),
                StrayEndCondition => format!("{} without an open condition", k.end_if),
                StrayElse => format!("{} without {}", k.else_, k.if_),
                UnclosedCycle => format!("The cycle is not closed with {}", k.end_cycle),
                UnclosedCondition => format!("The condition is not closed with {}", k.end_if),
            },
        }
    }

    pub fn warning(&self, lang: Lang, w: &WarningKind) -> String {
        use WarningKind::*;
        let k = self.kw;
        match lang {
            Lang::Ro => match w {
                UnusedProcedure(n) => format!("Procedura „{n}” nu este folosită niciodată"),
                LoopWithoutMovement => format!(
                    "Ciclul {} nu mută robotul și poate rula la nesfârșit",
                    k.while_
                ),
                EndlessRecursion(n) => {
                    format!("Procedura „{n}” se apelează pe ea însăși fără oprire")
                }
                EmptyProgram => "Algoritmul nu conține nicio comandă".into(),
                CycleClosedInsideCondition => "Ciclul și condiția se încrucișează: programul rulează ca în Robocert 1.10, dar e greu de urmărit".into(),
            },
            Lang::Ru => match w {
                UnusedProcedure(n) => format!("Процедура «{n}» нигде не используется"),
                LoopWithoutMovement => format!(
                    "Цикл {} не двигает робота и может не закончиться",
                    k.while_
                ),
                EndlessRecursion(n) => format!("Процедура «{n}» вызывает себя без остановки"),
                EmptyProgram => "В алгоритме нет команд".into(),
                CycleClosedInsideCondition => "Цикл и условие пересекаются: программа выполняется как в Робочерте 1.10, но её трудно читать".into(),
            },
            Lang::En => match w {
                UnusedProcedure(n) => format!("Procedure \"{n}\" is never used"),
                LoopWithoutMovement => format!(
                    "The {} cycle does not move the robot and may never end",
                    k.while_
                ),
                EndlessRecursion(n) => format!("Procedure \"{n}\" calls itself without stopping"),
                EmptyProgram => "The algorithm has no commands".into(),
                CycleClosedInsideCondition => "The cycle and the condition overlap: the program runs as in Robocert 1.10, but it is hard to follow".into(),
            },
        }
    }

    pub fn runtime_error(&self, lang: Lang, e: RuntimeError) -> &'static str {
        match (lang, e) {
            (Lang::Ro, RuntimeError::OutOfField) => "Robodes nu poate ieși în afara câmpului!",
            (Lang::Ro, RuntimeError::StackOverflow) => {
                "Stiva este plină (procedura se apelează la nesfârșit)"
            }
            (Lang::Ru, RuntimeError::OutOfField) => "Робочерт не может выходить за пределы поля!",
            (Lang::Ru, RuntimeError::StackOverflow) => {
                "Переполнение стека (процедура вызывает себя бесконечно)"
            }
            (Lang::En, RuntimeError::OutOfField) => "Robochert cannot leave the field!",
            (Lang::En, RuntimeError::StackOverflow) => {
                "Stack overflow (a procedure calls itself forever)"
            }
        }
    }
}

pub static RO: Strings = Strings {
    kw: &lang::RO,
    title: "Robocert",
    new: "Nou",
    open: "Deschide…",
    save: "Salvează",
    save_as: "Salvează ca…",
    save_picture: "Salvează imaginea…",
    png_files: "Imagini PNG",
    close_tab: "Închide fișierul",
    examples: "Exemple",
    help: "Ajutor",
    settings: "Setări",
    theme: "Tema",
    theme_system: "Ca sistemul",
    theme_light: "Luminoasă",
    theme_dark: "Întunecată",
    run: "Execută",
    step_once: "Pas cu pas",
    pause: "Pauză",
    stop: "Stop",
    reset: "Curăță câmpul",
    check: "Verifică",
    format: "Formatează",
    manual: "Regim manual",
    manual_hint: "Mișcă robotul:",
    record: "Înregistrează algoritmul",
    advanced: "Arată comenzile avansate",
    color_names: [
        "negru",
        "brun",
        "verde întunecat",
        "bej",
        "albastru întunecat",
        "violet",
        "turcoaz",
        "gri",
        "argintiu",
        "roșu",
        "verde",
        "galben",
        "albastru",
        "liliachiu",
        "albastru-deschis",
        "străveziu",
    ],
    speed: "Viteza",
    instant: "Instant",
    field: "Câmpul",
    field_status: "Câmp",
    columns: "Coloane",
    rows: "Rânduri",
    show_jumps: "Arată salturile",
    show_grid: "Arată grila",
    program: "Program",
    untitled: "Fișier nou",
    ready: "Gata de lucru",
    running: "Se execută…",
    paused: "Pauză",
    finished: "Execuția finisată",
    stopped: "Executarea a fost oprită",
    no_errors: "Programul nu conține erori",
    error_line: "Eroare în rândul",
    state_empty: "Gol",
    state_loaded: "Încărcat",
    state_modified: "Modificat",
    state_saved: "Salvat",
    total_lines: "Total rânduri",
    current_line: "Rândul curent",
    robot: "Robot",
    line_cond: "Linie",
    border_cond: "Margine",
    unsaved_title: "Modificări nesalvate",
    unsaved_text: "Fișierul nu este salvat. Salvați modificările?",
    discard: "Nu salva",
    cancel: "Anulare",
    file_error: "Nu pot deschide/salva fișierul",
    rbc_files: "Programe Robocert",
    problems: "Probleme",
    no_problems: "Nicio problemă găsită",
    live_check: "Verifică programul în timp ce scriu",
    did_you_mean: "Poate ați vrut",
    fix: "Corectează",
    line_short: "rândul",
    summary: |e, w| match (e, w) {
        (0, 0) => "Programul nu conține erori".into(),
        (0, w) => format!("Fără erori · avertismente: {w}"),
        (e, 0) => format!("Erori: {e}"),
        (e, w) => format!("Erori: {e} · avertismente: {w}"),
    },
    help_text: &[
        (
            "Câmpul",
            "Robodes se mișcă pe nodurile unei grile, în opt direcții. La început stă în colțul din stânga-sus și privește spre dreapta.",
        ),
        (
            "INCEPUT DE ALGORITM … SFIRSIT DE ALGORITM",
            "Între ele se scrie algoritmul. Înainte de INCEPUT pot sta doar proceduri.",
        ),
        ("PAS", "Robodes face un pas înainte și lasă o linie."),
        ("SALT", "Robodes face un pas înainte fără să lase linie."),
        (
            "ROTIRE 45 / ROTIRE 90",
            "Robodes se rotește cu 45° sau 90° în sensul acelor ceasornicului.",
        ),
        (
            "CULOARE=ROSU, CULOARE+, CULOARE-",
            "Culoarea liniilor: una din cele 16 culori, următoarea sau precedenta. Cu STRAVEZIU, PAS nu lasă linie.",
        ),
        (
            "ANULEAZA / RESTITUIE",
            "Robodes dispare de pe câmp și reapare. Programul continuă.",
        ),
        (
            "CICLU. EXECUTA N ORI … SFIRSIT CICLU",
            "Repetă comenzile dintre ele de N ori.",
        ),
        (
            "CICLU. EXECUTA PINA CIND [NU E] condiție … SFIRSIT CICLU",
            "Repetă comenzile cât timp condiția este adevărată.",
        ),
        (
            "CONDITIA. DACA [NU E] condiție  ATUNCI … ALTFEL … SFIRSIT DACA",
            "Execută comenzile de după ATUNCI dacă condiția e adevărată, altfel pe cele de după ALTFEL (ALTFEL poate lipsi).",
        ),
        (
            "MARGINE",
            "Adevărat când pasul următor ar ieși din câmp.",
        ),
        (
            "LINIE",
            "Adevărat când în fața robotului este deja o linie (sau marginea).",
        ),
        (
            "PROCEDURA Nume … SFIRSIT PROCEDURA",
            "Definește o procedură, înainte de INCEPUT DE ALGORITM.",
        ),
        ("EXECUTA Nume", "Execută procedura cu numele dat."),
        ("* comentariu", "Rândul care începe cu * este ignorat."),
        (
            "Regim manual",
            "Robodes se mișcă din butoane sau cu săgețile; cu „Înregistrează algoritmul” comenzile se scriu în editor.",
        ),
        (
            "Verificare",
            "Programul este verificat în timp ce scrieți: greșelile sunt subliniate cu roșu, avertismentele cu galben. Lista „Probleme” arată toate greșelile; un click duce la rândul respectiv, iar „Corectează” înlocuiește cuvântul greșit.",
        ),
        (
            "Limbă",
            "Cuvintele-cheie pot fi scrise în română (cu sau fără diacritice), engleză sau rusă, cu litere mari sau mici.",
        ),
    ],
    about: "Robocert — mediu de învățare a algoritmilor pentru elevi.",
    author: "Autor",
    website: "Pagina web",
    email: "Email",
    source: "Cod sursă",
    shortcuts: "F5 — execută · F6 — pas cu pas · Esc — stop · F7 — verifică · Ctrl+Shift+F — formatează · Ctrl+S/O/N/W — fișiere",
};

pub static RU: Strings = Strings {
    kw: &lang::RU,
    title: "Робочерт",
    new: "Новый",
    open: "Открыть…",
    save: "Сохранить",
    save_as: "Сохранить как…",
    save_picture: "Сохранить картинку…",
    png_files: "Картинки PNG",
    close_tab: "Закрыть файл",
    examples: "Примеры",
    help: "Помощь",
    settings: "Настройки",
    theme: "Тема",
    theme_system: "Как в системе",
    theme_light: "Светлая",
    theme_dark: "Тёмная",
    run: "Выполнить",
    step_once: "По шагам",
    pause: "Пауза",
    stop: "Стоп",
    reset: "Очистить поле",
    check: "Проверить",
    format: "Форматировать",
    manual: "Ручной режим",
    manual_hint: "Двигать робота:",
    record: "Записывать алгоритм",
    advanced: "Показывать продвинутые команды",
    color_names: [
        "чёрный",
        "коричневый",
        "тёмно-зелёный",
        "бежевый",
        "тёмно-синий",
        "фиолетовый",
        "бирюзовый",
        "серый",
        "серебряный",
        "красный",
        "зелёный",
        "жёлтый",
        "синий",
        "сиреневый",
        "голубой",
        "прозрачный",
    ],
    speed: "Скорость",
    instant: "Мгновенно",
    field: "Поле",
    field_status: "Поле",
    columns: "Столбцы",
    rows: "Строки",
    show_jumps: "Показывать прыжки",
    show_grid: "Показывать сетку",
    program: "Программа",
    untitled: "Новый файл",
    ready: "Готов к работе",
    running: "Выполняется…",
    paused: "Пауза",
    finished: "Выполнение завершено",
    stopped: "Выполнение остановлено",
    no_errors: "Программа не содержит ошибок",
    error_line: "Ошибка в строке",
    state_empty: "Пустой",
    state_loaded: "Загружен",
    state_modified: "Изменен",
    state_saved: "Сохранен",
    total_lines: "Всего строк",
    current_line: "Текущая строка",
    robot: "Робот",
    line_cond: "Линия",
    border_cond: "Край",
    unsaved_title: "Несохранённые изменения",
    unsaved_text: "Файл не сохранён. Сохранить изменения?",
    discard: "Не сохранять",
    cancel: "Отмена",
    file_error: "Не удалось открыть/сохранить файл",
    rbc_files: "Программы Робочерта",
    problems: "Проблемы",
    no_problems: "Проблем не найдено",
    live_check: "Проверять программу во время набора",
    did_you_mean: "Возможно, вы имели в виду",
    fix: "Исправить",
    line_short: "строка",
    summary: |e, w| match (e, w) {
        (0, 0) => "Программа не содержит ошибок".into(),
        (0, w) => format!("Ошибок нет · предупреждений: {w}"),
        (e, 0) => format!("Ошибок: {e}"),
        (e, w) => format!("Ошибок: {e} · предупреждений: {w}"),
    },
    help_text: &[
        (
            "Поле",
            "Робочерт ходит по узлам сетки в восьми направлениях. Сначала он стоит в левом верхнем углу и смотрит вправо.",
        ),
        (
            "НАЧАЛО АЛГОРИТМА … КОНЕЦ АЛГОРИТМА",
            "Между ними пишется алгоритм. До НАЧАЛА могут стоять только процедуры.",
        ),
        ("ШАГ", "Робочерт делает шаг вперёд и оставляет линию."),
        ("ПРЫЖОК", "Робочерт делает шаг вперёд без линии."),
        (
            "ПОВОРОТ 45 / ПОВОРОТ 90",
            "Робочерт поворачивается на 45° или 90° по часовой стрелке.",
        ),
        (
            "ЦВЕТ=КРАСНЫЙ, ЦВЕТ+, ЦВЕТ-",
            "Цвет линий: один из 16 цветов, следующий или предыдущий. С ПРОЗРАЧНЫМ цветом ШАГ не оставляет линии.",
        ),
        (
            "УНИЧТОЖИТЬ / ВОССТАНОВИТЬ",
            "Робочерт исчезает с поля и появляется снова. Программа продолжается.",
        ),
        (
            "ЦИКЛ. ВЫПОЛНИТЬ N РАЗ … КОНЕЦ ЦИКЛА",
            "Повторяет команды N раз.",
        ),
        (
            "ЦИКЛ. ВЫПОЛНЯТЬ ПОКА [НЕ] условие … КОНЕЦ ЦИКЛА",
            "Повторяет команды, пока условие истинно.",
        ),
        (
            "УСЛОВИЕ. ЕСЛИ [НЕ] условие  ТОГДА … ИНАЧЕ … КОНЕЦ УСЛОВИЯ",
            "Выполняет команды после ТОГДА, если условие истинно, иначе — после ИНАЧЕ (ИНАЧЕ можно не писать).",
        ),
        ("КРАЙ", "Истинно, когда следующий шаг выведет за поле."),
        (
            "ЛИНИЯ",
            "Истинно, когда перед роботом уже есть линия (или край поля).",
        ),
        (
            "ПРОЦЕДУРА Имя … КОНЕЦ ПРОЦЕДУРЫ",
            "Описывает процедуру, до НАЧАЛА АЛГОРИТМА.",
        ),
        ("ВЫПОЛНИТЬ Имя", "Выполняет процедуру с этим именем."),
        ("* комментарий", "Строка, начинающаяся с *, не выполняется."),
        (
            "Ручной режим",
            "Робочерт двигается кнопками или стрелками; с «Записывать алгоритм» команды пишутся в редактор.",
        ),
        (
            "Проверка",
            "Программа проверяется во время набора: ошибки подчёркнуты красным, предупреждения — жёлтым. Список «Проблемы» показывает все ошибки; щелчок ведёт к строке, а «Исправить» заменяет слово с ошибкой.",
        ),
        (
            "Язык",
            "Ключевые слова можно писать по-русски, по-румынски или по-английски, большими или маленькими буквами.",
        ),
    ],
    about: "Робочерт — среда для обучения алгоритмам.",
    author: "Автор",
    website: "Сайт",
    email: "Почта",
    source: "Исходный код",
    shortcuts: "F5 — выполнить · F6 — по шагам · Esc — стоп · F7 — проверить · Ctrl+Shift+F — форматировать · Ctrl+S/O/N/W — файлы",
};

pub static EN: Strings = Strings {
    kw: &lang::EN,
    title: "Robocert",
    new: "New",
    open: "Open…",
    save: "Save",
    save_as: "Save as…",
    save_picture: "Save picture…",
    png_files: "PNG images",
    close_tab: "Close file",
    examples: "Examples",
    help: "Help",
    settings: "Settings",
    theme: "Theme",
    theme_system: "System",
    theme_light: "Light",
    theme_dark: "Dark",
    run: "Run",
    step_once: "Step",
    pause: "Pause",
    stop: "Stop",
    reset: "Clear field",
    check: "Check",
    format: "Format",
    manual: "Manual mode",
    manual_hint: "Move the robot:",
    record: "Record the algorithm",
    advanced: "Show advanced commands",
    color_names: [
        "black",
        "maroon",
        "green",
        "olive",
        "navy",
        "purple",
        "teal",
        "gray",
        "silver",
        "red",
        "lime",
        "yellow",
        "blue",
        "fuchsia",
        "aqua",
        "transparent",
    ],
    speed: "Speed",
    instant: "Instant",
    field: "Field",
    field_status: "Field",
    columns: "Columns",
    rows: "Rows",
    show_jumps: "Show jumps",
    show_grid: "Show grid",
    program: "Program",
    untitled: "New file",
    ready: "Ready",
    running: "Running…",
    paused: "Paused",
    finished: "Execution complete",
    stopped: "Execution stopped",
    no_errors: "The program has no errors",
    error_line: "Error on line",
    state_empty: "Empty",
    state_loaded: "Loaded",
    state_modified: "Modified",
    state_saved: "Saved",
    total_lines: "Lines total",
    current_line: "Current line",
    robot: "Robot",
    line_cond: "Line",
    border_cond: "Border",
    unsaved_title: "Unsaved changes",
    unsaved_text: "The file is not saved. Save the changes?",
    discard: "Don't save",
    cancel: "Cancel",
    file_error: "Could not open/save the file",
    rbc_files: "Robocert programs",
    problems: "Problems",
    no_problems: "No problems found",
    live_check: "Check the program while I type",
    did_you_mean: "Did you mean",
    fix: "Fix",
    line_short: "line",
    summary: |e, w| match (e, w) {
        (0, 0) => "The program has no errors".into(),
        (0, w) => format!("No errors · warnings: {w}"),
        (e, 0) => format!("Errors: {e}"),
        (e, w) => format!("Errors: {e} · warnings: {w}"),
    },
    help_text: &[
        (
            "Field",
            "Robochert moves on the nodes of a grid, in eight directions. It starts in the top-left corner, facing right.",
        ),
        (
            "ALGORITHM BEGIN … ALGORITHM END",
            "The algorithm is written between them. Only procedures can stand before BEGIN.",
        ),
        ("STEP", "Robochert moves one step forward and draws a line."),
        ("JUMP", "Robochert moves one step forward without a line."),
        (
            "ROTATE 45 / ROTATE 90",
            "Robochert turns 45° or 90° clockwise.",
        ),
        (
            "COLOR=RED, COLOR+, COLOR-",
            "The color of the lines: one of 16 colors, the next or the previous one. With TRANSPARENT, STEP draws nothing.",
        ),
        (
            "DESTROY / REBUILD",
            "Robochert disappears from the field and comes back. The program goes on.",
        ),
        (
            "CYCLE. EXECUTE N TIMES … END OF CYCLE",
            "Repeats the commands N times.",
        ),
        (
            "CYCLE. EXECUTE WHILE [NOT] condition … END OF CYCLE",
            "Repeats the commands while the condition is true.",
        ),
        (
            "CONDITION. IF [NOT] condition  THEN … ELSE … END OF CONDITION",
            "Runs the commands after THEN if the condition is true, otherwise those after ELSE (ELSE is optional).",
        ),
        ("BORDER", "True when the next step would leave the field."),
        (
            "LINE",
            "True when there is already a line (or the border) in front of the robot.",
        ),
        (
            "PROCEDURE Name … END OF PROCEDURE",
            "Defines a procedure, before ALGORITHM BEGIN.",
        ),
        ("EXECUTE Name", "Runs the procedure with the given name."),
        ("* comment", "A line that starts with * is ignored."),
        (
            "Manual mode",
            "Robochert moves with the buttons or the arrow keys; with \"Record the algorithm\" the commands are written into the editor.",
        ),
        (
            "Checking",
            "The program is checked while you type: errors are underlined in red, warnings in yellow. The \"Problems\" list shows every mistake; click one to jump to its line, and \"Fix\" replaces the misspelled word.",
        ),
        (
            "Language",
            "Keywords may be written in English, Romanian or Russian, in upper or lower case.",
        ),
    ],
    about: "Robocert — a learning environment for algorithms.",
    author: "Author",
    website: "Website",
    email: "Email",
    source: "Source",
    shortcuts: "F5 — run · F6 — step · Esc — stop · F7 — check · Ctrl+Shift+F — format · Ctrl+S/O/N/W — files",
};

#[cfg(test)]
mod tests {
    use super::*;

    /// Niciun text nu mai vorbește despre cangur.
    #[test]
    fn no_cangur_word_in_ui() {
        for l in Lang::ALL {
            let t = l.t();
            let mut all: Vec<&str> = vec![t.title, t.about, t.rbc_files];
            for (a, b) in t.help_text {
                all.push(a);
                all.push(b);
            }
            for s in all {
                let low = s.to_lowercase();
                assert!(
                    !low.contains("cangur") && !low.contains("кенгур") && !low.contains("kangaroo"),
                    "{s}"
                );
            }
        }
    }

    #[test]
    fn every_error_has_a_message() {
        use ErrorKind::*;
        let all = [
            UnknownCommand("X".into()),
            UnknownCondition("X".into()),
            ExpectedCondition,
            UnknownColor(String::new()),
            UnknownColor("X".into()),
            BadCount,
            BadAngle,
            BadProcedureName,
            MissingBegin,
            MissingEnd,
            DuplicateBegin,
            TextAfterEnd,
            CommandBeforeBegin,
            ProcedureWithoutEnd,
            StrayEndProcedure,
            EndProcedureInMain,
            ProcedureInMain,
            DuplicateProcedure("X".into()),
            UnknownProcedure("X".into()),
            StrayEndCycle,
            StrayEndCondition,
            StrayElse,
            UnclosedCycle,
            UnclosedCondition,
        ];
        for l in Lang::ALL {
            for e in &all {
                assert!(!l.t().compile_error(l, e).is_empty());
            }
        }
    }
}
