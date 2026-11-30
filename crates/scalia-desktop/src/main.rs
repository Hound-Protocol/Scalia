//! Scalia on the desktop (NE-01b): a native window and its event loop hosting the game client (`scalia-client`), the
//! GPU through Vulkan. The same viewer the browser runs, started on the window instead of a canvas.
//!
//! Controls (NE-01c) are the browser's, through `scalia_client::controls`: WASD or the arrows walk the commander (Shift
//! sprints, Alt walks slowly), `,` and `.` turn the camera, the mouse selects, holds the rifle up (right) and fires
//! (left with right), the wheel zooms; G slings the rifle, C and X crouch and lie down, E uses, K starts the training
//! assault, F follows, T day speed, N army, P stance, Space launches, O outline, F2 resolution; with `--debug` 1 to 4
//! change scene. Esc quits. With the `gamepad` feature: left stick walks (pressed sprints), right stick turns the
//! camera, left trigger aims, right trigger fires. The status line, messages and selection box draw over the picture
//! (NE-01d, `scalia_render::ui`); menus and the rest of the HUD follow, sound in NE-01e.
//!
//! `--frames N` draws N frames and exits (smoke tests); `--size WxH` sets the window size; `--debug` the scene keys.

use std::sync::Arc;
use std::time::Instant;

use scalia_client::controls::{Button, Controls, Pad};
use scalia_client::viewer::{start_native, Viewer};
use scalia_render::ui::Ui;
use winit::application::ApplicationHandler;
use winit::dpi::PhysicalSize;
use winit::event::{ElementState, KeyEvent, MouseButton, MouseScrollDelta, WindowEvent};
use winit::event_loop::{ActiveEventLoop, ControlFlow, EventLoop};
use winit::keyboard::{Key, NamedKey};
use winit::window::{Window, WindowId};

/// About 300 internal rows on any screen, as the browser does (`pixelScale` in web/game.js).
fn pixel_scale(height: u32) -> u32 {
    ((height as f32 / 300.0).round() as u32).max(1)
}

struct Options {
    frames: Option<u64>,
    size: (u32, u32),
    debug: bool,
}

fn options() -> Options {
    let mut o = Options { frames: None, size: (1280, 720), debug: false };
    let args: Vec<String> = std::env::args().collect();
    let mut i = 1;
    while i < args.len() {
        match args[i].as_str() {
            "--frames" => {
                o.frames = args.get(i + 1).and_then(|s| s.parse().ok());
                i += 1;
            }
            "--size" => {
                if let Some((w, h)) = args.get(i + 1).and_then(|s| s.split_once('x')) {
                    if let (Ok(w), Ok(h)) = (w.parse(), h.parse()) {
                        o.size = (w, h);
                    }
                }
                i += 1;
            }
            "--debug" => o.debug = true,
            _ => {}
        }
        i += 1;
    }
    o
}

struct Game {
    options: Options,
    window: Option<Arc<Window>>,
    viewer: Option<Viewer>,
    controls: Controls,
    start: Instant,
    last: Option<Instant>,
    frames: u64,
    status_at: Instant,
    status: String,
    /// A message to show (title bar until the HUD, NE-01d) and until when (ms since start).
    note: Option<(String, f64)>,
    height: u32,
    #[cfg(feature = "gamepad")]
    pads: Option<gilrs::Gilrs>,
    ui: Ui,
}

/// Overlay text scale: 8 px letters doubled at 720 rows, tripled at 1080.
fn text_scale(height: u32) -> f32 {
    (height as f32 / 360.0).round().max(1.0)
}

const INK: [f32; 4] = [0.92, 0.93, 0.88, 1.0];
const SHADE: [f32; 4] = [0.04, 0.05, 0.05, 0.62];
const MARK: [f32; 4] = [0.55, 0.95, 0.55, 0.9];

/// The native HUD so far (NE-01d): the status line along the top, a message panel under it, the selection box.
fn hud(ui: &mut Ui, size: (u32, u32), status: &str, note: Option<&str>, sel: Option<(f64, f64, f64, f64)>) {
    ui.clear();
    let k = text_scale(size.1);
    let (w, line) = (size.0 as f32, 8.0 * k);
    let pad = (line * 0.4).round();
    // Clip the status to the window: as many letters as fit.
    let fit = ((w - 2.0 * pad) / line).max(0.0) as usize;
    let shown: String = status.chars().take(fit).collect();
    ui.rect(0.0, 0.0, w, line + 2.0 * pad, SHADE);
    ui.text(pad, pad, k, &shown, INK);
    if let Some(m) = note {
        let tw = Ui::text_width(m, k).min(w - 4.0 * pad);
        let (x, y) = (((w - tw) / 2.0 - pad).round(), line + 4.0 * pad);
        ui.rect(x, y, tw + 2.0 * pad, line + 2.0 * pad, SHADE);
        let fit = (tw / line) as usize;
        ui.text(x + pad, y + pad, k, &m.chars().take(fit).collect::<String>(), INK);
    }
    if let Some((x0, y0, x1, y1)) = sel {
        let (x, y) = (x0.min(x1) as f32, y0.min(y1) as f32);
        let (bw, bh) = ((x1 - x0).abs() as f32, (y1 - y0).abs() as f32);
        if bw >= 2.0 && bh >= 2.0 {
            ui.frame(x, y, bw, bh, (k / 2.0).max(1.0), MARK);
        }
    }
}

