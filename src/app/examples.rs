//! Exemplele din meniu, în limba interfeței.
//!
//! Fișierele din `examples/` sunt cele originale, în rusă, formatate
//! (iar „Zigzag 2”, corectat; vezi `tests/exemple.rs`): în rusă se deschid așa cum sunt, iar pentru română
//! și engleză se traduc la deschidere cuvintele-cheie, titlul din comentariu și
//! numele procedurii.

use crate::i18n::Lang;
use crate::{EXAMPLES, lang, rbc};

/// Numele exemplului în meniu și în tab.
pub fn name(i: usize, l: Lang) -> &'static str {
    const RU: [&str; EXAMPLES.len()] = [
        "Зигзаг",
        "Зигзаг 2",
        "Спираль",
        "Спираль 2",
        "Многоугольник",
        "Цветок",
        "До края",
    ];
    const EN: [&str; EXAMPLES.len()] = [
        "Zigzag",
        "Zigzag 2",
        "Spiral",
        "Spiral 2",
        "Polygon",
        "Flower",
        "To the border",
    ];
    match l {
        Lang::Ro => EXAMPLES[i].0,
        Lang::Ru => RU[i],
        Lang::En => EN[i],
    }
}

/// Programul exemplului.
pub fn code(i: usize, l: Lang) -> String {
    let src = rbc::read(EXAMPLES[i].1);
    let title = name(i, l).to_uppercase();
    let (kw, title, field) = match l {
        Lang::Ru => return src,
        Lang::Ro => (&lang::RO, format!("Programul „{title}”"), "câmp 16x20"),
        Lang::En => (&lang::EN, format!("The \"{title}\" program"), "field 16x20"),
    };
    let ru_title = format!("Программа \"{}\"", name(i, Lang::Ru).to_uppercase());
    lang::translate(&src, kw)
        .replace(&ru_title, &title)
        .replace("поле 16х20", field)
        .replace("п9994", "p9994")
        .replace("П9994", "p9994")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn examples_are_fully_translated() {
        for (i, (_, bytes)) in EXAMPLES.iter().enumerate() {
            assert_eq!(code(i, Lang::Ru), rbc::read(bytes));
            for l in [Lang::Ro, Lang::En] {
                let src = code(i, l);
                assert!(
                    !src.chars().any(|c| ('\u{400}'..='\u{4FF}').contains(&c)),
                    "{}: au rămas cuvinte netraduse:\n{src}",
                    name(i, l)
                );
                assert!(lang::compile(&src).is_ok(), "{}", name(i, l));
                assert_eq!(lang::format_program(&src), src, "{}", name(i, l));
                // Salvat și citit înapoi, programul e același.
                assert_eq!(rbc::read(&lang::to_rbc(&src)), src, "{}", name(i, l));
            }
        }
    }
}
