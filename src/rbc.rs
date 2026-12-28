//! Fișierele `.rbc` ale Robocertului: RTF în cp1251, ca în Robocert 1.10.
//!
//! Citirea păstrează doar textul (un rând pe paragraf); scrierea produce un
//! RTF pe care îl deschide și programul vechi, cu comenzile colorate.

use encoding_rs::Encoding;

/// Citește un `.rbc`: RTF (ca în original) sau text simplu (UTF-8 sau cp1251).
/// Rândurile se unesc cu `\n`, fără rândurile goale de la sfârșit.
pub fn read(bytes: &[u8]) -> String {
    let start = bytes
        .iter()
        .position(|b| !b.is_ascii_whitespace())
        .unwrap_or(bytes.len());
    let text = if bytes[start..].starts_with(b"{\\rtf") {
        read_rtf(&bytes[start..])
    } else {
        let b = bytes.strip_prefix(b"\xEF\xBB\xBF").unwrap_or(bytes);
        match std::str::from_utf8(b) {
            Ok(s) => s.to_string(),
            Err(_) => encoding_rs::WINDOWS_1251.decode(b).0.into_owned(),
        }
        .replace("\r\n", "\n")
        .replace('\r', "\n")
    };
    let mut lines: Vec<&str> = text.split('\n').collect();
    while lines.last().is_some_and(|l| l.trim().is_empty()) {
        lines.pop();
    }
    lines.join("\n")
}

/// Grupurile al căror conținut nu e text.
const SKIPPED: &[&str] = &[
    "fonttbl", "colortbl", "stylesheet", "info", "pict", "object", "header", "footer",
    "headerl", "headerr", "footerl", "footerr", "listtable", "listoverridetable",
    "rsidtbl", "generator", "themedata", "colorschememapping", "latentstyles",
];

#[derive(Clone, Copy)]
struct State {
    skip: bool,
    /// Câte caractere de rezervă urmează după `\uN`.
    uc: usize,
}

fn read_rtf(b: &[u8]) -> String {
    let mut out = String::new();
    let mut enc: &'static Encoding = encoding_rs::WINDOWS_1251;
    let mut stack: Vec<State> = Vec::new();
    let mut st = State { skip: false, uc: 1 };
    // Caractere de sărit după un `\uN`.
    let mut pending_skip = 0usize;
    // Pentru caracterele care nu înlocuiesc un `\uN` (paragraf, `\u` însuși).
    let mut none = 0usize;
    // Primul element dintr-un grup nou (pentru `\*` și destinații).
    let mut group_start = false;
    let mut i = 0;
    let push = |out: &mut String, st: &State, pending: &mut usize, c: char| {
        if *pending > 0 {
            *pending -= 1;
        } else if !st.skip {
            out.push(c);
        }
    };
    while i < b.len() {
        let c = b[i];
        match c {
            b'{' => {
                stack.push(st);
                group_start = true;
                pending_skip = 0;
                i += 1;
                continue;
            }
            b'}' => {
                st = stack.pop().unwrap_or(st);
                group_start = false;
                pending_skip = 0;
                i += 1;
                continue;
            }
            b'\\' => {
                i += 1;
                let Some(&n) = b.get(i) else { break };
                if n.is_ascii_alphabetic() {
                    let ws = i;
                    while i < b.len() && b[i].is_ascii_alphabetic() {
                        i += 1;
                    }
                    let word = std::str::from_utf8(&b[ws..i]).unwrap_or("");
                    let ns = i;
                    if i < b.len() && b[i] == b'-' {
                        i += 1;
                    }
                    while i < b.len() && b[i].is_ascii_digit() {
                        i += 1;
                    }
                    let param: Option<i64> = std::str::from_utf8(&b[ns..i])
                        .ok()
                        .and_then(|s| s.parse().ok());
                    if i < b.len() && b[i] == b' ' {
                        i += 1;
                    }
                    if group_start && SKIPPED.contains(&word) {
                        st.skip = true;
                    }
                    group_start = false;
                    match word {
                        "par" | "line" => push(&mut out, &st, &mut none, '\n'),
                        "tab" => push(&mut out, &st, &mut pending_skip, '\t'),
                        "emdash" => push(&mut out, &st, &mut pending_skip, '—'),
                        "endash" => push(&mut out, &st, &mut pending_skip, '–'),
                        "lquote" => push(&mut out, &st, &mut pending_skip, '‘'),
                        "rquote" => push(&mut out, &st, &mut pending_skip, '’'),
                        "ldblquote" => push(&mut out, &st, &mut pending_skip, '“'),
                        "rdblquote" => push(&mut out, &st, &mut pending_skip, '”'),
                        "bullet" => push(&mut out, &st, &mut pending_skip, '•'),
                        "uc" => st.uc = param.unwrap_or(1).max(0) as usize,
                        "u" => {
                            let v = param.unwrap_or(0);
                            let v = if v < 0 { v + 65536 } else { v } as u32;
                            if let Some(ch) = char::from_u32(v) {
                                push(&mut out, &st, &mut none, ch);
                            }
                            pending_skip = st.uc;
                        }
                        "ansicpg" => {
                            let label = format!("windows-{}", param.unwrap_or(1251));
                            if let Some(e) = Encoding::for_label(label.as_bytes()) {
                                enc = e;
                            }
                        }
                        _ => {}
                    }
                    continue;
                }
                i += 1;
                match n {
                    b'\'' => {
                        let hex = b.get(i..i + 2).and_then(|h| std::str::from_utf8(h).ok());
                        if let Some(v) = hex.and_then(|h| u8::from_str_radix(h, 16).ok()) {
                            i += 2;
                            let one = [v];
                            let (s, _) = enc.decode_without_bom_handling(&one);
                            for ch in s.chars() {
                                push(&mut out, &st, &mut pending_skip, ch);
                            }
                        }
                    }
                    b'*' => {
                        if group_start {
                            st.skip = true;
                        }
                    }
                    b'~' => push(&mut out, &st, &mut pending_skip, ' '),
                    b'_' => push(&mut out, &st, &mut pending_skip, '-'),
                    b'-' => {}
                    b'\r' | b'\n' => push(&mut out, &st, &mut none, '\n'),
                    other => push(&mut out, &st, &mut pending_skip, other as char),
                }
                group_start = false;
                continue;
            }
            b'\r' | b'\n' | 0 => {
                i += 1;
                continue;
            }
            _ => {}
        }
        group_start = false;
        // Text obișnuit: ASCII ca atare, restul după codarea fișierului.
        let one = [c];
        let (s, _) = enc.decode_without_bom_handling(&one);
        for ch in s.chars() {
            push(&mut out, &st, &mut pending_skip, ch);
        }
        i += 1;
    }
    out
}

