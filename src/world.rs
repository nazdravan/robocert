//! Câmpul Robocertului: o grilă de noduri pe care robotul merge în opt
//! direcții și lasă linii colorate.

use std::collections::HashMap;

/// Cele opt direcții, în sensul acelor de ceasornic (y crește în jos).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum Dir8 {
    E,
    SE,
    S,
    SW,
    W,
    NW,
    N,
    NE,
}

impl Dir8 {
    pub const ALL: [Dir8; 8] = [
        Dir8::E,
        Dir8::SE,
        Dir8::S,
        Dir8::SW,
        Dir8::W,
        Dir8::NW,
        Dir8::N,
        Dir8::NE,
    ];

    /// Rotire cu `steps45` × 45° în sensul acelor de ceasornic.
    pub fn turn(self, steps45: u8) -> Dir8 {
        Dir8::ALL[(self as usize + steps45 as usize) % 8]
    }

    pub fn delta(self) -> (i32, i32) {
        match self {
            Dir8::E => (1, 0),
            Dir8::SE => (1, 1),
            Dir8::S => (0, 1),
            Dir8::SW => (-1, 1),
            Dir8::W => (-1, 0),
            Dir8::NW => (-1, -1),
            Dir8::N => (0, -1),
            Dir8::NE => (1, -1),
        }
    }

    /// Unghiul în grade față de est, în sensul acelor de ceasornic.
    pub fn degrees(self) -> f32 {
        self as usize as f32 * 45.0
    }
}

/// Cele 16 culori ale originalului, în ordinea lui (contează la CULOARE+/-).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum Color {
    Black,
    Maroon,
    Green,
    Olive,
    Navy,
    Purple,
    Teal,
    Gray,
    Silver,
    Red,
    Lime,
    Yellow,
    Blue,
    Fuchsia,
    Aqua,
    Transparent,
}

impl Color {
    pub const ALL: [Color; 16] = [
        Color::Black,
        Color::Maroon,
        Color::Green,
        Color::Olive,
        Color::Navy,
        Color::Purple,
        Color::Teal,
        Color::Gray,
        Color::Silver,
        Color::Red,
        Color::Lime,
        Color::Yellow,
        Color::Blue,
        Color::Fuchsia,
        Color::Aqua,
        Color::Transparent,
    ];

    /// Culoarea VGA (ca `clMaroon`, `clOlive`… din Delphi); transparentul nu are.
    pub fn rgb(self) -> Option<[u8; 3]> {
        Some(match self {
            Color::Black => [0, 0, 0],
            Color::Maroon => [128, 0, 0],
            Color::Green => [0, 128, 0],
            Color::Olive => [128, 128, 0],
            Color::Navy => [0, 0, 128],
            Color::Purple => [128, 0, 128],
            Color::Teal => [0, 128, 128],
            Color::Gray => [128, 128, 128],
            Color::Silver => [192, 192, 192],
            Color::Red => [255, 0, 0],
            Color::Lime => [0, 255, 0],
            Color::Yellow => [255, 255, 0],
            Color::Blue => [0, 0, 255],
            Color::Fuchsia => [255, 0, 255],
            Color::Aqua => [0, 255, 255],
            Color::Transparent => return None,
        })
    }

    pub fn next(self) -> Color {
        Color::ALL[(self as usize + 1) % 16]
    }

    pub fn prev(self) -> Color {
        Color::ALL[(self as usize + 15) % 16]
    }
}

/// Acțiunile elementare ale robotului.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    /// Un pas înainte, cu linie în culoarea curentă.
    Step,
    /// Un pas înainte, fără linie.
    Jump,
    Rotate45,
    Rotate90,
    SetColor(Color),
    ColorUp,
    ColorDown,
    /// Robotul dispare (programul continuă).
    Destroy,
    /// Robotul reapare.
    Rebuild,
}

