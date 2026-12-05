//! Buttons from `gizlet-device-input`: the keyboard, raylib's gamepads and, on
//! Gizlet OS, the handheld's own evdev devices, resolved through the player's
//! mapping (`GIZLET_INPUT_CONFIG`), the defaults and Gizlet OS's A/B setting
//! (`GIZLET_SWAP_AB`), and turned into the presses the screens read.
//!
//! Default keyboard: arrows or WASD move; Space, Enter or K is A; Backspace or
//! J is B; I is X; U is Y; Q is L; E is R; O is Select; P is Start. The left
//! stick steps menus like the D-pad and also reaches the drawing pen as an
//! analog `stick`.

use gizlet_device_input::{self as device, Button, Frame, InputConfig, BUTTONS};

const DIRS: [Button; 4] = [Button::Up, Button::Down, Button::Left, Button::Right];

/// The left stick also steps menus past this deflection, and never inside
/// the configured dead zone.
const STEER: f32 = 0.6;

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

pub struct Controls {
    input: device::Input,
    cur: [bool; BUTTONS],
    prev: [bool; BUTTONS],
    /// Buttons pressed since the previous poll, including taps released before it.
    taps: [bool; BUTTONS],
    held: [f32; 4],
    repeat: [bool; 4],
    dpad: [bool; 4],
    dpad_prev: [bool; 4],
    stick: (f32, f32),
}

impl Default for Controls {
    fn default() -> Controls {
        Controls::new()
    }
}

impl Controls {
    pub fn new() -> Controls {
        Controls::with_config(InputConfig::load())
    }

    pub fn with_config(config: InputConfig) -> Controls {
        Controls {
            input: device::Input::new(config),
            cur: [false; BUTTONS],
            prev: [false; BUTTONS],
            taps: [false; BUTTONS],
            held: [0.0; 4],
            repeat: [false; 4],
            dpad: [false; 4],
            dpad_prev: [false; 4],
            stick: (0.0, 0.0),
        }
    }

    /// Whether the controllers' A and B buttons are swapped (as Gizlet OS's
    /// `GIZLET_SWAP_AB=1` applies when no `GIZLET_INPUT_CONFIG` file is used),
    /// so button badges follow the physical face letters.
    pub fn swap_ab(&self) -> bool {
        if self.input.config.from_file {
            return false;
        }
        let (Some(east), Some(south)) = (device::position_index("east"), device::position_index("south")) else {
            return false;
        };
        let a = &self.input.config.gamepad[Button::A as usize];
        let b = &self.input.config.gamepad[Button::B as usize];
        a.contains(&south) && !a.contains(&east) && b.contains(&east) && !b.contains(&south)
    }

    pub fn poll(&mut self, dt: f32, time: f64) {
        let frame = self.input.read(time, false);
        self.apply(&frame, dt);
    }

    fn apply(&mut self, frame: &Frame, dt: f32) {
        self.dpad_prev = self.dpad;
        for (i, d) in DIRS.iter().enumerate() {
            self.dpad[i] = frame.mapped.down(*d);
        }
        self.stick = frame.mapped.sticks[0];
        let mut buttons = frame.mapped.buttons;
        let steer = STEER.max(self.input.config.deadzone[0]);
        let (x, y) = frame.mapped.raw[0];
        if y < -steer {
            buttons[Button::Up as usize] = true;
        }
        if y > steer {
            buttons[Button::Down as usize] = true;
        }
        if x < -steer {
            buttons[Button::Left as usize] = true;
        }
        if x > steer {
            buttons[Button::Right as usize] = true;
        }
        self.prev = self.cur;
        self.cur = buttons;
        self.taps = frame.presses;
        for (i, d) in DIRS.iter().enumerate() {
            let idx = *d as usize;
            if self.taps[idx] {
                self.held[i] = 0.0;
            }
            (self.held[i], self.repeat[i]) = repeat(self.held[i], self.cur[idx], dt);
        }
    }

