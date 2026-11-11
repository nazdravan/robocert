//! Imaginea câmpului (PNG), pentru „Salvează imaginea…”: grila și liniile
//! colorate, fără interfață și fără robot.

use crate::world::World;

/// Latura unei celule în imagine (pixeli).
pub const CELL: u32 = 24;
/// Marginea albă din jurul câmpului (pixeli).
pub const PAD: u32 = 16;

use image::{Rgba, RgbaImage};

const WHITE: Rgba<u8> = Rgba([255, 255, 255, 255]);
const GRID: Rgba<u8> = Rgba([225, 225, 225, 255]);
const BORDER: Rgba<u8> = Rgba([120, 120, 120, 255]);

/// Un disc plin de rază `r` cu centrul în (cx, cy).
fn dot(img: &mut RgbaImage, cx: f32, cy: f32, r: f32, c: Rgba<u8>) {
    let (w, h) = img.dimensions();
    let x0 = (cx - r).floor().max(0.0) as u32;
    let y0 = (cy - r).floor().max(0.0) as u32;
    let x1 = ((cx + r).ceil() as u32).min(w - 1);
    let y1 = ((cy + r).ceil() as u32).min(h - 1);
    for y in y0..=y1 {
        for x in x0..=x1 {
            let (dx, dy) = (x as f32 - cx, y as f32 - cy);
            if dx * dx + dy * dy <= r * r {
                img.put_pixel(x, y, c);
            }
        }
    }
}

/// O linie groasă: discuri dese de-a lungul segmentului.
fn line(img: &mut RgbaImage, a: (f32, f32), b: (f32, f32), r: f32, c: Rgba<u8>) {
    let len = ((b.0 - a.0).powi(2) + (b.1 - a.1).powi(2)).sqrt();
    let n = (len * 2.0).ceil().max(1.0) as u32;
    for i in 0..=n {
        let t = i as f32 / n as f32;
        dot(img, a.0 + (b.0 - a.0) * t, a.1 + (b.1 - a.1) * t, r, c);
    }
}

/// Câmpul ca imagine: grila gri, marginea, liniile în culorile lor.
pub fn render(w: &World) -> RgbaImage {
    let (cols, rows) = (w.width.max(1) as u32, w.height.max(1) as u32);
    let mut img = RgbaImage::from_pixel(cols * CELL + 2 * PAD, rows * CELL + 2 * PAD, WHITE);
    let p = |(x, y): (i32, i32)| ((PAD + x as u32 * CELL) as f32, (PAD + y as u32 * CELL) as f32);
    for i in 0..=cols {
        let c = if i == 0 || i == cols { BORDER } else { GRID };
        line(&mut img, p((i as i32, 0)), p((i as i32, rows as i32)), 0.5, c);
    }
    for j in 0..=rows {
        let c = if j == 0 || j == rows { BORDER } else { GRID };
        line(&mut img, p((0, j as i32)), p((cols as i32, j as i32)), 0.5, c);
    }
    for s in &w.segments {
        if let Some([r, g, b]) = s.color.rgb() {
            line(&mut img, p(s.a), p(s.b), 2.0, Rgba([r, g, b, 255]));
        }
    }
    img
}

/// Imaginea câmpului ca fișier PNG.
pub fn png(w: &World) -> Vec<u8> {
    let mut out = std::io::Cursor::new(Vec::new());
    render(w)
        .write_to(&mut out, image::ImageFormat::Png)
        .expect("PNG în memorie");
    out.into_inner()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::world::{Action, Color};

    #[test]
    fn image_size_and_line_colors() {
        let mut w = World::new(4, 3);
        w.apply(Action::SetColor(Color::Red)).unwrap();
        w.apply(Action::Step).unwrap();
        let img = render(&w);
        assert_eq!(img.dimensions(), (4 * CELL + 2 * PAD, 3 * CELL + 2 * PAD));
        // Mijlocul liniei roșii de la (0, 0) la (1, 0).
        assert_eq!(img.get_pixel(PAD + CELL / 2, PAD).0, [255, 0, 0, 255]);
        // Un punct departe de linii e alb.
        assert_eq!(img.get_pixel(PAD + CELL + CELL / 2, PAD + CELL + CELL / 2).0, [255, 255, 255, 255]);
    }

    #[test]
    fn png_bytes_decode() {
        let bytes = png(&World::new(2, 2));
        assert!(bytes.starts_with(b"\x89PNG"));
    }
}
