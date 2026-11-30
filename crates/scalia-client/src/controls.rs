//! The game's controls, platform neutral (NE-01c): keys, mouse buttons, the pointer, the wheel and gamepads turned into
//! game commands, as web/game.js does in the browser. A host (the desktop window, later the page) reports what the
//! player does with the names the browser uses for keys (`KeyboardEvent.key`, lower case: "w", "shift", "arrowleft",
//! " ", "f2") and pointer positions in drawing-buffer pixels; `Controls` keeps what is held and calls the game through
//! `Commands`, which `Viewer` implements (a test double stands in for it in the tests below).

/// What the controls ask of the game: the `Viewer` methods the browser's input handlers call.
pub trait Commands {
    fn scene_name(&self) -> String;
    fn set_scene(&mut self, name: &str);
    fn move_commander(&mut self, x: f32, y: f32, sprint: bool);
    fn commander_walk(&mut self, walk: bool);
    fn commander_weapon(&mut self, trigger: bool, aim: bool, px: f64, py: f64);
    fn commander_holster(&mut self) -> bool;
    fn commander_stance(&mut self, k: u8);
    fn rotate(&mut self, d: f64);
    fn pan(&mut self, dx: f64, dy: f64);
    fn wheel(&mut self, delta: f64) -> bool;
    fn click(&mut self, px: f64, py: f64, now_ms: f64) -> String;
    fn select_box(&mut self, x0: f64, y0: f64, x1: f64, y1: f64, now_ms: f64) -> String;
    fn command(&mut self, px: f64, py: f64, now_ms: f64, run: bool) -> String;
    fn interact(&mut self) -> String;
    fn start_assault(&mut self, seed: u32);
    fn stop_assault(&mut self);
    fn launch(&mut self, now_ms: f64);
    fn follow(&mut self);
    fn set_outline(&mut self, on: bool);
    fn set_full(&mut self, on: bool);
    fn cycle_day_speed(&mut self, now_ms: f64) -> String;
    fn cycle_army(&mut self) -> String;
    fn cycle_stance(&mut self) -> String;
}

/// Mouse buttons, as the browser numbers them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Button {
    Left,
    Right,
    Middle,
}

/// A gamepad's state this frame (sticks -1..1, +y up; triggers 0..1), from whatever the host reads them with.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Pad {
    pub left: [f32; 2],
    pub right: [f32; 2],
    pub aim: f32,
    pub fire: f32,
    /// Left stick pressed (sprint).
    pub sprint: bool,
}

/// How far a drag must travel before it pans instead of clicking (px), as the browser.
const CLICK_SLOP: f64 = 4.0;
/// Stick dead zone.
const DEAD: f32 = 0.2;
/// Camera turn speed for keys and the right stick (rad/s), as the browser.
const TURN: f64 = 1.5;

#[derive(Default)]
pub struct Controls {
    held: std::collections::HashSet<String>,
    pointer: (f64, f64),
    left: bool,
    right: bool,
    /// Away from the ground scene: a left drag (start, travelled) or a shift box (start).
    drag: Option<((f64, f64), f64)>,
    boxing: Option<(f64, f64)>,
    outline: bool,
    full: bool,
    assault: bool,
    seed: u32,
    debug: bool,
    pad_weapon: (bool, bool),
}

impl Controls {
    /// `debug` turns on the scene keys 1 to 4 (the browser's `?debug`).
    pub fn new(debug: bool) -> Controls {
        Controls { full: true, seed: 0x5ca1_1a, debug, ..Default::default() }
    }

    pub fn held(&self, key: &str) -> bool {
        self.held.contains(key)
    }

    fn any(&self, keys: &[&str]) -> bool {
        keys.iter().any(|k| self.held.contains(*k))
    }

    /// Forgets every held key and button (the window lost focus).
    pub fn release_all(&mut self) {
        self.held.clear();
        self.left = false;
        self.right = false;
        self.drag = None;
        self.boxing = None;
    }

