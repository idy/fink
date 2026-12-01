//! Buttons from the keyboard, raylib's gamepads and, on Gizlet OS, the
//! handheld's own evdev devices, merged into one pad each frame and turned
//! into the presses the screens read. Adapted from The Little Prince
//! (MIT, see `third_party/little-prince-LICENSE.txt`).
//!
//! Keyboard: arrows or WASD move; Space, Enter or K is A; Backspace, Esc or J
//! is B; I is X; U is Y; Q is L; E is R; P is Start; Tab is Select. The left
//! stick steps menus like the D-pad and also reaches the drawing pen as an
//! analog `stick`.

use raylib_sys::{self as ffi, GamepadAxis as Axis, GamepadButton as G, KeyboardKey as K};

/// A physical button. Face buttons are named by position, Nintendo style:
/// A right, B bottom, X top, Y left.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(not(all(target_os = "linux", feature = "gizlet-os")), allow(dead_code))]
pub enum Button {
    Up,
    Down,
    Left,
    Right,
    A,
    B,
    X,
    Y,
    L1,
    R1,
    L2,
    R2,
    Select,
    Start,
    Home,
    L3,
    R3,
    VolumeUp,
    VolumeDown,
    Power,
}

pub const BUTTONS: usize = 20;

/// The physical state of the controls this frame.
#[derive(Clone, Default)]
pub struct RawPad {
    pub buttons: [bool; BUTTONS],
    /// Left X/Y and right X/Y in -1..1, then the left and right triggers in 0..1.
    pub axes: [f32; 6],
}

impl RawPad {
    pub fn set(&mut self, b: Button) {
        self.buttons[b as usize] = true;
    }

    /// Keeps the strongest deflection reported for this axis.
    pub fn merge_axis(&mut self, slot: usize, value: f32) {
        let axis = &mut self.axes[slot];
        if value.abs() > axis.abs() {
            *axis = value;
        }
    }
}

const KEYS: [(K, Button); 21] = [
    (K::KEY_UP, Button::Up),
    (K::KEY_W, Button::Up),
    (K::KEY_DOWN, Button::Down),
    (K::KEY_S, Button::Down),
    (K::KEY_LEFT, Button::Left),
    (K::KEY_A, Button::Left),
    (K::KEY_RIGHT, Button::Right),
    (K::KEY_D, Button::Right),
    (K::KEY_SPACE, Button::A),
    (K::KEY_ENTER, Button::A),
    (K::KEY_K, Button::A),
    (K::KEY_BACKSPACE, Button::B),
    (K::KEY_ESCAPE, Button::B),
    (K::KEY_J, Button::B),
    (K::KEY_I, Button::X),
    (K::KEY_U, Button::Y),
    (K::KEY_P, Button::Start),
    (K::KEY_TAB, Button::Select),
    (K::KEY_E, Button::R1),
    (K::KEY_L, Button::R1),
    (K::KEY_Q, Button::L1),
];

const PAD: [(G, Button); 12] = [
    (G::GAMEPAD_BUTTON_LEFT_FACE_UP, Button::Up),
    (G::GAMEPAD_BUTTON_LEFT_FACE_DOWN, Button::Down),
    (G::GAMEPAD_BUTTON_LEFT_FACE_LEFT, Button::Left),
    (G::GAMEPAD_BUTTON_LEFT_FACE_RIGHT, Button::Right),
    (G::GAMEPAD_BUTTON_RIGHT_FACE_RIGHT, Button::A),
    (G::GAMEPAD_BUTTON_RIGHT_FACE_DOWN, Button::B),
    (G::GAMEPAD_BUTTON_RIGHT_FACE_UP, Button::X),
    (G::GAMEPAD_BUTTON_RIGHT_FACE_LEFT, Button::Y),
    (G::GAMEPAD_BUTTON_LEFT_TRIGGER_1, Button::L1),
    (G::GAMEPAD_BUTTON_RIGHT_TRIGGER_1, Button::R1),
    (G::GAMEPAD_BUTTON_MIDDLE_LEFT, Button::Select),
    (G::GAMEPAD_BUTTON_MIDDLE_RIGHT, Button::Start),
];

const DIRS: [Button; 4] = [Button::Up, Button::Down, Button::Left, Button::Right];

