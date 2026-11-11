//! Ajutoare pentru analizor: avertismentele și sugestiile pentru cuvinte greșite.

use std::ops::Range;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum WarningKind {
    UnusedProcedure(String),
    /// Ciclu „cît timp” fără nicio mișcare în corp: poate rula la nesfârșit.
    LoopWithoutMovement,
    /// Procedura se apelează pe ea însăși fără nicio condiție.
    EndlessRecursion(String),
    EmptyProgram,
    /// Un ciclu se închide în interiorul unei condiții (sau invers), ca în
    /// `zigzag2.rbc`: programul rulează ca în Robocert 1.10, dar e greu de urmărit.
    CycleClosedInsideCondition,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Warning {
    pub line: usize,
    pub span: Range<usize>,
    pub kind: WarningKind,
}

/// Cuvinte pe care elevii le scriu des în loc de comenzi.
const SYNONYMS: &[(&str, &str)] = &[
    ("SARI", "SALT"),
    ("SARE", "SALT"),
    ("SARITURA", "SALT"),
    ("ROTESTE", "ROTIRE"),
    ("INTOARCE", "ROTIRE"),
    ("MERGI", "PAS"),
    ("MERGE", "PAS"),
    ("PASESTE", "PAS"),
    ("REPETA", "CICLU"),
    ("DACA", "CONDITIA"),
    ("ЕСЛИ", "УСЛОВИЕ"),
    ("ПОВТОРИ", "ЦИКЛ"),
];

/// Distanța de editare în care și două litere vecine inversate („SLAT”) costă 1.
fn distance(a: &[char], b: &[char]) -> usize {
    let (n, m) = (a.len(), b.len());
    let mut d = vec![vec![0usize; m + 1]; n + 1];
    for (i, row) in d.iter_mut().enumerate() {
        row[0] = i;
    }
    for (j, cell) in d[0].iter_mut().enumerate() {
        *cell = j;
    }
    for i in 1..=n {
        for j in 1..=m {
            let cost = usize::from(a[i - 1] != b[j - 1]);
            let mut v = (d[i - 1][j] + 1).min(d[i][j - 1] + 1).min(d[i - 1][j - 1] + cost);
            if i > 1 && j > 1 && a[i - 1] == b[j - 2] && a[i - 2] == b[j - 1] {
                v = v.min(d[i - 2][j - 2] + 1);
            }
            d[i][j] = v;
        }
    }
    d[n][m]
}

/// Scrie sugestia cu aceleași litere (mici / mari) ca originalul.
fn match_case(original: &str, word: &str) -> String {
    let mut chars = original.chars().filter(|c| c.is_alphabetic());
    let first_upper = chars.next().is_some_and(char::is_uppercase);
    let rest_lower = chars.all(|c| !c.is_uppercase());
    match (first_upper, rest_lower) {
        (false, _) => word.to_lowercase(),
        (true, true) => {
            let lower = word.to_lowercase();
            let mut c = lower.chars();
            c.next()
                .map_or(String::new(), |f| f.to_uppercase().chain(c).collect())
        }
        (true, false) => word.to_string(),
    }
}

/// Cel mai apropiat cuvânt din listă de un cuvânt scris greșit.
pub fn suggest(normalized: &str, original: &str, candidates: &[&str]) -> Option<String> {
    if let Some((_, to)) = SYNONYMS.iter().find(|(from, _)| *from == normalized)
        && candidates.contains(to)
    {
        return Some(match_case(original, to));
    }
    let w: Vec<char> = normalized.chars().collect();
    let max = match w.len() {
        0..=4 => 1,
        5..=8 => 2,
        _ => 3,
    };
    candidates
        .iter()
        .map(|c| (distance(&w, &c.chars().collect::<Vec<_>>()), *c))
        .filter(|&(d, _)| d > 0 && d <= max)
        .min_by_key(|&(d, _)| d)
        .map(|(_, c)| match_case(original, c))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn suggests_close_words_in_same_case() {
        let c = ["SALT", "PAS", "ROTIRE"];
        assert_eq!(suggest("SLAT", "slat", &c).as_deref(), Some("salt"));
        assert_eq!(suggest("ROTRE", "Rotre", &c).as_deref(), Some("Rotire"));
        assert_eq!(suggest("SARI", "SARI", &c).as_deref(), Some("SALT"));
        assert_eq!(suggest("ZZZZZZ", "zzzzzz", &c), None);
    }
}
