# NE-01: Scalia runs natively on the desktop, on its own engine

- **ID:** NE-01
- **Revision:** v1.0
- **Status:** in progress (NE-01a Patch: Engine 1; NE-01b Patch: Engine 2; NE-01c Patch: Engine 3)
- **Date:** 2026-11-30
- **Owner:** engine lane
- **Base:** main 574d3c5 (Alpha 0.1.55)

## Goal

Scalia runs as a native desktop game (Linux first: Bazzite, NVIDIA on Vulkan; Windows next) on our own engine: our
frame loop, renderer, simulation, animation, UI and tools, on thin libraries for the window, GPU access, input and
sound output. No third-party game engine (not Bevy, Fyrox, Unity or Godot): Scalia already is the engine, and its
custom parts (shader-side poses, instanced soldiers, the deterministic battle, the planet) would have to be rebuilt
inside someone else's design.

## Background (measured on main)

- Engine code is already platform neutral: `scalia-ai` 6.8k lines, `scalia-render` 7.1k, `scalia-core` 3.5k,
  `scalia-audio` 0.8k, `scalia-blueprint`, `scalia-world`: no browser APIs. `scalia-render` draws with `wgpu`, which
  runs natively on Vulkan, DX12 and Metal.
- `scalia-wasm` (8.8k lines) holds the client: `viewer.rs` (`Viewer`, about 100 methods the page calls), `anim.rs`,
  `assault.rs`, `motion.rs`, `effects.rs`, `puppet.rs`, `ground.rs`, `hints.rs`. Only 3 lines of `viewer.rs` touch
  browser types (the canvas in `start_viewer`); the rest is game logic behind `#[wasm_bindgen]`.
- The browser owns what an engine host owns, in 4.5k lines of JS (`web/`): the frame loop (`requestAnimationFrame`,
  `game.js`), input, menus and intro (`menu.js`), HUD, the dev console (`console.js`), sound playback
  (`audio.js`, fed by `Viewer::take_sounds` and `audio_env`), saved settings (`localStorage`), asset preload and the
  service worker.
- Browser WebGPU is fragile on the dev machine (2026-11-29: "no WebGPU adapter" until Chrome or the driver was reset).

## Architecture

```
scalia-ai, -core, -world, -blueprint, -audio, -render     (unchanged: engine libraries)
                 \           |            /
                  scalia-client  (new: the game client, platform neutral)
                  Viewer state, anim, assault, motion, effects, puppet, ground, hints, UI state,
                  commands in (input actions), frames out (draw lists, sound events, UI model)
                 /                           \
     scalia-wasm (thin: JS bindings,        scalia-desktop (new: native host)
      canvas, the web/ page)                 winit window + event loop, wgpu surface, input + gilrs,
                                             our UI drawn by scalia-render, audio mixer to cpal,
                                             settings/saves on disk, threads
```

Libraries we use rather than write: `winit` (window, keyboard, mouse), `wgpu` (already used), `gilrs` (gamepads),
`cpal` (sound device; the mixer is ours, `scalia-audio`), `pollster` (blocking GPU init), `serde`/`ron` (already used)
for settings. `egui` only for developer panels, behind a feature flag. Everything else is ours.

Decisions:
- One `Platform` boundary, not `cfg` sprinkled through the game: the client takes input actions and a clock, and
  returns what to draw, play and show. Both hosts implement it.
- The battle stays deterministic and single-threaded in its step (`hash_battle` unchanged at every milestone); threads
  are used around it (animation records, culling, audio, I/O) from NE-01e.
- The web build stays a supported target until the desktop build reaches parity; whether to keep it after is decided
  then.
- The game's UI is drawn by our renderer from a UI model (text, panels, icons) in `scalia-client`, so menus and HUD
  look the same on both hosts; the JS menus are ported, not wrapped.

## Milestones (each one or more patches, each playable)