/// Menu auto-repeat for one direction: how long it has now been held, and
/// whether it repeats this frame. It repeats only while still held, first
/// after 0.38 s and then every 0.11 s.
fn repeat(held: f32, down: bool, dt: f32) -> (f32, bool) {
    const FIRST: f32 = 0.38;
    const EVERY: f32 = 0.11;
    if !down {
        return (0.0, false);
    }
    let now = held + dt;
    let fires = held >= FIRST && ((held - FIRST) / EVERY).floor() != ((now - FIRST) / EVERY).floor();
    (now, fires)
}

/// What the screens read each frame: a direction stepped (pressed or
/// repeating) and the buttons pressed this frame, after the A/B swap.
#[derive(Clone, Copy, Default, Debug, PartialEq)]
pub struct Input {
    pub up: bool,
    pub down: bool,
    pub left: bool,
    pub right: bool,
    pub a: bool,
    pub b: bool,
    pub x: bool,
    pub y: bool,
    pub l: bool,
    pub r: bool,
    pub start: bool,
    pub select: bool,
    /// The left stick in -1..1 after a dead zone, y down.
    pub stick: (f32, f32),
    /// D-pad directions (not the stick) pressed this frame and held now:
    /// up, down, left, right.
    pub nudge: [bool; 4],
    pub dpad: [bool; 4],
    /// On a desktop, where the mouse points on the canvas once it has moved,
    /// and whether its left button was pressed this frame.
    pub pointer: Option<(f32, f32)>,
    pub click: bool,
    /// Any button or direction at all, to skip animations.
    pub any: bool,
}

/// The stick's dead zone, as a fraction of full deflection.
const DEAD: f32 = 0.18;

fn dead_zone(x: f32, y: f32) -> (f32, f32) {
    let m = x.hypot(y);
    if m <= DEAD {
        return (0.0, 0.0);
    }
    let k = ((m - DEAD) / (1.0 - DEAD)).min(1.0) / m;
    (x * k, y * k)
}

pub struct Controls {
    cur: [bool; BUTTONS],
    prev: [bool; BUTTONS],
    held: [f32; 4],
    repeat: [bool; 4],
    dpad: [bool; 4],
    dpad_prev: [bool; 4],
    stick: (f32, f32),
    swap_ab: bool,
    #[cfg(all(target_os = "linux", feature = "gizlet-os"))]
    evdev: crate::evdev::Evdev,
}

impl Controls {
    pub fn new() -> Controls {
        Controls {
            cur: [false; BUTTONS],
            prev: [false; BUTTONS],
            held: [0.0; 4],
            repeat: [false; 4],
            dpad: [false; 4],
            dpad_prev: [false; 4],
            stick: (0.0, 0.0),
            swap_ab: std::env::var("GIZLET_SWAP_AB").is_ok_and(|v| v == "1"),
            #[cfg(all(target_os = "linux", feature = "gizlet-os"))]
            evdev: crate::evdev::Evdev::default(),
        }
    }

    pub fn swap_ab(&self) -> bool {
        self.swap_ab
    }

    #[cfg_attr(not(all(target_os = "linux", feature = "gizlet-os")), allow(unused_variables))]
    pub fn poll(&mut self, dt: f32, time: f64) {
        let mut pad = RawPad::default();
        unsafe {
            for (k, b) in KEYS {
                if ffi::IsKeyDown(k as i32) {
                    pad.set(b);
                }
            }
        }
        #[cfg(all(target_os = "linux", feature = "gizlet-os"))]
        let handheld = {
            self.evdev.poll(time);
            self.evdev.state(&mut pad)
        };
        #[cfg(not(all(target_os = "linux", feature = "gizlet-os")))]
        let handheld = false;
        if !handheld {
            unsafe {
                for g in 0..4 {
                    if !ffi::IsGamepadAvailable(g) {
                        continue;
                    }
                    for (gb, b) in PAD {
                        if ffi::IsGamepadButtonDown(g, gb as i32) {
                            pad.set(b);
                        }
                    }
                    pad.merge_axis(0, ffi::GetGamepadAxisMovement(g, Axis::GAMEPAD_AXIS_LEFT_X as i32));
                    pad.merge_axis(1, ffi::GetGamepadAxisMovement(g, Axis::GAMEPAD_AXIS_LEFT_Y as i32));
                }
            }
        }
        if self.swap_ab {
            pad.buttons.swap(Button::A as usize, Button::B as usize);
        }
        self.apply(pad, dt);
    }