    /// A key pressed or released; returns a message to flash, if any.
    pub fn key(&mut self, game: &mut impl Commands, key: &str, down: bool, repeat: bool, now_ms: f64) -> Option<String> {
        let k = key.to_lowercase();
        if !down {
            self.held.remove(&k);
            return None;
        }
        self.held.insert(k.clone());
        if repeat {
            return None;
        }
        let ground = game.scene_name() == "ground";
        let say = |s: String| if s.is_empty() { None } else { Some(s) };
        match k.as_str() {
            "k" => {
                if self.assault {
                    game.stop_assault();
                    self.assault = false;
                    Some("Training assault called off".into())
                } else {
                    // A fresh seed each time, as the browser's random one.
                    self.seed = self.seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
                    game.start_assault(self.seed);
                    self.assault = true;
                    Some("Training assault: Alpha 1 takes the killhouse".into())
                }
            }
            "g" if ground => {
                let slung = game.commander_holster();
                if slung {
                    self.right = false;
                    self.left = false;
                }
                Some(if slung { "Rifle slung" } else { "Rifle in hand" }.into())
            }
            "c" if ground => {
                game.commander_stance(1);
                None
            }
            "x" if ground => {
                game.commander_stance(2);
                None
            }
            "e" => say(game.interact()),
            "1" | "2" | "3" | "4" if self.debug => {
                game.set_scene(["ships", "ground", "planet", "system"][k.parse::<usize>().unwrap() - 1]);
                None
            }
            " " => {
                game.launch(now_ms);
                None
            }
            "f" => {
                game.follow();
                None
            }
            "o" => {
                self.outline = !self.outline;
                game.set_outline(self.outline);
                None
            }
            "f2" => {
                self.full = !self.full;
                game.set_full(self.full);
                None
            }
            "t" => say(game.cycle_day_speed(now_ms)),
            "n" => say(game.cycle_army()),
            "p" => say(game.cycle_stance()),
            _ => None,
        }
    }

    /// The pointer moved to (x, y), drawing-buffer pixels.
    pub fn pointer(&mut self, game: &mut impl Commands, x: f64, y: f64) {
        let (px, py) = self.pointer;
        self.pointer = (x, y);
        if game.scene_name() == "ground" {
            self.weapon(game);
            return;
        }
        if let Some((_, travelled)) = self.drag.as_mut() {
            let (dx, dy) = (x - px, y - py);
            *travelled += dx.abs() + dy.abs();
            if *travelled > CLICK_SLOP {
                game.pan(dx, dy);
            }
        }
    }

    /// The commander's rifle from the buttons: right held aims, left with it fires (the browser's `gunButtons`).
    fn weapon(&mut self, game: &mut impl Commands) {
        let (pad_trigger, pad_aim) = self.pad_weapon;
        let aim = self.right || pad_aim;
        let trigger = aim && (self.left || pad_trigger);
        game.commander_weapon(trigger, aim, self.pointer.0, self.pointer.1);
    }

    /// A mouse button pressed or released at the pointer; returns a message to flash, if any.
    pub fn button(&mut self, game: &mut impl Commands, b: Button, down: bool, now_ms: f64) -> Option<String> {
        let (x, y) = self.pointer;
        let say = |s: String| if s.is_empty() { None } else { Some(s) };
        if game.scene_name() == "ground" {
            // On foot: left selects unless the rifle is up (right held); the buttons work the rifle.
            if b == Button::Left && down && !self.right {
                return say(game.click(x, y, now_ms));
            }
            match b {
                Button::Left => self.left = down,
                Button::Right => self.right = down,
                Button::Middle => {}
            }
            self.weapon(game);
            return None;
        }
        match (b, down) {
            (Button::Right, true) => say(game.command(x, y, now_ms, self.held("shift"))),
            (Button::Left, true) if self.held("shift") => {
                self.boxing = Some((x, y));
                None
            }
            (Button::Left, true) => {
                self.drag = Some(((x, y), 0.0));
                None
            }
            (Button::Left, false) => {
                if let Some((x0, y0)) = self.boxing.take() {
                    return say(game.select_box(x0, y0, x, y, now_ms));
                }
                match self.drag.take() {
                    Some((_, travelled)) if travelled <= CLICK_SLOP => say(game.click(x, y, now_ms)),
                    _ => None,
                }
            }
            _ => None,
        }
    }

    /// The selection box being drawn, if any (start and the pointer), for the host to show.
    pub fn selection_box(&self) -> Option<(f64, f64, f64, f64)> {
        self.boxing.map(|(x0, y0)| (x0, y0, self.pointer.0, self.pointer.1))
    }

    /// One wheel notch: -1 in, +1 out.
    pub fn wheel(&mut self, game: &mut impl Commands, notch: f64) {
        game.wheel(notch.signum());
    }

