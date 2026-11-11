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
            paint_robot(
                &painter,
                pos,
                angle,
                sprite_size(cell),
                visible,
                ink(w.color, &pal),
                self.crashed,
                &pal,
            );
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

/// Robotul văzut de sus: corp, două șenile, „ochiul” în față și, deasupra,
/// un bec în culoarea creionului curent. `angle` e în grade, ca `Dir8::degrees`.
#[allow(clippy::too_many_arguments)]
pub fn paint_robot(
    painter: &egui::Painter,
    pos: Pos2,
    angle: f32,
    size: f32,
    visible: f32,
    pen: Color32,
    crashed: bool,
    pal: &Pal,
) {
    let scale = size * (0.4 + 0.6 * visible);
    let rot = Rot2::from_angle(angle.to_radians());
    let alpha = visible.clamp(0.0, 1.0);
    let fade = |c: Color32| c.gamma_multiply(alpha);
    let pt = |x: f32, y: f32| pos + rot * vec2(x * scale, y * scale);
    let poly = |pts: &[(f32, f32)], fill: Color32, stroke: Stroke| {
        Shape::convex_polygon(pts.iter().map(|&(x, y)| pt(x, y)).collect(), fill, stroke)
    };
    let outline = Stroke::new((scale * 0.04).max(1.0), fade(pal.robot_line));

    // Umbra.
    painter.circle_filled(pos + vec2(1.5, 2.0), scale * 0.42, fade(Color32::from_black_alpha(45)));
    // Șenilele (stânga, dreapta față de direcția de mers).
    for side in [-1.0, 1.0] {
        painter.add(poly(
            &[
                (-0.38, side * 0.30),
                (0.38, side * 0.30),
                (0.38, side * 0.46),
                (-0.38, side * 0.46),
            ],
            fade(pal.robot_track),
            outline,
        ));
    }
    // Corpul, cu colțurile teșite.
    let body = if crashed { pal.err } else { pal.robot_body };
    painter.add(poly(
        &[
            (-0.30, -0.34),
            (0.22, -0.34),
            (0.36, -0.20),
            (0.36, 0.20),
            (0.22, 0.34),
            (-0.30, 0.34),
            (-0.36, 0.28),
            (-0.36, -0.28),
        ],
        fade(body),
        outline,
    ));
    // Fața: o bandă cu ochiul spre direcția de mers.
    painter.add(poly(
        &[(0.16, -0.24), (0.30, -0.16), (0.30, 0.16), (0.16, 0.24)],
        fade(pal.robot_face),
        Stroke::NONE,
    ));
    painter.circle_filled(pt(0.24, 0.0), scale * 0.07, fade(pal.robot_eye));
    // Becul: culoarea creionului (gol pentru străveziu).
    let bulb = pt(-0.10, 0.0);
    if pen == Color32::TRANSPARENT {
        painter.circle_stroke(bulb, scale * 0.12, Stroke::new(1.5, fade(pal.robot_line)));
    } else {
        painter.circle_filled(bulb, scale * 0.12, fade(pen));
        painter.circle_stroke(bulb, scale * 0.12, outline);
    }
}