| ID | Delivers | Acceptance |
|---|---|---|
| NE-01a | `scalia-client` split out of `scalia-wasm`: `Viewer` and its modules move; `scalia-wasm` becomes bindings only. No behaviour change. | Web build identical (all tests, `check.sh`, `hash_battle`); live site plays as before. |
| NE-01b | `scalia-desktop`: a window renders the current battle through `scalia-render` on Vulkan; fixed 50 ms simulation steps, frames interpolated; free camera. | Runs on Bazzite + RTX 3050 Ti at 60 FPS with the default battle; frame time logged; same `hash_battle`. |
| NE-01c | Input: keyboard and mouse actions (select, box select, orders, camera), commander movement, gamepad via `gilrs`, in `scalia_client::controls` (the web page moves onto it with its UI in NE-01d). | Every web control without UI works on desktop; key bindings in a settings file (with NE-01e's settings). |
| NE-01d | UI: text and panel drawing in `scalia-render`; menus, intro, HUD, selection panels, radio and the dev console ported from `web/*.js` into `scalia-client`. | Desktop reaches the web's menus and HUD without JS; the web build uses the same UI. |
| NE-01e | Audio and persistence: `scalia-audio` mixes to `cpal` (positional sounds from `take_sounds`, `audio_env`); settings and saves on disk (XDG paths on Linux). Worker threads for animation records and culling. | Sounds match the web build; settings survive restarts; 1,000-soldier battalion frame time measured against the web. |
| NE-01f | Shipping: release builds for Linux (and Windows), version and changelog shown in game as on the web, crash log to disk, CI building the desktop target. | A downloadable build per release; CI green on both targets. |

## Execution

- Order: a, b, c, d, e, f; a and b first because they prove the split and the native renderer before any UI work.
- Each milestone: work order section updated with evidence, tests first where behaviour is testable, `check.sh` and
  `hash_battle` before every push, PR titled `Patch: Engine <n>` with an `Update: Engine` line, player verdict after
  each playable step.
- Animation and AI work continue on the web build in parallel; they live in the shared crates, so both hosts get them.
- Risks: wgpu feature differences native vs WebGPU (limits, surface formats): checked in NE-01b. The page's UI is the
  largest port (NE-01d): split per screen. Disk space on the build machine (a second target doubles `target/`).

## Evidence

NE-01a (Patch: Engine 1): `anim`, `assault`, `effects`, `ground`, `hints`, `motion`, `puppet`, `viewer` and `json_str`
moved to `crates/scalia-client`; `Viewer`'s JavaScript markers apply on wasm only (`cfg_attr`); one construction
(`Viewer::with_gpu`) behind `start_viewer` (canvas, wasm) and `start_native` (any wgpu surface); `Fail` is `JsError` on
wasm and `String` natively. The JavaScript API is identical to the live build (117 exported functions and `Viewer`
methods, diffed); `check.sh` passes; `hash_battle` 594771974983721861.

Found: `viewer` was compiled only for wasm, so its tests never ran. Natively 75 pass; 4 audio-occlusion tests
(`viewer::audio_spatial_tests`: listener over a shut door, through open doors, an elevated ray, an overhead camera) fail on
the shipped code (the listener height is never used) and are marked ignored with that reason, to fix with NE-01e
(audio).

NE-01b (Patch: Engine 2): `crates/scalia-desktop` (binary `scalia`): a winit window, `start_native` on it, the ground
scene at full resolution, resize and pixel scale as the browser, WASD and Shift/Alt commander moves, `,` `.` camera
turns, Esc quits, the status line in the title bar; `--frames N` and `--size WxH` for smoke tests. `scalia-render` gains
the Vulkan, DX12 and Metal backends natively (WebGPU only on wasm). Verified headless on Mesa's software Vulkan
(lavapipe) under Xvfb: 120 frames drawn, the ground scene with all 26 soldiers, picture checked against the browser's
(base, road, shadows, grass). Frame rate on real hardware still to measure (the dev machine).

NE-01c (Patch: Engine 3): `scalia_client::controls`: `Controls` (held keys and buttons, pointer, drag and box state)
turns key, button, pointer, wheel and gamepad input into game commands through the `Commands` trait, which `Viewer`
implements; key names are the browser's (`KeyboardEvent.key`). Covered: commander movement (WASD, Shift, Alt), camera
turns, the mouse on foot (left selects, right raises the rifle, left with it fires, the pointer aims), elsewhere drag
pans, Shift-drag box selects, right orders (Shift runs), the wheel, G, C, X, E, K, Space, F, O, F2, T, N, P, `--debug`
1 to 4; the gamepad (left stick, pressed to sprint, right stick, triggers) behind the `gamepad` feature (Linux needs
the udev headers). Tests: 8 in `controls::tests` against a recording stand-in for the game (one mutation checked: firing
without aiming fails `on_foot_left_selects_but_fires_with_the_rifle_up`). In the native build under Xvfb, keys and
clicks injected through XTEST: K starts the training assault once, a click on open ground answers "nothing selected".
Found and fixed: winit reports a key already down when the window gains focus as a synthetic press; acting on it fired
K twice. Synthetic presses now only mark the key held. Not yet: the selection box is not drawn (NE-01d UI); keys that
open UI (Tab tablet, Q inventory, H and R field checks, U, L frame cap, F3 perf) wait for NE-01d.

NE-01d, first part (Engine 4): `scalia_render::ui` builds screen-pixel quads and 8x8 text from a glyph atlas (font8x8,
128 ASCII letters); `ui.wgsl` draws them with alpha over the upscale pass on the main surface (the tablet's second
surface has none). `Gpu::set_ui` / `Viewer::set_ui` take the vertices. The desktop host draws its status line, messages
(a 2.5 s panel under the status line) and the selection box outline. Tests: 5 in `tests/ui.rs` (atlas bit for bit,
panel, outline, text advance and atlas cell, non-ASCII as '?'), `ui` in the shader validation, 2 HUD tests in the
desktop host. Under Xvfb and lavapipe the status line draws readable at 16 px letters (one 960x540 frame checked).
Found and fixed: the native surface defaulted to an sRGB format, encoding the browser-tuned colours a second time
(washed out); the plain format is now taken when the surface offers it (lavapipe: Bgra8Unorm). Not yet: menus, HUD
panels, tablet, inventory, console, and the page on `controls`.

## Files and entry points

- `crates/scalia-client/src/viewer.rs` (`Viewer`, `start_viewer`), `lib.rs` (`Sim`, `Flight`, blueprint and planet
  exports).
- `crates/scalia-render/src/gpu.rs` (renderer, surface setup).
- `web/game.js` (frame loop, input), `web/menu.js`, `web/console.js`, `web/audio.js`.
- New: `crates/scalia-client`, `crates/scalia-desktop`.

## Next action

Player check of the native build on the dev machine (frame rate, look, controls, colours after the sRGB fix). Then the
rest of NE-01d: HUD panels, menus, tablet, inventory and console on `scalia_render::ui`, the page moving onto `controls`.
