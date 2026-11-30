//! NE-01d: a screen overlay the renderer draws itself (the native build has no page around it): solid panels and
//! 8x8 bitmap text from font8x8 (public-domain glyphs, MIT crate). Vertices are in screen pixels, top-left origin.

/// Floats per vertex: position (px), atlas uv (u < 0 means solid colour), rgba.
pub const FLOATS: usize = 8;
/// The glyph atlas: 16 columns by 8 rows of 8x8 cells, one byte per pixel (255 on, 0 off).
pub const ATLAS_W: u32 = 128;
pub const ATLAS_H: u32 = 64;
/// Pixels a letter advances at scale 1.
pub const CELL: f32 = 8.0;

pub fn atlas() -> Vec<u8> {
    let mut a = vec![0u8; (ATLAS_W * ATLAS_H) as usize];
    for (c, rows) in font8x8::legacy::BASIC_LEGACY.iter().enumerate() {
        let (cx, cy) = ((c as u32 % 16) * 8, (c as u32 / 16) * 8);
        for (y, row) in rows.iter().enumerate() {
            for x in 0..8u32 {
                if row >> x & 1 == 1 {
                    a[((cy + y as u32) * ATLAS_W + cx + x) as usize] = 255;
                }
            }
        }
    }
    a
}

#[derive(Default, Clone)]
pub struct Ui {
    verts: Vec<f32>,
}

impl Ui {
    pub fn new() -> Ui {
        Ui::default()
    }

    pub fn clear(&mut self) {
        self.verts.clear();
    }

    pub fn verts(&self) -> &[f32] {
        &self.verts
    }

    fn quad(&mut self, x: f32, y: f32, w: f32, h: f32, uv: [f32; 4], c: [f32; 4]) {
        let [u0, v0, u1, v1] = uv;
        for (px, py, u, v) in
            [(x, y, u0, v0), (x + w, y, u1, v0), (x, y + h, u0, v1), (x + w, y, u1, v0), (x + w, y + h, u1, v1), (x, y + h, u0, v1)]
        {
            self.verts.extend_from_slice(&[px, py, u, v, c[0], c[1], c[2], c[3]]);
        }
    }

    pub fn rect(&mut self, x: f32, y: f32, w: f32, h: f32, c: [f32; 4]) {
        self.quad(x, y, w, h, [-1.0; 4], c);
    }

    /// An outline `t` pixels thick, inside the box.
    pub fn frame(&mut self, x: f32, y: f32, w: f32, h: f32, t: f32, c: [f32; 4]) {
        let t = t.min(w / 2.0).min(h / 2.0);
        self.rect(x, y, w, t, c);
        self.rect(x, y + h - t, w, t, c);
        self.rect(x, y + t, t, h - 2.0 * t, c);
        self.rect(x + w - t, y + t, t, h - 2.0 * t, c);
    }

    pub fn text_width(s: &str, scale: f32) -> f32 {
        s.chars().count() as f32 * CELL * scale
    }

    /// Draws `s` with its top-left at (x, y), each letter `scale` pixels per glyph pixel; returns the x after the
    /// last letter. Letters outside ASCII draw as '?'.
    pub fn text(&mut self, x: f32, y: f32, scale: f32, s: &str, c: [f32; 4]) -> f32 {
        let mut px = x;
        let step = CELL * scale;
        for ch in s.chars() {
            let code = if ch.is_ascii() { ch as u32 } else { '?' as u32 };
            if ch != ' ' {
                let (cx, cy) = ((code % 16) as f32 * 8.0, (code / 16) as f32 * 8.0);
                let uv = [cx / ATLAS_W as f32, cy / ATLAS_H as f32, (cx + 8.0) / ATLAS_W as f32, (cy + 8.0) / ATLAS_H as f32];
                self.quad(px, y, step, step, uv, c);
            }
            px += step;
        }
        px
    }
}