impl Game {
    fn new(options: Options) -> Game {
        let now = Instant::now();
        Game {
            controls: Controls::new(options.debug),
            options,
            window: None,
            viewer: None,
            start: now,
            last: None,
            frames: 0,
            status_at: now,
            status: String::new(),
            note: None,
            height: 1,
            #[cfg(feature = "gamepad")]
            pads: gilrs::Gilrs::new().ok(),
            ui: Ui::new(),
        }
    }

    fn ms(&self) -> f64 {
        self.start.elapsed().as_secs_f64() * 1000.0
    }

    fn flash(&mut self, msg: Option<String>) {
        if let Some(m) = msg {
            let until = self.ms() + 2500.0;
            self.note = Some((m, until));
            self.title();
        }
    }

    fn title(&self) {
        if let Some(w) = &self.window {
            match &self.note {
                Some((m, until)) if self.ms() < *until => w.set_title(&format!("Scalia | {m}")),
                _ => w.set_title(&format!("Scalia | {}", self.status)),
            }
        }
    }

    /// The first connected gamepad's sticks and triggers.
    #[cfg(feature = "gamepad")]
    fn pad(&mut self) -> Option<Pad> {
        use gilrs::{Axis, Button as B};
        let g = self.pads.as_mut()?;
        while g.next_event().is_some() {}
        let (_, p) = g.gamepads().next()?;
        let trig = |b: B| p.button_data(b).map_or(0.0, |d| d.value());
        Some(Pad {
            left: [p.value(Axis::LeftStickX), p.value(Axis::LeftStickY)],
            right: [p.value(Axis::RightStickX), p.value(Axis::RightStickY)],
            aim: trig(B::LeftTrigger2),
            fire: trig(B::RightTrigger2),
            sprint: p.is_pressed(B::LeftThumb),
        })
    }
    #[cfg(not(feature = "gamepad"))]
    fn pad(&mut self) -> Option<Pad> {
        None
    }

    /// One frame: input to the viewer, then draw (web/game.js `loop`).
    fn frame(&mut self, event_loop: &ActiveEventLoop) {
        let now = Instant::now();
        let dt = self.last.map_or(0.0, |l| now.duration_since(l).as_secs_f64().min(0.1));
        self.last = Some(now);
        let pad = self.pad();
        let ms = self.ms();
        let height = self.height as f64;
        let note = self.note.as_ref().filter(|(_, until)| ms < *until).map(|(m, _)| m.clone());
        let size = self.window.as_ref().map_or((1, 1), |w| (w.inner_size().width, w.inner_size().height));
        hud(&mut self.ui, size, &self.status, note.as_deref(), self.controls.selection_box());
        let Some(v) = self.viewer.as_mut() else { return };
        v.set_ui(self.ui.verts());
        self.controls.tick(v, dt, height, pad);
        match v.frame(ms) {
            Ok(line) => {
                self.status = line;
                if now.duration_since(self.status_at).as_secs_f32() > 1.0 {
                    self.status_at = now;
                    self.title();
                    if self.options.frames.is_some() {
                        println!("{}", self.status);
                    }
                }
            }
            Err(e) => {
                eprintln!("frame failed: {e}");
                event_loop.exit();
                return;
            }
        }
        self.frames += 1;
        if self.options.frames.is_some_and(|n| self.frames >= n) {
            println!("drew {} frames in {:.1} s", self.frames, now.duration_since(self.start).as_secs_f32());
            event_loop.exit();
        }
    }
}

/// A key as the browser names it (`KeyboardEvent.key`, lower case), which `Controls` speaks.
fn key_name(key: &Key) -> Option<String> {
    Some(match key {
        Key::Named(n) => match n {
            NamedKey::Shift => "shift",
            NamedKey::Alt => "alt",
            NamedKey::Control => "control",
            NamedKey::ArrowUp => "arrowup",
            NamedKey::ArrowDown => "arrowdown",
            NamedKey::ArrowLeft => "arrowleft",
            NamedKey::ArrowRight => "arrowright",
            NamedKey::Space => " ",
            NamedKey::Enter => "enter",
            NamedKey::Tab => "tab",
            NamedKey::Backspace => "backspace",
            NamedKey::F2 => "f2",
            NamedKey::F3 => "f3",
            _ => return None,
        }
        .to_string(),
        Key::Character(c) => c.to_lowercase(),
        _ => return None,
    })
}