    fn apply(&mut self, mut pad: RawPad, dt: f32) {
        self.dpad_prev = self.dpad;
        for (i, d) in DIRS.iter().enumerate() {
            self.dpad[i] = pad.buttons[*d as usize];
        }
        let (x, y) = (pad.axes[0], pad.axes[1]);
        self.stick = dead_zone(x, y);
        if y < -0.6 {
            pad.set(Button::Up);
        }
        if y > 0.6 {
            pad.set(Button::Down);
        }
        if x < -0.6 {
            pad.set(Button::Left);
        }
        if x > 0.6 {
            pad.set(Button::Right);
        }
        self.prev = self.cur;
        self.cur = pad.buttons;
        for (i, d) in DIRS.iter().enumerate() {
            (self.held[i], self.repeat[i]) = repeat(self.held[i], self.cur[*d as usize], dt);
        }
    }

    fn pressed(&self, b: Button) -> bool {
        self.cur[b as usize] && !self.prev[b as usize]
    }

    fn nav(&self, b: Button) -> bool {
        self.pressed(b) || DIRS.iter().position(|d| *d == b).is_some_and(|i| self.repeat[i])
    }

    pub fn input(&self) -> Input {
        let mut i = Input {
            up: self.nav(Button::Up),
            down: self.nav(Button::Down),
            left: self.nav(Button::Left),
            right: self.nav(Button::Right),
            a: self.pressed(Button::A),
            b: self.pressed(Button::B),
            x: self.pressed(Button::X),
            y: self.pressed(Button::Y),
            l: self.pressed(Button::L1),
            r: self.pressed(Button::R1),
            start: self.pressed(Button::Start),
            select: self.pressed(Button::Select),
            stick: self.stick,
            nudge: std::array::from_fn(|i| self.dpad[i] && !self.dpad_prev[i]),
            dpad: self.dpad,
            pointer: None,
            click: false,
            any: false,
        };
        i.any = i.up || i.down || i.left || i.right || i.a || i.b || i.x || i.y || i.l || i.r || i.start;
        i
    }
}

#[cfg(test)]
mod tests {
    use super::{dead_zone, repeat, Button, Controls, RawPad};

    #[test]
    fn the_stick_has_a_dead_zone_and_reaches_full_deflection() {
        assert_eq!(dead_zone(0.1, -0.1), (0.0, 0.0));
        let (x, y) = dead_zone(1.0, 0.0);
        assert!((x - 1.0).abs() < 1e-5 && y == 0.0);
        let (x, _) = dead_zone(0.59, 0.0);
        assert!((x - 0.5).abs() < 1e-5);
    }

    #[test]
    fn the_dpad_nudges_once_per_press_but_the_stick_does_not() {
        let mut c = Controls::new();
        let mut pad = RawPad::default();
        pad.set(Button::Left);
        c.apply(pad.clone(), 0.016);
        assert_eq!(c.input().nudge, [false, false, true, false]);
        c.apply(pad, 0.016);
        assert_eq!(c.input().nudge, [false; 4]);
        assert!(c.input().dpad[2]);
        let mut pad = RawPad::default();
        pad.merge_axis(0, 0.9);
        c.apply(pad, 0.016);
        let i = c.input();
        assert!(i.right && i.nudge == [false; 4] && i.stick.0 > 0.8);
    }

    #[test]
    fn idle_controller_keeps_the_active_stick() {
        let mut pad = RawPad::default();
        pad.merge_axis(0, -0.7);
        pad.merge_axis(0, 0.0);
        assert_eq!(pad.axes[0], -0.7);
        pad.merge_axis(0, 0.9);
        assert_eq!(pad.axes[0], 0.9);
    }

    fn run(frames: usize) -> (usize, bool) {
        let (mut held, mut n) = (0.0, 0);
        for _ in 0..frames {
            let (h, fires) = repeat(held, true, 1.0 / 60.0);
            held = h;
            n += fires as usize;
        }
        (n, repeat(held, false, 1.0 / 60.0).1)
    }

    #[test]
    fn repeats_while_held_only() {
        assert_eq!(run(20).0, 0, "no repeat before 0.38 s");
        let (n, on_release) = run(60);
        assert!((5..=6).contains(&n), "about one repeat per 0.11 s after 0.38 s, got {n}");
        assert!(!on_release, "releasing a held direction must not step the cursor");
    }
}