    /// Per frame: held keys and the gamepad move the commander (on foot) or pan (elsewhere) and turn the camera
    /// (the browser's `loop`). `height` is the drawing buffer's height (pans scale with it).
    pub fn tick(&mut self, game: &mut impl Commands, dt: f64, height: f64, pad: Option<Pad>) {
        let pad = pad.unwrap_or_default();
        let dead = |v: f32| if v.abs() < DEAD { 0.0 } else { v };
        let mut mx = (self.any(&["d", "arrowright"]) as i32 - self.any(&["a", "arrowleft"]) as i32) as f32;
        let mut my = (self.any(&["w", "arrowup"]) as i32 - self.any(&["s", "arrowdown"]) as i32) as f32;
        if mx == 0.0 && my == 0.0 {
            mx = dead(pad.left[0]);
            my = dead(pad.left[1]);
        }
        let mut turn = (self.any(&[".", ">"]) as i32 - self.any(&[",", "<"]) as i32) as f64;
        if turn == 0.0 {
            turn = dead(pad.right[0]) as f64;
        }
        if turn != 0.0 {
            game.rotate(TURN * turn * dt);
        }
        if game.scene_name() == "ground" {
            let moving = mx != 0.0 || my != 0.0;
            game.move_commander(mx, my, moving && (self.held("shift") || pad.sprint));
            game.commander_walk(self.held("alt"));
            let w = (pad.fire > 0.5, pad.aim > 0.5);
            if w != self.pad_weapon {
                self.pad_weapon = w;
                self.weapon(game);
            }
        } else {
            game.move_commander(0.0, 0.0, false);
            let speed = height * 0.8 * dt;
            if mx != 0.0 || my != 0.0 {
                game.pan(-(mx as f64) * speed, my as f64 * speed);
            }
        }
    }
}