impl ApplicationHandler for Game {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.window.is_some() {
            return;
        }
        let (w, h) = self.options.size;
        let attrs = Window::default_attributes().with_title("Scalia").with_inner_size(PhysicalSize::new(w, h));
        let window = match event_loop.create_window(attrs) {
            Ok(w) => Arc::new(w),
            Err(e) => {
                eprintln!("no window: {e}");
                event_loop.exit();
                return;
            }
        };
        let size = window.inner_size();
        self.height = size.height.max(1);
        match pollster::block_on(start_native(window.clone(), size.width.max(1), size.height.max(1))) {
            Ok(mut v) => {
                v.resize(size.width.max(1), size.height.max(1));
                v.set_pixel_scale(pixel_scale(size.height));
                // The game opens on the ground at full resolution, as in the browser.
                v.set_scene("ground");
                v.set_full(true);
                self.viewer = Some(v);
            }
            Err(e) => {
                eprintln!("no GPU: {e}");
                event_loop.exit();
                return;
            }
        }
        window.request_redraw();
        self.window = Some(window);
    }

    fn window_event(&mut self, event_loop: &ActiveEventLoop, _id: WindowId, event: WindowEvent) {
        match event {
            WindowEvent::CloseRequested => event_loop.exit(),
            WindowEvent::Resized(size) => {
                self.height = size.height.max(1);
                if let Some(v) = self.viewer.as_mut() {
                    v.resize(size.width.max(1), size.height.max(1));
                    v.set_pixel_scale(pixel_scale(size.height));
                }
            }
            WindowEvent::KeyboardInput { event: KeyEvent { logical_key, state, repeat, .. }, is_synthetic, .. } => {
                if std::env::var("SCALIA_LOG_KEYS").is_ok() {
                    eprintln!("key {logical_key:?} {state:?} repeat {repeat} synthetic {is_synthetic}");
                }
                if logical_key == Key::Named(NamedKey::Escape) {
                    event_loop.exit();
                    return;
                }
                let (Some(name), Some(v)) = (key_name(&logical_key), self.viewer.as_mut()) else { return };
                let ms = self.start.elapsed().as_secs_f64() * 1000.0;
                // A synthetic press (winit's report of a key already down when the window gains focus) only marks it held:
                // acting on it as well fired K twice (the training assault started and was called off at once).
                let msg = self.controls.key(v, &name, state == ElementState::Pressed, repeat || is_synthetic, ms);
                self.flash(msg);
            }
            WindowEvent::CursorMoved { position, .. } => {
                if let Some(v) = self.viewer.as_mut() {
                    self.controls.pointer(v, position.x, position.y);
                }
            }
            WindowEvent::MouseInput { state, button, .. } => {
                let b = match button {
                    MouseButton::Left => Button::Left,
                    MouseButton::Right => Button::Right,
                    MouseButton::Middle => Button::Middle,
                    _ => return,
                };
                let ms = self.start.elapsed().as_secs_f64() * 1000.0;
                let Some(v) = self.viewer.as_mut() else { return };
                let msg = self.controls.button(v, b, state == ElementState::Pressed, ms);
                self.flash(msg);
            }
            WindowEvent::MouseWheel { delta, .. } => {
                // A notch is one step; a trackpad adds up to steps of about a notch.
                let notch = match delta {
                    MouseScrollDelta::LineDelta(_, y) => -y as f64,
                    MouseScrollDelta::PixelDelta(p) => -p.y / 40.0,
                };
                if notch.abs() >= 0.5 {
                    if let Some(v) = self.viewer.as_mut() {
                        self.controls.wheel(v, notch);
                    }
                }
            }
            WindowEvent::Focused(false) => self.controls.release_all(),
            WindowEvent::RedrawRequested => {
                self.frame(event_loop);
                if let Some(w) = &self.window {
                    w.request_redraw();
                }
            }
            _ => {}
        }
    }
}

fn main() {
    let event_loop = EventLoop::new().expect("an event loop");
    event_loop.set_control_flow(ControlFlow::Poll);
    let mut game = Game::new(options());
    if let Err(e) = event_loop.run_app(&mut game) {
        eprintln!("event loop: {e}");
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use scalia_render::ui::FLOATS;

    fn quads(u: &Ui) -> usize {
        u.verts().len() / FLOATS / 6
    }

    #[test]
    fn the_status_line_is_clipped_to_the_window() {
        let mut u = Ui::new();
        hud(&mut u, (200, 720), &"x".repeat(100), None, None);
        // 16 px letters, 6 px padding each side: 11 letters fit, plus the strip behind them.
        assert_eq!(quads(&u), 1 + 11);
        assert!(u.verts().chunks(FLOATS).all(|v| v[0] <= 200.0));
    }

    #[test]
    fn a_message_gets_its_panel_and_a_drag_its_outline() {
        let mut bare = Ui::new();
        hud(&mut bare, (1280, 720), "ok", None, None);
        let mut u = Ui::new();
        hud(&mut u, (1280, 720), "ok", Some("Hi"), Some((10.0, 10.0, 60.0, 40.0)));
        assert_eq!(quads(&u) - quads(&bare), 1 + 2 + 4);
        let mut tiny = Ui::new();
        hud(&mut tiny, (1280, 720), "ok", None, Some((10.0, 10.0, 11.0, 40.0)));
        assert_eq!(quads(&tiny), quads(&bare), "a click is not a box");
    }
}