impl Action {
    /// Acțiunile care mută robotul dintr-un nod în altul.
    pub fn moves(self) -> bool {
        matches!(self, Action::Step | Action::Jump)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CondKind {
    /// Pasul următor ar ieși din câmp.
    Border,
    /// Segmentul din față e desenat (sau în față e marginea).
    Line,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Cond {
    pub negated: bool,
    pub kind: CondKind,
}

/// O linie desenată între două noduri vecine (`a <= b`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Segment {
    pub a: (i32, i32),
    pub b: (i32, i32),
    pub color: Color,
}

/// O acțiune executată (pentru animație).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Move {
    pub action: Action,
    pub from: (i32, i32),
    pub to: (i32, i32),
    pub dir_before: Dir8,
    pub dir_after: Dir8,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WorldError {
    /// Robotul ar ieși din câmp.
    OutOfField,
}

type Key = ((i32, i32), (i32, i32));

fn key(p: (i32, i32), q: (i32, i32)) -> Key {
    if p <= q { (p, q) } else { (q, p) }
}

#[derive(Clone, Debug)]
pub struct World {
    /// Numărul de celule pe orizontală / verticală (nodurile sunt 0..=width).
    pub width: i32,
    pub height: i32,
    pub pos: (i32, i32),
    pub dir: Dir8,
    pub color: Color,
    pub destroyed: bool,
    /// Liniile, în ordinea în care au fost desenate prima dată.
    pub segments: Vec<Segment>,
    index: HashMap<Key, usize>,
    /// Salturile, pentru a putea fi arătate punctat (fiecare segment o singură dată:
    /// un ciclu infinit cu SALT n-ar trebui să umple memoria).
    pub jumps: Vec<((i32, i32), (i32, i32))>,
    jump_set: std::collections::HashSet<Key>,
    pub step_count: usize,
}

impl World {
    pub fn new(width: i32, height: i32) -> World {
        World {
            width,
            height,
            pos: (0, 0),
            dir: Dir8::E,
            color: Color::Black,
            destroyed: false,
            segments: Vec::new(),
            index: HashMap::new(),
            jumps: Vec::new(),
            jump_set: std::collections::HashSet::new(),
            step_count: 0,
        }
    }

    pub fn inside(&self, (x, y): (i32, i32)) -> bool {
        (0..=self.width).contains(&x) && (0..=self.height).contains(&y)
    }

    pub fn ahead(&self) -> (i32, i32) {
        let (dx, dy) = self.dir.delta();
        (self.pos.0 + dx, self.pos.1 + dy)
    }

    pub fn is_drawn(&self, a: (i32, i32), b: (i32, i32)) -> bool {
        self.index.contains_key(&key(a, b))
    }

    pub fn check(&self, c: Cond) -> bool {
        let ahead = self.ahead();
        let v = match c.kind {
            CondKind::Border => !self.inside(ahead),
            CondKind::Line => !self.inside(ahead) || self.is_drawn(self.pos, ahead),
        };
        v != c.negated
    }

    pub fn apply(&mut self, a: Action) -> Result<Move, WorldError> {
        let from = self.pos;
        let dir_before = self.dir;
        match a {
            Action::Step | Action::Jump => {
                let to = self.ahead();
                if !self.inside(to) {
                    return Err(WorldError::OutOfField);
                }
                self.pos = to;
                if a == Action::Jump {
                    if self.jump_set.insert(key(from, to)) {
                        self.jumps.push((from, to));
                    }
                } else if self.color != Color::Transparent {
                    let k = key(from, to);
                    match self.index.get(&k) {
                        Some(&i) => self.segments[i].color = self.color,
                        None => {
                            self.index.insert(k, self.segments.len());
                            self.segments.push(Segment {
                                a: k.0,
                                b: k.1,
                                color: self.color,
                            });
                        }
                    }
                }
            }
            Action::Rotate45 => self.dir = self.dir.turn(1),
            Action::Rotate90 => self.dir = self.dir.turn(2),
            Action::SetColor(c) => self.color = c,
            Action::ColorUp => self.color = self.color.next(),
            Action::ColorDown => self.color = self.color.prev(),
            Action::Destroy => self.destroyed = true,
            Action::Rebuild => self.destroyed = false,
        }
        self.step_count += 1;
        Ok(Move {
            action: a,
            from,
            to: self.pos,
            dir_before,
            dir_after: self.dir,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const BORDER: Cond = Cond { negated: false, kind: CondKind::Border };
    const LINE: Cond = Cond { negated: false, kind: CondKind::Line };

    #[test]
    fn starts_top_left_facing_east() {
        let w = World::new(16, 20);
        assert_eq!((w.pos, w.dir, w.color), ((0, 0), Dir8::E, Color::Black));
        assert!(!w.destroyed);
    }

    #[test]
    fn rotate45_is_clockwise() {
        assert_eq!(Dir8::E.turn(1), Dir8::SE);
        assert_eq!(Dir8::N.turn(2), Dir8::E);
        assert_eq!(Dir8::NE.turn(7), Dir8::N);
        assert_eq!(Dir8::SE.delta(), (1, 1));
    }

    #[test]
    fn diagonal_step_draws_segment() {
        let mut w = World::new(16, 20);
        w.apply(Action::Rotate45).unwrap();
        w.apply(Action::Step).unwrap();
        assert_eq!(w.pos, (1, 1));
        assert!(w.is_drawn((0, 0), (1, 1)));
        assert!(w.is_drawn((1, 1), (0, 0)));
    }

    #[test]
    fn border_means_next_node_outside() {
        let mut w = World::new(16, 20);
        assert!(!w.check(BORDER));
        w.apply(Action::Rotate90).unwrap();
        w.apply(Action::Rotate90).unwrap();
        assert!(w.check(BORDER));
        assert!(!w.check(Cond { negated: true, kind: CondKind::Border }));
    }

    #[test]
    fn line_means_segment_ahead_drawn_or_border() {
        let mut w = World::new(16, 20);
        w.apply(Action::Rotate90).unwrap(); // spre sud
        w.apply(Action::Step).unwrap();
        assert!(!w.check(LINE));
        w.apply(Action::Rotate90).unwrap();
        w.apply(Action::Rotate90).unwrap(); // spre nord, linia e în față
        assert!(w.check(LINE));
        w.apply(Action::Rotate90).unwrap(); // spre est, gol
        assert!(!w.check(LINE));
        w.apply(Action::Rotate90).unwrap();
        w.apply(Action::Rotate90).unwrap(); // spre vest: marginea
        assert!(w.check(LINE));
    }

    #[test]
    fn transparent_step_draws_nothing() {
        let mut w = World::new(16, 20);
        w.apply(Action::SetColor(Color::Transparent)).unwrap();
        w.apply(Action::Step).unwrap();
        assert!(w.segments.is_empty());
        assert_eq!(w.pos, (1, 0));
    }

    #[test]
    fn redraw_recolors_without_duplicate() {
        let mut w = World::new(16, 20);
        w.apply(Action::SetColor(Color::Red)).unwrap();
        w.apply(Action::Step).unwrap();
        w.apply(Action::Rotate90).unwrap();
        w.apply(Action::Rotate90).unwrap();
        w.apply(Action::SetColor(Color::Blue)).unwrap();
        w.apply(Action::Step).unwrap();
        assert_eq!(w.segments.len(), 1);
        assert_eq!(w.segments[0].color, Color::Blue);
        assert_eq!((w.segments[0].a, w.segments[0].b), ((0, 0), (1, 0)));
    }

    #[test]
    fn out_of_field_is_error_and_robot_stays() {
        let mut w = World::new(16, 20);
        w.apply(Action::Rotate90).unwrap();
        w.apply(Action::Rotate90).unwrap();
        assert_eq!(w.apply(Action::Step), Err(WorldError::OutOfField));
        assert_eq!(w.apply(Action::Jump), Err(WorldError::OutOfField));
        assert_eq!(w.pos, (0, 0));
        assert!(w.segments.is_empty());
    }

    #[test]
    fn destroyed_robot_still_moves_and_draws() {
        let mut w = World::new(16, 20);
        w.apply(Action::Destroy).unwrap();
        assert!(w.destroyed);
        w.apply(Action::Step).unwrap();
        assert_eq!(w.segments.len(), 1);
        w.apply(Action::Destroy).unwrap();
        assert!(w.destroyed);
        w.apply(Action::Rebuild).unwrap();
        assert!(!w.destroyed);
    }

    #[test]
    fn color_up_wraps() {
        assert_eq!(Color::Transparent.next(), Color::Black);
        assert_eq!(Color::Black.prev(), Color::Transparent);
        assert_eq!(Color::Black.next(), Color::Maroon);
        let mut w = World::new(2, 2);
        w.apply(Action::ColorDown).unwrap();
        assert_eq!(w.color, Color::Transparent);
        w.apply(Action::ColorUp).unwrap();
        assert_eq!(w.color, Color::Black);
    }

    #[test]
    fn vga_palette() {
        assert_eq!(Color::ALL.len(), 16);
        assert_eq!(Color::Maroon.rgb(), Some([128, 0, 0]));
        assert_eq!(Color::Silver.rgb(), Some([192, 192, 192]));
        assert_eq!(Color::Lime.rgb(), Some([0, 255, 0]));
        assert_eq!(Color::Transparent.rgb(), None);
    }

    #[test]
    fn jump_draws_nothing_and_is_remembered() {
        let mut w = World::new(16, 20);
        let m = w.apply(Action::Jump).unwrap();
        assert_eq!((m.from, m.to), ((0, 0), (1, 0)));
        assert!(w.segments.is_empty());
        assert_eq!(w.jumps, vec![((0, 0), (1, 0))]);
    }
}
