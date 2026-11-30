//! Scalia on the desktop (NE-01b): a native window and its event loop hosting the game client (`scalia-client`), the
//! GPU through Vulkan. The same viewer the browser runs, started on the window instead of a canvas.
//!
//! Keys (as in the browser): WASD or the arrows walk the commander (Shift sprints, Alt walks slowly), `,` and `.` turn
//! the camera, Esc quits. Mouse, gamepad, menus and sound come in NE-01c to NE-01e.
//!
//! `--frames N` draws N frames and exits (smoke tests); `--size WxH` sets the window size.

use std::collections::HashSet;
use std::sync::Arc;
use std::time::Instant;

use scalia_client::viewer::{start_native, Viewer};
use winit::application::ApplicationHandler;
use winit::dpi::PhysicalSize;
use winit::event::{ElementState, KeyEvent, WindowEvent};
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
}

fn options() -> Options {
    let mut o = Options { frames: None, size: (1280, 720) };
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
    start: Instant,
    held: HashSet<String>,
    last: Option<Instant>,
    frames: u64,
    status_at: Instant,
}

impl Game {
    fn new(options: Options) -> Game {
        let now = Instant::now();
        Game { options, window: None, viewer: None, start: now, held: HashSet::new(), last: None, frames: 0, status_at: now }
    }

    fn held(&self, keys: &[&str]) -> bool {
        keys.iter().any(|k| self.held.contains(*k))
    }

    /// One frame: input to the viewer, then draw (web/game.js `loop`).
    fn frame(&mut self, event_loop: &ActiveEventLoop) {
        let now = Instant::now();
        let dt = self.last.map_or(0.0, |l| now.duration_since(l).as_secs_f32().min(0.1));
        self.last = Some(now);
        let mx = self.held(&["d", "ArrowRight"]) as i32 - self.held(&["a", "ArrowLeft"]) as i32;
        let my = self.held(&["w", "ArrowUp"]) as i32 - self.held(&["s", "ArrowDown"]) as i32;
        let sprint = self.held(&["Shift"]) && (mx != 0 || my != 0);
        let slow = self.held(&["Alt"]);
        let (turn_left, turn_right) = (self.held(&[",", "<"]), self.held(&[".", ">"]));
        let Some(v) = self.viewer.as_mut() else { return };
        v.move_commander(mx as f32, my as f32, sprint);
        v.commander_walk(slow);
        if turn_left {
            v.rotate(-1.5 * dt as f64);
        }
        if turn_right {
            v.rotate(1.5 * dt as f64);
        }
        let ms = now.duration_since(self.start).as_secs_f64() * 1000.0;
        match v.frame(ms) {
            Ok(line) => {
                if now.duration_since(self.status_at).as_secs_f32() > 1.0 {
                    self.status_at = now;
                    if let Some(w) = &self.window {
                        w.set_title(&format!("Scalia | {line}"));
                    }
                    if self.options.frames.is_some() {
                        println!("{line}");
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
                if let Some(v) = self.viewer.as_mut() {
                    v.resize(size.width.max(1), size.height.max(1));
                    v.set_pixel_scale(pixel_scale(size.height));
                }
            }
            WindowEvent::KeyboardInput { event: KeyEvent { logical_key, state, .. }, .. } => {
                let name = match &logical_key {
                    Key::Named(NamedKey::Escape) => {
                        event_loop.exit();
                        return;
                    }
                    Key::Named(NamedKey::Shift) => "Shift".to_string(),
                    Key::Named(NamedKey::Alt) => "Alt".to_string(),
                    Key::Named(NamedKey::ArrowUp) => "ArrowUp".to_string(),
                    Key::Named(NamedKey::ArrowDown) => "ArrowDown".to_string(),
                    Key::Named(NamedKey::ArrowLeft) => "ArrowLeft".to_string(),
                    Key::Named(NamedKey::ArrowRight) => "ArrowRight".to_string(),
                    Key::Character(c) => c.to_lowercase(),
                    _ => return,
                };
                match state {
                    ElementState::Pressed => self.held.insert(name),
                    ElementState::Released => self.held.remove(&name),
                };
            }
            WindowEvent::Focused(false) => self.held.clear(),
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
