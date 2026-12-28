//! Desenul câmpului: grila, liniile colorate, salturile și robotul.

use egui::{
    Align2, Color32, FontId, Pos2, Rect, Sense, Shape, Stroke, Ui, emath::Rot2, pos2, vec2,
};

use super::{Pal, RobocertApp, ease, field_layout, sprite_size};
use crate::world::{Action, Color, World};

/// Durata animației de dispariție / reapariție (secunde).
pub const DESTROY_SECS: f64 = 0.4;

/// Culoarea unei linii pe ecran; negrul devine deschis pe tema întunecată.
pub fn ink(c: Color, pal: &Pal) -> Color32 {
    match c.rgb() {
        Some([0, 0, 0]) => pal.ink,
        Some([r, g, b]) => Color32::from_rgb(r, g, b),
        None => Color32::TRANSPARENT,
    }
}

impl RobocertApp {
    pub(super) fn field(&self, ui: &mut Ui) {
        let pal = Pal::new(ui.visuals().dark_mode);
        let (resp, painter) = ui.allocate_painter(ui.available_size(), Sense::hover());
        let area = resp.rect;
        let w = &self.world;
        let (cols, rows) = (w.width as f32, w.height as f32);
        let (origin, cell) = field_layout(area, cols, rows);
        let size = vec2(cell * cols, cell * rows);
        let node = |(x, y): (i32, i32)| origin + vec2(x as f32 * cell, y as f32 * cell);
        let field_rect = Rect::from_min_size(origin, size);

        paint_grid(&painter, w, origin, cell, field_rect, &pal, self.s.show_grid);

        // Coordonatele pe margini, din 5 în 5.
        let label_font = FontId::proportional(10.5);
        let step = if cell < 14.0 { 10 } else { 5 };
        for i in (0..=w.width).step_by(step) {
            painter.text(
                node((i, 0)) - vec2(0.0, 22.0),
                Align2::CENTER_CENTER,
                i.to_string(),
                label_font.clone(),
                pal.muted,
            );
        }
        for j in (0..=w.height).step_by(step) {
            painter.text(
                node((0, j)) - vec2(22.0, 0.0),
                Align2::CENTER_CENTER,
                j.to_string(),
                label_font.clone(),
                pal.muted,
            );
        }

        let progress = self.anim.as_ref().map(|a| {
            let now = ui.input(|i| i.time);
            ((now - a.start) / a.dur).clamp(0.0, 1.0) as f32
        });

        if self.s.show_jumps {
            let stroke = Stroke::new(1.5, pal.muted.gamma_multiply(0.7));
            for &(a, b) in &w.jumps {
                painter.extend(Shape::dashed_line(&[node(a), node(b)], stroke, 4.0, 4.0));
            }
        }

        let thick = (cell * 0.14).clamp(2.0, 6.0);
        let partial = match (&self.anim, progress) {
            (Some(a), Some(p)) if a.mv.action == Action::Step && a.new_line => Some((a.mv, p)),
            _ => None,
        };
        let n = w.segments.len() - usize::from(partial.is_some());
        for s in &w.segments[..n] {
            let c = ink(s.color, &pal);
            painter.line_segment([node(s.a), node(s.b)], Stroke::new(thick, c));
            painter.circle_filled(node(s.a), thick / 2.0, c);
            painter.circle_filled(node(s.b), thick / 2.0, c);
        }
        if let (Some((mv, p)), Some(last)) = (partial, w.segments.last()) {
            let c = ink(last.color, &pal);
            let a = node(mv.from);
            let b = a + (node(mv.to) - a) * ease(p);
            painter.line_segment([a, b], Stroke::new(thick, c));
            painter.circle_filled(a, thick / 2.0, c);
            painter.circle_filled(b, thick / 2.0, c);
        }

        // Robotul: poziția, unghiul și cât de vizibil e (animat).
        let (pos, angle, visible) = match (&self.anim, progress) {
            (Some(a), Some(p)) => {
                let e = ease(p);
                let from = node(a.mv.from);
                let to = node(a.mv.to);
                let pos = from + (to - from) * e;
                let before = a.mv.dir_before.degrees();
                let mut after = a.mv.dir_after.degrees();
                if after - before > 180.0 {
                    after -= 360.0;
                } else if before - after > 180.0 {
                    after += 360.0;
                }
                let angle = before + (after - before) * e;
                let visible = match a.mv.action {
                    Action::Destroy if !a.was_destroyed => 1.0 - e,
                    Action::Rebuild if a.was_destroyed => e,
                    _ if w.destroyed => 0.0,
                    _ => 1.0,
                };
                (pos, angle, visible)
            }
            _ => (
                node(w.pos),
                w.dir.degrees(),
                if w.destroyed { 0.0 } else { 1.0 },
            ),
        };
        // Un semn mic rămâne în nod și când robotul e distrus.
        painter.circle_stroke(node(w.pos), (thick * 1.6).max(4.0), Stroke::new(1.5, pal.accent));
        if visible > 0.0 {
            let flame = match (&self.anim, progress) {
                (Some(a), Some(p)) if a.mv.from != a.mv.to => flame_flicker(p as f64 * a.dur),
                _ => 1.0,
            };
            let look = RobotLook {
                angle,
                size: sprite_size(cell),
                visible,
                pen: ink(w.color, &pal),
                crashed: self.crashed,
                flame,
            };
            paint_robot(&painter, pos, &look, &pal);
        }
    }
}