/// Culorile din tabelul RTF (`\cf1`…`\cf9`), pe categorii de rânduri, ca în exemplele originale.
const COLOR_TABLE: &str = "{\\colortbl ;\\red128\\green128\\blue128;\\red0\\green0\\blue255;\\red0\\green0\\blue128;\\red0\\green128\\blue0;\\red0\\green128\\blue128;\\red128\\green0\\blue0;\\red128\\green0\\blue128;\\red255\\green0\\blue255;\\red0\\green0\\blue0;}";

/// Scrie programul ca `.rbc`, cu fiecare rând colorat după `color_of` (indice în `COLOR_TABLE`).
pub fn write_with(src: &str, color_of: impl Fn(&str) -> u8) -> Vec<u8> {
    let mut out = String::from(
        "{\\rtf1\\ansi\\ansicpg1251\\deff0\\deflang1049{\\fonttbl{\\f0\\fnil\\fcharset204{\\*\\fname Times New Roman;}Times New Roman CYR;}}\r\n",
    );
    out.push_str(COLOR_TABLE);
    out.push_str("\r\n\\viewkind4\\uc1\\pard\\lang1049\\f0\\fs24 ");
    let lines: Vec<&str> = src.split('\n').map(|l| l.trim_end_matches('\r')).collect();
    for (n, line) in lines.iter().enumerate() {
        if n > 0 {
            out.push_str("\r\n\\par ");
        }
        out.push_str(&format!("\\cf{} ", color_of(line)));
        for ch in line.chars() {
            match ch {
                '\\' | '{' | '}' => {
                    out.push('\\');
                    out.push(ch);
                }
                ' '..='~' => out.push(ch),
                '\t' => out.push_str("\\tab "),
                _ => {
                    let mut buf = [0u8; 4];
                    let (bytes, _, unmappable) =
                        encoding_rs::WINDOWS_1251.encode(ch.encode_utf8(&mut buf));
                    if !unmappable && bytes.len() == 1 {
                        out.push_str(&format!("\\'{:02x}", bytes[0]));
                    } else if (ch as u32) <= 0xFFFF {
                        let v = ch as u32 as i32;
                        let v = if v > 32767 { v - 65536 } else { v };
                        out.push_str(&format!("\\u{v}?"));
                    } else {
                        out.push('?');
                    }
                }
            }
        }
    }
    out.push_str("\r\n\\par }\r\n");
    out.into_bytes()
}

