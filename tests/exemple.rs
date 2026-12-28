//! Exemplele din program (`examples/`) sunt cele originale din Robocert 1.10
//! (`tests/originale/`), doar formatate: aceleași rânduri, cu indentare.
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

#[test]
fn examples_are_the_formatted_originals() {
    let root = env!("CARGO_MANIFEST_DIR");
    for name in NAMES {
        let original = rbc::read(&std::fs::read(format!("{root}/tests/originale/{name}.rbc")).unwrap());
        let formatted = lang::format_program(&original);
        let path = format!("{root}/examples/{name}.rbc");
        if std::env::var_os("ROBOCERT_FORMAT_EXAMPLES").is_some() {
            std::fs::write(&path, lang::to_rbc(&formatted)).unwrap();
        }
        let shipped = rbc::read(&std::fs::read(&path).unwrap());
        assert_eq!(shipped, formatted, "{name}");
        // Formatarea schimbă doar spațiile de la începutul și sfârșitul rândurilor.
        let trimmed = |s: &str| s.lines().map(|l| l.trim().to_string()).collect::<Vec<_>>();
        assert_eq!(trimmed(&shipped), trimmed(&original), "{name}");
        assert_eq!(lang::format_program(&shipped), shipped, "{name}: formatat a doua oară");
    }
}