/// The viewer is what the controls drive: each command is the viewer's own method of that name.
impl Commands for crate::viewer::Viewer {
    fn scene_name(&self) -> String {
        crate::viewer::Viewer::scene_name(self)
    }
    fn set_scene(&mut self, name: &str) {
        crate::viewer::Viewer::set_scene(self, name)
    }
    fn move_commander(&mut self, x: f32, y: f32, sprint: bool) {
        crate::viewer::Viewer::move_commander(self, x, y, sprint)
    }
    fn commander_walk(&mut self, walk: bool) {
        crate::viewer::Viewer::commander_walk(self, walk)
    }
    fn commander_weapon(&mut self, trigger: bool, aim: bool, px: f64, py: f64) {
        crate::viewer::Viewer::commander_weapon(self, trigger, aim, px, py)
    }
    fn commander_holster(&mut self) -> bool {
        crate::viewer::Viewer::commander_holster(self)
    }
    fn commander_stance(&mut self, k: u8) {
        crate::viewer::Viewer::commander_stance(self, k)
    }
    fn rotate(&mut self, d: f64) {
        crate::viewer::Viewer::rotate(self, d)
    }
    fn pan(&mut self, dx: f64, dy: f64) {
        crate::viewer::Viewer::pan(self, dx, dy)
    }
    fn wheel(&mut self, delta: f64) -> bool {
        crate::viewer::Viewer::wheel(self, delta)
    }
    fn click(&mut self, px: f64, py: f64, now_ms: f64) -> String {
        crate::viewer::Viewer::click(self, px, py, now_ms)
    }
    fn select_box(&mut self, x0: f64, y0: f64, x1: f64, y1: f64, now_ms: f64) -> String {
        crate::viewer::Viewer::select_box(self, x0, y0, x1, y1, now_ms)
    }
    fn command(&mut self, px: f64, py: f64, now_ms: f64, run: bool) -> String {
        crate::viewer::Viewer::command(self, px, py, now_ms, run)
    }
    fn interact(&mut self) -> String {
        crate::viewer::Viewer::interact(self)
    }
    fn start_assault(&mut self, seed: u32) {
        crate::viewer::Viewer::start_assault(self, seed)
    }
    fn stop_assault(&mut self) {
        crate::viewer::Viewer::stop_assault(self)
    }
    fn launch(&mut self, now_ms: f64) {
        crate::viewer::Viewer::launch(self, now_ms)
    }
    fn follow(&mut self) {
        crate::viewer::Viewer::follow(self)
    }
    fn set_outline(&mut self, on: bool) {
        crate::viewer::Viewer::set_outline(self, on)
    }
    fn set_full(&mut self, on: bool) {
        crate::viewer::Viewer::set_full(self, on)
    }
    fn cycle_day_speed(&mut self, now_ms: f64) -> String {
        crate::viewer::Viewer::cycle_day_speed(self, now_ms)
    }
    fn cycle_army(&mut self) -> String {
        crate::viewer::Viewer::cycle_army(self)
    }
    fn cycle_stance(&mut self) -> String {
        crate::viewer::Viewer::cycle_stance(self)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Records every command; the scene is whatever the test sets.
    #[derive(Default)]
    struct Game {
        scene: String,
        log: Vec<String>,
        slung: bool,
    }

    impl Commands for Game {
        fn scene_name(&self) -> String {
            self.scene.clone()
        }
        fn set_scene(&mut self, name: &str) {
            self.scene = name.into();
            self.log.push(format!("scene {name}"));
        }
        fn move_commander(&mut self, x: f32, y: f32, sprint: bool) {
            if x != 0.0 || y != 0.0 || sprint {
                self.log.push(format!("move {x} {y} {sprint}"));
            }
        }
        fn commander_walk(&mut self, walk: bool) {
            if walk {
                self.log.push("walk".into());
            }
        }
        fn commander_weapon(&mut self, trigger: bool, aim: bool, px: f64, py: f64) {
            self.log.push(format!("weapon {trigger} {aim} {px} {py}"));
        }
        fn commander_holster(&mut self) -> bool {
            self.slung = !self.slung;
            self.slung
        }
        fn commander_stance(&mut self, k: u8) {
            self.log.push(format!("stance {k}"));
        }
        fn rotate(&mut self, d: f64) {
            self.log.push(format!("rotate {d:.2}"));
        }
        fn pan(&mut self, dx: f64, dy: f64) {
            self.log.push(format!("pan {dx} {dy}"));
        }
        fn wheel(&mut self, delta: f64) -> bool {
            self.log.push(format!("wheel {delta}"));
            true
        }
        fn click(&mut self, px: f64, py: f64, _: f64) -> String {
            self.log.push(format!("click {px} {py}"));
            "selected".into()
        }
        fn select_box(&mut self, x0: f64, y0: f64, x1: f64, y1: f64, _: f64) -> String {
            self.log.push(format!("box {x0} {y0} {x1} {y1}"));
            String::new()
        }
        fn command(&mut self, px: f64, py: f64, _: f64, run: bool) -> String {
            self.log.push(format!("command {px} {py} {run}"));
            "ordered".into()
        }
        fn interact(&mut self) -> String {
            self.log.push("interact".into());
            String::new()
        }
        fn start_assault(&mut self, _: u32) {
            self.log.push("assault on".into());
        }
        fn stop_assault(&mut self) {
            self.log.push("assault off".into());
        }
        fn launch(&mut self, _: f64) {
            self.log.push("launch".into());
        }
        fn follow(&mut self) {
            self.log.push("follow".into());
        }
        fn set_outline(&mut self, on: bool) {
            self.log.push(format!("outline {on}"));
        }
        fn set_full(&mut self, on: bool) {
            self.log.push(format!("full {on}"));
        }
        fn cycle_day_speed(&mut self, _: f64) -> String {
            "day x2".into()
        }
        fn cycle_army(&mut self) -> String {
            "army".into()
        }
        fn cycle_stance(&mut self) -> String {
            "stance".into()
        }
    }

    fn ground() -> (Controls, Game) {
        (Controls::new(false), Game { scene: "ground".into(), ..Default::default() })
    }

    #[test]
    fn on_foot_wasd_walks_the_commander_and_shift_sprints() {
        let (mut c, mut g) = ground();
        c.key(&mut g, "w", true, false, 0.0);
        c.key(&mut g, "Shift", true, false, 0.0);
        c.tick(&mut g, 0.016, 720.0, None);
        assert!(g.log.contains(&"move 0 1 true".to_string()), "{:?}", g.log);
        c.key(&mut g, "w", false, false, 0.0);
        g.log.clear();
        c.tick(&mut g, 0.016, 720.0, None);
        assert!(g.log.is_empty(), "standing still with only shift held: {:?}", g.log);
    }

    #[test]
    fn on_foot_left_selects_but_fires_with_the_rifle_up() {
        let (mut c, mut g) = ground();
        c.pointer(&mut g, 100.0, 50.0);
        assert_eq!(c.button(&mut g, Button::Left, true, 0.0).as_deref(), Some("selected"));
        c.button(&mut g, Button::Left, false, 0.0);
        g.log.clear();
        c.button(&mut g, Button::Right, true, 0.0);
        c.button(&mut g, Button::Left, true, 0.0);
        assert_eq!(g.log, vec!["weapon false true 100 50", "weapon true true 100 50"]);
        c.pointer(&mut g, 120.0, 60.0);
        assert_eq!(g.log.last().unwrap(), "weapon true true 120 60", "the aim follows the pointer");
        c.button(&mut g, Button::Right, false, 0.0);
        assert_eq!(g.log.last().unwrap(), "weapon false false 120 60", "lowering the rifle stops firing");
    }

    #[test]
    fn rifle_and_stance_keys_work_only_on_foot() {
        let (mut c, mut g) = ground();
        assert_eq!(c.key(&mut g, "g", true, false, 0.0).as_deref(), Some("Rifle slung"));
        c.key(&mut g, "c", true, false, 0.0);
        c.key(&mut g, "x", true, false, 0.0);
        assert_eq!(g.log, vec!["stance 1", "stance 2"]);
        g.scene = "planet".into();
        g.log.clear();
        c.key(&mut g, "c", true, false, 0.0);
        assert!(g.log.is_empty());
    }

    #[test]
    fn k_starts_and_calls_off_the_assault_and_repeats_are_ignored() {
        let (mut c, mut g) = ground();
        c.key(&mut g, "k", true, false, 0.0);
        c.key(&mut g, "k", true, true, 0.0);
        c.key(&mut g, "k", false, false, 0.0);
        assert_eq!(c.key(&mut g, "k", true, false, 0.0).as_deref(), Some("Training assault called off"));
        assert_eq!(g.log, vec!["assault on", "assault off"]);
    }

    #[test]
    fn away_from_the_ground_a_drag_pans_a_still_click_selects_and_right_orders() {
        let mut c = Controls::new(false);
        let mut g = Game { scene: "planet".into(), ..Default::default() };
        c.pointer(&mut g, 10.0, 10.0);
        c.button(&mut g, Button::Left, true, 0.0);
        c.pointer(&mut g, 11.0, 10.0);
        assert_eq!(c.button(&mut g, Button::Left, false, 0.0).as_deref(), Some("selected"), "a small wobble still clicks");
        g.log.clear();
        c.button(&mut g, Button::Left, true, 0.0);
        c.pointer(&mut g, 30.0, 10.0);
        c.pointer(&mut g, 40.0, 12.0);
        assert_eq!(c.button(&mut g, Button::Left, false, 0.0), None);
        assert_eq!(g.log, vec!["pan 19 0", "pan 10 2"]);
        c.key(&mut g, "shift", true, false, 0.0);
        assert_eq!(c.button(&mut g, Button::Right, true, 0.0).as_deref(), Some("ordered"));
        assert_eq!(g.log.last().unwrap(), "command 40 12 true", "shift runs");
    }

    #[test]
    fn shift_drag_draws_a_selection_box() {
        let mut c = Controls::new(false);
        let mut g = Game { scene: "planet".into(), ..Default::default() };
        c.key(&mut g, "shift", true, false, 0.0);
        c.pointer(&mut g, 5.0, 6.0);
        c.button(&mut g, Button::Left, true, 0.0);
        c.pointer(&mut g, 50.0, 60.0);
        assert_eq!(c.selection_box(), Some((5.0, 6.0, 50.0, 60.0)));
        c.button(&mut g, Button::Left, false, 0.0);
        assert_eq!(g.log, vec!["box 5 6 50 60"]);
        assert_eq!(c.selection_box(), None);
    }

    #[test]
    fn the_gamepad_walks_turns_and_works_the_rifle() {
        let (mut c, mut g) = ground();
        let pad = Pad { left: [0.0, 0.9], right: [1.0, 0.0], aim: 1.0, fire: 1.0, sprint: true };
        c.tick(&mut g, 0.1, 720.0, Some(pad));
        assert!(g.log.contains(&"rotate 0.15".to_string()), "{:?}", g.log);
        assert!(g.log.iter().any(|l| l.starts_with("move 0 0.9 true")), "{:?}", g.log);
        assert!(g.log.iter().any(|l| l.starts_with("weapon true true")), "{:?}", g.log);
        g.log.clear();
        c.tick(&mut g, 0.1, 720.0, Some(Pad { left: [0.1, -0.1], ..Default::default() }));
        assert!(g.log.iter().any(|l| l.starts_with("weapon false false")), "releasing the triggers lowers the rifle: {:?}", g.log);
        assert!(!g.log.iter().any(|l| l.starts_with("move")), "the stick's dead zone: {:?}", g.log);
    }

    #[test]
    fn scene_keys_need_debug() {
        let (mut c, mut g) = ground();
        c.key(&mut g, "3", true, false, 0.0);
        assert_eq!(g.scene, "ground");
        let mut c = Controls::new(true);
        c.key(&mut g, "3", true, false, 0.0);
        assert_eq!(g.scene, "planet");
    }
}
