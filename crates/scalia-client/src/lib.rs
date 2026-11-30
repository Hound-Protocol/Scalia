//! The Scalia game client (NE-01): the viewer and everything it drives (animation, the assault, effects, the ground,
//! hints), platform neutral. The browser host (`scalia-wasm`) and the native host (`scalia-desktop`) both run it; on
//! wasm its `Viewer` is also exported to JavaScript directly.

pub mod anim;
pub mod assault;
pub mod controls;
pub mod effects;
pub mod ground;
pub mod hints;
pub mod motion;
pub mod puppet;
pub mod viewer;

/// A string as a JSON string literal (quotes escaped, control characters as spaces).
pub fn json_str(s: &str) -> String {
    let mut o = String::from("\"");
    for c in s.chars() {
        match c {
            '"' => o.push_str("\\\""),
            '\\' => o.push_str("\\\\"),
            c if (c as u32) < 0x20 => o.push(' '),
            c => o.push(c),
        }
    }
    o.push('"');
    o
}