    fn pressed(&self, b: Button) -> bool {
        (self.cur[b as usize] && !self.prev[b as usize]) || self.taps[b as usize]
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
            nudge: std::array::from_fn(|i| (self.dpad[i] && !self.dpad_prev[i]) || self.taps[DIRS[i] as usize]),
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
    use super::{repeat, Controls};
    use gizlet_device_input::{self as device, Button, Frame, InputConfig, Pad, Raw};

    fn frame(config: &InputConfig, keys: &[&str], pads: &[Pad]) -> Frame {
        let mut raw = Raw::default();
        for key in keys {
            raw.set_key(key);
        }
        raw.pads.extend_from_slice(pads);
        Frame { mapped: config.resolve(&raw), ..Frame::default() }
    }

    #[test]
    fn the_dpad_nudges_once_per_press_but_the_stick_does_not() {
        let config = InputConfig::default();
        let mut c = Controls::with_config(config.clone());
        let mut pad = Pad::default();
        pad.buttons[device::position_index("dpad_left").unwrap()] = true;
        let f = frame(&config, &[], &[pad]);
        c.apply(&f, 0.016);
        assert_eq!(c.input().nudge, [false, false, true, false]);
        c.apply(&f, 0.016);
        assert_eq!(c.input().nudge, [false; 4]);
        assert!(c.input().dpad[2]);

        let mut stick_pad = Pad::default();
        stick_pad.axes[0] = 0.9;
        c.apply(&frame(&config, &[], &[stick_pad]), 0.016);
        let i = c.input();
        assert!(i.right && i.nudge == [false; 4] && i.stick.0 > 0.8);
    }

    #[test]
    fn a_stick_inside_a_large_dead_zone_does_not_steer_or_move_the_pen() {
        let config = InputConfig::parse(r#"{"version":1,"sticks":{"left":{"deadzone":0.75}}}"#).unwrap();
        let mut c = Controls::with_config(config.clone());
        let mut pad = Pad::default();
        pad.axes[0] = 0.65;
        c.apply(&frame(&config, &[], &[pad]), 0.016);
        let i = c.input();
        assert!(!i.right && i.stick == (0.0, 0.0));
        pad.axes[0] = 0.85;
        c.apply(&frame(&config, &[], &[pad]), 0.016);
        let i = c.input();
        assert!(i.right && i.stick.0 > 0.0);
    }

    #[test]
    fn custom_config_rebinds_keys_and_drops_reserved_keys() {
        let config =
            InputConfig::parse(r#"{"version":1,"keyboard":{"a":["KeyA","Escape"],"b":["KeyK"],"select":["Tab"]}}"#)
                .unwrap();
        let mut c = Controls::with_config(config.clone());
        c.apply(&frame(&config, &["KeyK"], &[]), 0.016);
        assert!(c.input().b && !c.input().a);
        c.apply(&frame(&config, &["Space", "Escape", "Tab", "ControlLeft", "AltLeft", "MetaLeft"], &[]), 0.016);
        let i = c.input();
        assert!(!i.a && !i.b && !i.select);
        // Select had only a reserved key, so it keeps its default (KeyO).
        c.apply(&frame(&config, &["KeyO"], &[]), 0.016);
        assert!(c.input().select);
    }

    #[test]
    fn default_keys_use_o_for_select_and_exclude_escape_and_tab() {
        let config = InputConfig::default();
        let mut c = Controls::with_config(config.clone());
        c.apply(&frame(&config, &["Escape", "Tab", "F1", "ShiftLeft"], &[]), 0.016);
        let i = c.input();
        assert!(!i.a && !i.b && !i.select && !i.start);
        c.apply(&frame(&config, &["KeyO", "KeyP"], &[]), 0.016);
        let i = c.input();
        assert!(i.select && i.start);
    }

    #[test]
    fn swapping_a_and_b_swaps_controllers_and_badge_flag_unless_from_file() {
        let mut swapped = InputConfig::default();
        swapped.swap_ab(true);
        let mut c = Controls::with_config(swapped.clone());
        assert!(c.swap_ab());
        let mut east = Pad::default();
        east.buttons[device::position_index("east").unwrap()] = true;
        c.apply(&frame(&swapped, &[], &[east]), 0.016);
        assert!(c.input().b && !c.input().a);

        // A config file decides A and B itself, so swap_ab does not flip it.
        let mut from_file = InputConfig::parse(r#"{"version":1}"#).unwrap();
        from_file.swap_ab(true);
        let mut c = Controls::with_config(from_file.clone());
        assert!(!c.swap_ab());
        c.apply(&frame(&from_file, &[], &[east]), 0.016);
        assert!(c.input().a && !c.input().b);
    }

    #[test]
    fn quick_taps_between_polls_press_and_nudge_once() {
        let mut c = Controls::with_config(InputConfig::default());
        let mut f = Frame::default();
        f.presses[Button::A as usize] = true;
        f.presses[Button::Right as usize] = true;
        c.apply(&f, 0.016);
        let i = c.input();
        assert!(i.a && i.right && i.nudge == [false, false, false, true] && i.dpad == [false; 4]);
        c.apply(&Frame::default(), 0.016);
        let i = c.input();
        assert!(!i.a && !i.right && i.nudge == [false; 4]);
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
