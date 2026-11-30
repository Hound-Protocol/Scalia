//! NE-01d: the screen overlay builder (panels and 8x8 text drawn by the renderer itself).
use scalia_render::ui::{atlas, Ui, ATLAS_H, ATLAS_W, FLOATS};

fn quads(u: &Ui) -> usize {
    u.verts().len() / FLOATS / 6
}

#[test]
fn the_atlas_holds_every_ascii_glyph_bit_for_bit() {
    let a = atlas();
    assert_eq!(a.len(), (ATLAS_W * ATLAS_H) as usize);
    for c in [b'A', b'g', b'0', b'|'] {
        let rows = font8x8::legacy::BASIC_LEGACY[c as usize];
        let (cx, cy) = ((c as u32 % 16) * 8, (c as u32 / 16) * 8);
        for (y, row) in rows.iter().enumerate() {
            for x in 0..8u32 {
                let on = row >> x & 1 == 1;
                let px = a[((cy + y as u32) * ATLAS_W + cx + x) as usize];
                assert_eq!(px == 255, on, "glyph {} at {x},{y}", c as char);
            }
        }
    }
}

#[test]
fn a_panel_is_one_solid_quad() {
    let mut u = Ui::new();
    u.rect(10.0, 20.0, 30.0, 40.0, [0.1, 0.2, 0.3, 0.5]);
    assert_eq!(quads(&u), 1);
    let v = u.verts();
    let xs: Vec<f32> = v.chunks(FLOATS).map(|c| c[0]).collect();
    let ys: Vec<f32> = v.chunks(FLOATS).map(|c| c[1]).collect();
    assert_eq!(xs.iter().cloned().fold(f32::MAX, f32::min), 10.0);
    assert_eq!(xs.iter().cloned().fold(f32::MIN, f32::max), 40.0);
    assert_eq!(ys.iter().cloned().fold(f32::MIN, f32::max), 60.0);
    assert!(v.chunks(FLOATS).all(|c| c[2] < 0.0 && c[7] == 0.5), "solid flag and colour");
}

#[test]
fn an_outline_is_four_bars() {
    let mut u = Ui::new();
    u.frame(0.0, 0.0, 100.0, 50.0, 2.0, [1.0; 4]);
    assert_eq!(quads(&u), 4);
}

#[test]
fn text_draws_one_quad_per_visible_letter_and_advances_by_the_cell() {
    let mut u = Ui::new();
    let end = u.text(5.0, 0.0, 2.0, "A b", [1.0; 4]);
    assert_eq!(quads(&u), 2, "the space draws nothing");
    assert_eq!(end, 5.0 + 3.0 * 16.0);
    assert_eq!(Ui::text_width("A b", 2.0), 48.0);
    // The first letter samples the cell of 'A' (65: column 1, row 4).
    let first: Vec<&[f32]> = u.verts().chunks(FLOATS).take(6).collect();
    let u0 = first.iter().map(|c| c[2]).fold(f32::MAX, f32::min);
    let v0 = first.iter().map(|c| c[3]).fold(f32::MAX, f32::min);
    assert_eq!((u0 * ATLAS_W as f32, v0 * ATLAS_H as f32), (8.0, 32.0));
}

#[test]
fn letters_outside_ascii_draw_as_a_question_mark() {
    let mut u = Ui::new();
    u.text(0.0, 0.0, 1.0, "é", [1.0; 4]);
    let u0 = u.verts().chunks(FLOATS).map(|c| c[2]).fold(f32::MAX, f32::min);
    let v0 = u.verts().chunks(FLOATS).map(|c| c[3]).fold(f32::MAX, f32::min);
    let q = b'?' as u32;
    assert_eq!((u0 * ATLAS_W as f32, v0 * ATLAS_H as f32), (((q % 16) * 8) as f32, ((q / 16) * 8) as f32));
}