fn paint_grid(
    painter: &egui::Painter,
    w: &World,
    origin: Pos2,
    cell: f32,
    field_rect: Rect,
    pal: &Pal,
    show_grid: bool,
) {
    painter.rect_filled(field_rect.expand(18.0), 16.0, pal.field_bg);
    if show_grid {
        let stroke = Stroke::new(1.0, pal.grid);
        for i in 1..w.width {
            let x = origin.x + i as f32 * cell;
            painter.line_segment(
                [pos2(x, field_rect.top()), pos2(x, field_rect.bottom())],
                stroke,
            );
        }
        for j in 1..w.height {
            let y = origin.y + j as f32 * cell;
            painter.line_segment(
                [pos2(field_rect.left(), y), pos2(field_rect.right(), y)],
                stroke,
            );
        }
    }
    painter.rect_stroke(
        field_rect,
        2.0,
        Stroke::new(2.0, pal.border),
        egui::StrokeKind::Middle,
    );
}

/// Cum arată robotul într-un cadru.
pub struct RobotLook {
    /// Unghiul în grade, ca `Dir8::degrees` (0 = spre dreapta).
    pub angle: f32,
    /// Latura desenului, în puncte.
    pub size: f32,
    /// 0 = dispărut, 1 = întreg.
    pub visible: f32,
    /// Culoarea creionului (becul de pe spate).
    pub pen: Color32,
    /// A ieșit din câmp: roșu, cu ochii în X și motoarele stinse.
    pub crashed: bool,
    /// Lungimea flăcărilor; 1 = robotul stă pe loc.
    pub flame: f32,
}

/// Lungimea flăcărilor după `t` secunde de mers: mai lungi și pâlpâind.
pub fn flame_flicker(t: f64) -> f32 {
    let t = t as f32;
    1.2 + 0.12 * (t * 41.0).sin() + 0.08 * (t * 67.0).sin()
}

fn same_point(a: (f32, f32), b: (f32, f32)) -> bool {
    (a.0 - b.0).abs() + (a.1 - b.1).abs() < 1e-4
}

/// Un dreptunghi rotunjit cu centrul în (cx, cy), ca poligon convex.
fn rounded(cx: f32, cy: f32, w: f32, h: f32, r: f32) -> Vec<(f32, f32)> {
    const STEPS: usize = 6;
    let (dx, dy) = (w / 2.0 - r, h / 2.0 - r);
    let mut pts = Vec::with_capacity(4 * (STEPS + 1));
    for (q, (sx, sy)) in [(1.0, 1.0), (-1.0, 1.0), (-1.0, -1.0), (1.0, -1.0)]
        .into_iter()
        .enumerate()
    {
        for i in 0..=STEPS {
            let a = (q as f32 + i as f32 / STEPS as f32) * std::f32::consts::FRAC_PI_2;
            pts.push((cx + sx * dx + r * a.cos(), cy + sy * dy + r * a.sin()));
        }
    }
    // Când raza e jumătate din latură, colțurile vecine se ating; egui trage
    // dungi din punctele suprapuse, așa că rămâne câte unul.
    pts.dedup_by(|a, b| same_point(*a, *b));
    if same_point(pts[0], pts[pts.len() - 1]) {
        pts.pop();
    }
    pts
}

/// O flacără: baza de lățime `2 * w` în (x, y), vârful cu `len` mai în spate.
fn flame(x: f32, y: f32, len: f32, w: f32) -> Vec<(f32, f32)> {
    const STEPS: usize = 8;
    // Curbă Bézier de la bază la vârf, apoi oglindită înapoi.
    let side = |i: usize, sy: f32| {
        let t = i as f32 / STEPS as f32;
        let (a, b, c) = ((1.0 - t) * (1.0 - t), 2.0 * t * (1.0 - t), t * t);
        (
            x - len * (0.55 * b + c),
            y + sy * w * (a + 1.25 * b),
        )
    };
    (0..=STEPS)
        .map(|i| side(i, -1.0))
        .chain((0..STEPS).rev().map(|i| side(i, 1.0)))
        .collect()
}

