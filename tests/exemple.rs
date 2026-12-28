//! Exemplele din program (`examples/`) sunt cele originale din Robocert 1.10
//! (`tests/originale/`), formatate: aceleași rânduri, cu indentare. Doar
//! „Zigzag 2” e și corectat (vezi `fix_zigzag2`).
//!
//! După o schimbare a formatării, fișierele se refac cu:
//! `ROBOCERT_FORMAT_EXAMPLES=1 cargo test --test exemple`

use robocert::{lang, rbc};

const NAMES: [&str; 7] = [
    "mnogougolnik",
    "pokanekrai1",
    "spiral",
    "spiral2",
    "tsvetok",
    "zigzag",
    "zigzag2",
];

/// Pe câmpul 16 × 20 din titlul lui, originalul termină zigzagul în colțul din
/// stânga-jos, dar mai face un pas și iese din câmp. Aici pașii de după atingerea
/// marginii de jos se fac doar dacă robotul nu e la margine, iar ultimul ciclu, la
/// care originalul nu ajunge niciodată pe 16 × 20, lipsește (ar desena linii în plus).
fn fix_zigzag2(original: &str) -> String {
    let mut lines: Vec<&str> = original.split('\n').collect();
    let find = |lines: &[&str], from: usize, text: &str| {
        from + lines[from..].iter().position(|l| l.trim() == text).expect(text)
    };
    let extra = find(&lines, 0, "ЦИКЛ. ВЫПОЛНИТЬ 3 РАЗ");
    let end = find(&lines, extra, "КОНЕЦ АЛГОРИТМА");
    lines.drain(extra..end);
    // Condiția cuprinde tot restul ciclului exterior de după primul pas pe marginea de jos.
    let end_if = find(&lines, 0, "КОНЕЦ УСЛОВИЯ");
    let end_cycle = lines[..end_if].iter().rposition(|l| l.trim() == "КОНЕЦ ЦИКЛА").unwrap();
    lines.insert(end_cycle, "КОНЕЦ УСЛОВИЯ");
    let second = find(&lines, 0, "ИНАЧЕ");
    let inner = find(&lines, find(&lines, second, "ЦИКЛ. ВЫПОЛНЯТЬ ПОКА НЕ КРАЙ"), "КОНЕЦ ЦИКЛА");
    let step = find(&lines, inner, "ШАГ");
    lines.splice(step + 1..step + 1, ["УСЛОВИЕ. ЕСЛИ НЕ КРАЙ", "ТОГДА"]);
    lines.join("\n")
}

#[test]
fn examples_are_the_originals_formatted() {
    let root = env!("CARGO_MANIFEST_DIR");
    for name in NAMES {
        let original = rbc::read(&std::fs::read(format!("{root}/tests/originale/{name}.rbc")).unwrap());
        let source = if name == "zigzag2" { fix_zigzag2(&original) } else { original };
        let formatted = lang::format_program(&source);
        let path = format!("{root}/examples/{name}.rbc");
        if std::env::var_os("ROBOCERT_FORMAT_EXAMPLES").is_some() {
            std::fs::write(&path, lang::to_rbc(&formatted)).unwrap();
        }
        let shipped = rbc::read(&std::fs::read(&path).unwrap());
        assert_eq!(shipped, formatted, "{name}");
        // Formatarea schimbă doar spațiile de la începutul și sfârșitul rândurilor.
        let trimmed = |s: &str| s.lines().map(|l| l.trim().to_string()).collect::<Vec<_>>();
        assert_eq!(trimmed(&shipped), trimmed(&source), "{name}");
        assert_eq!(lang::format_program(&shipped), shipped, "{name}: formatat a doua oară");
    }
}