/// Scrie programul ca `.rbc`, cu toate rândurile în culoarea comenzilor simple.
pub fn write(src: &str) -> Vec<u8> {
    write_with(src, |_| 3)
}

#[cfg(test)]
mod tests {
    use super::*;

    const ALL_EXAMPLES: [&[u8]; 7] = [
        include_bytes!("../tests/originale/mnogougolnik.rbc"),
        include_bytes!("../tests/originale/pokanekrai1.rbc"),
        include_bytes!("../tests/originale/spiral.rbc"),
        include_bytes!("../tests/originale/spiral2.rbc"),
        include_bytes!("../tests/originale/tsvetok.rbc"),
        include_bytes!("../tests/originale/zigzag.rbc"),
        include_bytes!("../tests/originale/zigzag2.rbc"),
    ];

    fn nonempty(t: &str) -> Vec<&str> {
        t.lines().map(str::trim).filter(|l| !l.is_empty()).collect()
    }

    #[test]
    fn reads_original_examples() {
        let t = read(include_bytes!("../tests/originale/spiral.rbc"));
        let l = nonempty(&t);
        assert_eq!(l[0], "* Программа \"СПИРАЛЬ\"");
        assert_eq!(l[1], "НАЧАЛО АЛГОРИТМА");
        assert_eq!(l[2], "ЦИКЛ. ВЫПОЛНИТЬ 3 РАЗ");
        assert_eq!(*l.last().unwrap(), "КОНЕЦ АЛГОРИТМА");
        let z = read(include_bytes!("../tests/originale/zigzag.rbc"));
        assert_eq!(nonempty(&z)[0], "* Программа \"ЗИГЗАГ\" (поле 16х20)");
    }

    #[test]
    fn pard_is_not_a_paragraph() {
        let t = read(include_bytes!("../tests/originale/mnogougolnik.rbc"));
        assert!(!t.contains("dЦИКЛ"), "{t}");
        assert!(t.lines().any(|l| l == "ЦИКЛ. ВЫПОЛНИТЬ 8 РАЗ"));
    }

    #[test]
    fn round_trip_examples() {
        for f in ALL_EXAMPLES {
            let t = read(f);
            assert_eq!(read(&write(&t)), t);
        }
    }

    #[test]
    fn romanian_diacritics_survive() {
        let s = "ÎNCEPUT DE ALGORITM\nCULOARE=ROȘU\nSFÎRȘIT DE ALGORITM";
        assert_eq!(read(&write(s)), s);
    }

    #[test]
    fn written_file_is_cp1251_rtf() {
        let b = write("ШАГ");
        assert!(b.starts_with(b"{\\rtf1\\ansi\\ansicpg1251"));
        assert!(b.windows(4).any(|w| w == b"\\'d8"));
        assert!(b.is_ascii());
    }

    #[test]
    fn special_characters_are_escaped() {
        let s = "* {acolade} și \\ bară";
        assert_eq!(read(&write(s)), s);
    }

    #[test]
    fn plain_text_fallback() {
        assert_eq!(read("ШАГ\r\nПРЫЖОК".as_bytes()), "ШАГ\nПРЫЖОК");
        assert_eq!(read(&encoding_rs::WINDOWS_1251.encode("ШАГ").0), "ШАГ");
        assert_eq!(read(b"\xEF\xBB\xBFPAS"), "PAS");
        assert_eq!(read(b""), "");
    }

    #[test]
    fn word_split_by_color_tags() {
        assert_eq!(
            read(br"{\rtf1\ansi\ansicpg1251 \cf5\'d8\cf4\'c0\'c3\par}"),
            "ШАГ"
        );
    }

    #[test]
    fn unicode_escapes_skip_fallback() {
        assert_eq!(read(br"{\rtf1\ansi\uc1 ROTIRE \u536?i\par}"), "ROTIRE Ș\u{0}i".replace('\u{0}', ""));
        assert_eq!(read(br"{\rtf1\ansi\uc2 a\u351\'3f\'3fb}"), "aşb");
        assert_eq!(read(br"{\rtf1\ansi x\u-3972?y}"), "x\u{F07C}y");
    }

    #[test]
    fn skips_destination_groups() {
        assert_eq!(
            read(br"{\rtf1{\fonttbl{\f0 Arial;}}{\*\generator Msftedit;}{\info{\title T}}PAS\par SALT}"),
            "PAS\nSALT"
        );
    }
}
