//! Nucleul Robocertului: câmpul, limbajul, execuția și fișierele `.rbc`.
//! Interfața (`main.rs`, `app.rs`) îl folosește ca bibliotecă.

pub mod world;
pub mod rbc;
pub mod check;
pub mod lang;
pub mod picture;
pub mod vm;

/// Exemplele din Robocert 1.10 (`.rbc`, RTF), formatate, în ordinea din meniu.
pub const EXAMPLES: &[(&str, &[u8])] = &[
    ("Zigzag", include_bytes!("../examples/zigzag.rbc")),
    ("Zigzag 2", include_bytes!("../examples/zigzag2.rbc")),
    ("Spirala", include_bytes!("../examples/spiral.rbc")),
    ("Spirala 2", include_bytes!("../examples/spiral2.rbc")),
    ("Poligon", include_bytes!("../examples/mnogougolnik.rbc")),
    ("Floare", include_bytes!("../examples/tsvetok.rbc")),
    ("Până la margine", include_bytes!("../examples/pokanekrai1.rbc")),
];