/// Robotul zburător văzut de sus: corp rotunjit cu ochi pe ecran, două brațe
/// întinse în față, două motoare cu flăcări în spate și un bec în culoarea
/// creionului. Aceleași forme le desenează `assets/art/make.py` pentru logo și site.
pub fn paint_robot(painter: &egui::Painter, pos: Pos2, look: &RobotLook, pal: &Pal) {
    let scale = look.size * (0.4 + 0.6 * look.visible);
    let rot = Rot2::from_angle(look.angle.to_radians());
    let alpha = look.visible.clamp(0.0, 1.0);
    let fade = |c: Color32| c.gamma_multiply(alpha);
    let pt = |x: f32, y: f32| pos + rot * vec2(x * scale, y * scale);
    let poly = |pts: &[(f32, f32)], fill: Color32, stroke: Stroke| {
        painter.add(Shape::convex_polygon(
            pts.iter().map(|&(x, y)| pt(x, y)).collect(),
            fill,
            stroke,
        ));
    };
    let line_width = (scale * 0.04).max(1.0);
    let outline = Stroke::new(line_width, fade(pal.robot_line));
    let (body, arm, motor) = if look.crashed {
        (pal.robot_crashed_body, pal.err, pal.robot_crashed_motor)
    } else {
        (pal.robot_body, pal.robot_arm, pal.robot_motor)
    };

    let sides = [-1.0, 1.0];
    let motors = sides.map(|s| rounded(-0.27, s * 0.13, 0.14, 0.18, 0.05));
    let arms = sides.map(|s| rounded(0.09, s * 0.38, 0.46, 0.18, 0.09));
    let torso = rounded(0.03, 0.0, 0.62, 0.62, 0.25);
    let hands = sides.map(|s| pt(0.33, s * 0.38));

    // Umbra: robotul plutește deasupra câmpului.
    painter.circle_filled(
        pos + vec2(0.07, 0.12) * scale,
        scale * 0.40,
        fade(Color32::from_black_alpha(40)),
    );
    // Pe tema întunecată, un contur deschis desprinde robotul de fundal.
    if pal.robot_halo != Color32::TRANSPARENT {
        let halo = fade(pal.robot_halo);
        let wide = Stroke::new(line_width + 2.0, halo);
        for part in motors.iter().chain(&arms).chain([&torso]) {
            poly(part, halo, wide);
        }
        for h in hands {
            painter.circle(h, scale * 0.08, halo, wide);
        }
    }
    if !look.crashed {
        for s in sides {
            for (color, k) in [
                (Color32::from_rgb(0xF2, 0x55, 0x1D), 1.0),
                (Color32::from_rgb(0xFF, 0xA5, 0x1F), 0.72),
                (Color32::from_rgb(0xFF, 0xF0, 0xA0), 0.42),
            ] {
                let pts = flame(-0.30, s * 0.13, 0.20 * k * look.flame, 0.09 * k);
                poly(&pts, fade(color), Stroke::NONE);
            }
        }
    }
    for part in &motors {
        poly(part, fade(motor), outline);
    }
    for part in &arms {
        poly(part, fade(arm), outline);
    }
    for h in hands {
        painter.circle(h, scale * 0.08, fade(pal.robot_hand), outline);
    }
    poly(&torso, fade(body), outline);
    // Ecranul cu ochi, spre direcția de mers.
    poly(
        &rounded(0.19, 0.0, 0.24, 0.48, 0.11),
        fade(pal.robot_face),
        Stroke::NONE,
    );
    for s in sides {
        if look.crashed {
            let x = Stroke::new(line_width, fade(Color32::WHITE));
            painter.line_segment([pt(0.15, s * 0.15), pt(0.23, s * 0.07)], x);
            painter.line_segment([pt(0.23, s * 0.15), pt(0.15, s * 0.07)], x);
        } else {
            painter.circle_filled(pt(0.19, s * 0.11), scale * 0.075, fade(pal.robot_eye));
            painter.circle_filled(pt(0.215, s * 0.11), scale * 0.032, fade(pal.robot_face));
        }
    }
    // Becul: culoarea creionului (gol pentru străveziu).
    painter.circle(pt(-0.11, 0.0), scale * 0.11, fade(look.pen), outline);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn flames_flicker_but_stay_short() {
        let all: Vec<f32> = (0..200).map(|i| flame_flicker(i as f64 * 0.016)).collect();
        assert!(all.iter().all(|f| (1.0..=1.4).contains(f)));
        assert!(all.iter().any(|f| *f < 1.1) && all.iter().any(|f| *f > 1.3));
    }

    #[test]
    fn rounded_has_no_overlapping_points() {
        for (w, h, r) in [(0.46, 0.18, 0.09), (0.14, 0.18, 0.05), (0.2, 0.2, 0.1)] {
            let pts = rounded(0.09, 0.38, w, h, r);
            for i in 0..pts.len() {
                assert!(!same_point(pts[i], pts[(i + 1) % pts.len()]), "{w}×{h}, punctul {i}");
            }
        }
    }

    #[test]
    fn rounded_stays_in_its_box() {
        for (x, y) in rounded(0.1, -0.2, 0.6, 0.4, 0.15) {
            assert!((x - 0.1).abs() <= 0.3001 && (y + 0.2).abs() <= 0.2001);
        }
    }
}
