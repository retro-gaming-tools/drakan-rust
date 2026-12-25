//! DirectInput: the system mouse and keyboard, read by polling.
//!
//! The state comes from the same input the window's messages are made from, so
//! the mouse, the keyboard, a controller and scripted steps all reach a game
//! that never looks at its messages. Only `GetDeviceState` is here: buffered
//! data and event notification stop with their names when a game asks.

use super::ddraw::{build_vtable, object, Method};
use crate::cpu::{Cpu, GuestFn};
use std::collections::HashMap;
use std::time::{Duration, Instant};

const DI_OK: u32 = 0;
const DIERR_DEVICE_NOT_REGISTERED: u32 = 0x8004_0154;
const PRESSED: u8 = 0x80;
/// A press lasts at least this long, so a game that polls sees a click or a
/// scripted key whose release came in the same moment.
const SHORTEST_PRESS: Duration = Duration::from_millis(60);
const KEYS: usize = 256;
/// Ids for `set`: keys by their DirectInput code, then the mouse buttons.
const FIRST_BUTTON: usize = KEYS;
const BUTTONS: usize = 4;

const WM_KEYDOWN: u32 = 0x100;
const WM_KEYUP: u32 = 0x101;
const WM_LBUTTONDOWN: u32 = 0x201;
const WM_LBUTTONUP: u32 = 0x202;
const WM_RBUTTONDOWN: u32 = 0x204;
const WM_RBUTTONUP: u32 = 0x205;
const WM_MBUTTONDOWN: u32 = 0x207;
const WM_MBUTTONUP: u32 = 0x208;
const WM_MOUSEWHEEL: u32 = 0x20a;
const WM_XBUTTONDOWN: u32 = 0x20b;
const WM_XBUTTONUP: u32 = 0x20c;
/// The wheel's place in buffered data and in a DIMOUSESTATE.
const MOUSE_Z: u32 = 8;
/// The mouse as a DIMOUSESTATE holds it: x, y and the wheel, and the left,
/// right, middle and first side button. Drakan binds all of them.
const MOUSE_AXES: u32 = 3;

#[derive(Clone, Copy, PartialEq)]
enum Device {
    Mouse,
    Keyboard,
    Joystick,
}

/// The controller as a DirectInput joystick: the system devices' GUID
/// pattern with a first word of our own.
const JOYSTICK_GUID: u32 = 0x6f1d_2b70;
const JOYSTICK_TYPE: u32 = 4;
/// DIJOYSTATE: six axes and two sliders (centred at 0x8000 in the default
/// range 0..0xffff), four POV hats, 32 buttons.
const JOYSTICK_STATE: u32 = 80;
const JOYSTICK_POV: u32 = 0x20;
const JOYSTICK_BUTTONS: u32 = 0x30;
const JOYSTICK_BUTTON_COUNT: usize = 16;
const CENTRE: u32 = 0x8000;
const POV_CENTRE: u32 = 0xffff;
/// The buttons that click while the controller is a mouse: A, B and the
/// triggers (`gamepad::LEFT_TRIGGER_BUTTON` and `RIGHT_TRIGGER_BUTTON`, the
/// joystick's buttons 11 and 15).
const MOUSE_BUTTONS: [usize; 4] = [0, 1, 11, 15];

/// The controller's state as the joystick reports it.
#[derive(Clone, Copy)]
pub struct Joystick {
    /// X, Y, Z, Rx, Ry, Rz, then the two sliders.
    axes: [u32; 8],
    pov: u32,
    buttons: [bool; JOYSTICK_BUTTON_COUNT],
    /// D-pad up, down, left, right, which make the POV hat.
    dpad: [bool; 4],
}

impl Default for Joystick {
    fn default() -> Joystick {
        Joystick { axes: [CENTRE; 8], pov: POV_CENTRE, buttons: [false; JOYSTICK_BUTTON_COUNT], dpad: [false; 4] }
    }
}

pub struct Input {
    vtable: u32,
    device_vtable: u32,
    devices: HashMap<u32, Device>,
    /// Keys by DirectInput code, then mouse buttons: 0x80 while held.
    held: [u8; KEYS + BUTTONS],
    /// Whether each key's or button's last buffered event was a press. Only
    /// changes are queued, as DirectInput reports them: a real key arrives
    /// twice (its scan code from the window, then the WM_KEYDOWN posted for
    /// it), and the system's key repeat sends more presses. Queued twice,
    /// Drakan's I opened the inventory and closed it again (user, 2026-11-21:
    /// the first press showed it only briefly).
    reported: [bool; KEYS + BUTTONS],
    pressed_at: HashMap<usize, Instant>,
    /// Releases that wait for their press to have lasted long enough.
    releases: Vec<(usize, Instant)>,
    /// Where the pointer was when the mouse was last read.
    seen: Option<(u32, u32)>,
    /// Buffered data, as it arrives: offset and value, for the keyboard and
    /// the mouse. `GetDeviceData` takes from these, and a flush empties them.
    keyboard_events: std::collections::VecDeque<(u32, u32)>,
    mouse_events: std::collections::VecDeque<(u32, u32)>,
    /// Where the last mouse move was, to turn positions into movement.
    last_motion: Option<(u32, u32)>,
    /// Set when the real mouse's movement was already queued as it is, so
    /// the pointer position that follows it adds nothing more.
    raw: bool,
    /// How far the wheel turned since the mouse's state was last read.
    wheel: i32,
    sequence: u32,
    joystick: Joystick,
    joystick_events: std::collections::VecDeque<(u32, u32)>,
    /// Whether the game read the joystick's data last time rather than
    /// flushing it: it listens to the joystick while the player plays, and
    /// the controller then stops working as a mouse.
    joystick_listened: bool,
    /// The controller is a mouse while the game still reads the joystick
    /// (Drakan's inventory): the game is told the sticks are centred and the
    /// buttons that click are up, so Rynn doesn't walk or jump meanwhile.
    joystick_muted: bool,
    /// When a read of a device last took in the window's input itself.
    last_pump: Option<Instant>,
}

/// A game that waits for a key by polling DirectInput alone, with no frame
/// shown and no message read (Drakan's key assignment in its options), would
/// never see one: the window's input is taken in when a frame is shown or a
/// message read. Device reads take it in too, this often at most.
const PUMP_EVERY: Duration = Duration::from_millis(5);

fn pump_if_waiting(cpu: &mut Cpu) {
    if cpu.host.input.last_pump.is_some_and(|at| at.elapsed() < PUMP_EVERY) {
        return;
    }
    cpu.host.input.last_pump = Some(Instant::now());
    // What a message check does: scripted steps, the window, the controller.
    super::script::advance(cpu);
    super::video::pump(cpu);
    super::gamepad::advance(cpu);
}

impl Default for Input {
    fn default() -> Input {
        Input {
            vtable: 0,
            device_vtable: 0,
            devices: HashMap::new(),
            held: [0; KEYS + BUTTONS],
            reported: [false; KEYS + BUTTONS],
            pressed_at: HashMap::new(),
            releases: Vec::new(),
            seen: None,
            keyboard_events: std::collections::VecDeque::new(),
            mouse_events: std::collections::VecDeque::new(),
            last_motion: None,
            raw: false,
            wheel: 0,
            sequence: 0,
            joystick: Joystick::default(),
            joystick_events: std::collections::VecDeque::new(),
            joystick_listened: false,
            joystick_muted: false,
            last_pump: None,
        }
    }
}

/// The DirectInput code of a Windows virtual key, for the keys messages carry.
fn code_of_virtual_key(key: u32) -> Option<usize> {
    const LETTERS: [u8; 26] = [
        0x1e, 0x30, 0x2e, 0x20, 0x12, 0x21, 0x22, 0x23, 0x17, 0x24, 0x25, 0x26, 0x32, 0x31, 0x18, 0x19, 0x10, 0x13, 0x1f, 0x14, 0x16, 0x2f, 0x11, 0x2d, 0x15, 0x2c,
    ];
    Some(match key {
        0x41..=0x5a => LETTERS[(key - 0x41) as usize] as usize,
        0x31..=0x39 => (key - 0x31 + 2) as usize,
        0x30 => 0x0b,
        0x0d => 0x1c,
        0x1b => 0x01,
        0x08 => 0x0e,
        0x09 => 0x0f,
        0x20 => 0x39,
        0x25 => 0xcb,
        0x26 => 0xc8,
        0x27 => 0xcd,
        0x28 => 0xd0,
        0x24 => 0xc7,
        0x23 => 0xcf,
        0x21 => 0xc9,
        0x22 => 0xd1,
        0x2d => 0xd2,
        0x2e => 0xd3,
        0x11 => 0x1d,
        0x10 => 0x2a,
        0x12 => 0x38,
        0x70..=0x79 => (key - 0x70 + 0x3b) as usize,
        0x7a => 0x57,
        0x7b => 0x58,
        _ => return None,
    })
}

/// The `lparam` Windows gives WM_KEYDOWN and WM_KEYUP for a key from the
/// window: a repeat count of 1, the scan code in bits 16-23 (extended keys
/// set bit 24), bit 30 when the key was already down (a repeat, and every
/// release) and bit 31 for a release. With 0, a game takes the keyboard's
/// auto-repeat for new presses: Drakan's first I opened the inventory, and
/// the repeat sent while it loaded the inventory's pictures closed it again
/// (user, 2026-11-21).
pub(crate) fn key_lparam(scancode: u32, down: bool, repeat: bool) -> u32 {
    let code = code_of_scancode(scancode).unwrap_or(0) as u32;
    let extended = u32::from(code >= 0x80);
    let was_down = u32::from(repeat || !down);
    1 | (code & 0x7f) << 16 | extended << 24 | was_down << 30 | u32::from(!down) << 31
}

/// The DirectInput code of an SDL scancode, which is a USB keyboard usage.
fn code_of_scancode(scancode: u32) -> Option<usize> {
    const FROM_A: [u8; 96] = [
        // a to z
        0x1e, 0x30, 0x2e, 0x20, 0x12, 0x21, 0x22, 0x23, 0x17, 0x24, 0x25, 0x26, 0x32, 0x31, 0x18, 0x19, 0x10, 0x13, 0x1f, 0x14, 0x16, 0x2f, 0x11, 0x2d, 0x15, 0x2c,
        // 1 to 9 and 0
        0x02, 0x03, 0x04, 0x05, 0x06, 0x07, 0x08, 0x09, 0x0a, 0x0b,
        // Enter, Escape, Backspace, Tab, Space, - = [ ] \ # ; ' ` , . /
        0x1c, 0x01, 0x0e, 0x0f, 0x39, 0x0c, 0x0d, 0x1a, 0x1b, 0x2b, 0x2b, 0x27, 0x28, 0x29, 0x33, 0x34, 0x35,
        // Caps Lock, F1 to F12
        0x3a, 0x3b, 0x3c, 0x3d, 0x3e, 0x3f, 0x40, 0x41, 0x42, 0x43, 0x44, 0x57, 0x58,
        // Print Screen, Scroll Lock, Pause, Insert, Home, Page Up, Delete, End, Page Down
        0xb7, 0x46, 0xc5, 0xd2, 0xc7, 0xc9, 0xd3, 0xcf, 0xd1,
        // Right, Left, Down, Up
        0xcd, 0xcb, 0xd0, 0xc8,
        // Num Lock, keypad / * - + Enter, 1 to 9, 0 and .
        0x45, 0xb5, 0x37, 0x4a, 0x4e, 0x9c, 0x4f, 0x50, 0x51, 0x4b, 0x4c, 0x4d, 0x47, 0x48, 0x49, 0x52, 0x53,
    ];
    const MODIFIERS: [u8; 8] = [0x1d, 0x2a, 0x38, 0xdb, 0x9d, 0x36, 0xb8, 0xdc];
    match scancode {
        4..=99 => Some(FROM_A[(scancode - 4) as usize] as usize),
        100 => Some(0x56),
        224..=231 => Some(MODIFIERS[(scancode - 224) as usize] as usize),
        _ => None,
    }
}

impl Input {
    /// Whether the game has a joystick and reads it now (in play, not menus).
    pub fn joystick_in_use(&self) -> bool {
        self.joystick_listened && self.devices.values().any(|device| *device == Device::Joystick)
    }

    fn joystick_event(&mut self, offset: u32, value: u32) {
        const MOST_KEPT: usize = 256;
        if self.joystick_events.len() >= MOST_KEPT {
            self.joystick_events.pop_front();
        }
        self.joystick_events.push_back((offset, value));
    }

    /// The joystick as the game is told it: while muted, the sticks and
    /// triggers rest and the buttons that click (A, B, the right trigger) are
    /// up.
    fn told(&self) -> Joystick {
        let mut told = self.joystick;
        if self.joystick_muted {
            told.axes = [CENTRE; 8];
            for button in MOUSE_BUTTONS {
                told.buttons[button] = false;
            }
        }
        told
    }

    /// Buffers what changed between two states the game was told.
    fn joystick_changes(&mut self, before: Joystick, after: Joystick) {
        for index in 0..after.axes.len() {
            if before.axes[index] != after.axes[index] {
                self.joystick_event(index as u32 * 4, after.axes[index]);
            }
        }
        if before.pov != after.pov {
            self.joystick_event(JOYSTICK_POV, after.pov);
        }
        for index in 0..JOYSTICK_BUTTON_COUNT {
            if before.buttons[index] != after.buttons[index] {
                self.joystick_event(JOYSTICK_BUTTONS + index as u32, if after.buttons[index] { PRESSED as u32 } else { 0 });
            }
        }
    }

    /// Mutes the sticks and clicking buttons, or gives them back as they are.
    pub fn mute_joystick(&mut self, muted: bool) {
        if muted != self.joystick_muted {
            let before = self.told();
            self.joystick_muted = muted;
            let after = self.told();
            self.joystick_changes(before, after);
        }
    }

    /// A controller axis, numbered as SDL does (left x and y, right x and y,
    /// left and right trigger), from -1 to 1 (triggers 0 to 1). The left
    /// stick goes through `left_stick_curve`, its left and right through
    /// `strafe_curve`.
    ///
    /// Drakan's joystick settings come from flight sticks: X turns
    /// (`TurnAxis 0`), Y looks up and down (`PitchAxis 1`), Z is the throttle
    /// (`ThrottleAxis 2`). So the right stick is X and Y and the left stick's
    /// up and down is Z, and a twin-stick controller works with the game's
    /// own defaults once "use joystick" is on. The left stick's left and
    /// right is Rx, for strafing (bind JOYRX+ and JOYRX-), the right trigger
    /// Rz. Every axis rests at the centre, as the game subtracts 0x8000.
    ///
    /// The left trigger is no axis to the game: `Dragon.rfl` 0x10012560 reads
    /// Ry itself, whatever the bindings, and sends Jump or Crouch for it, so
    /// LT bound to something else would still do that too. It is the joystick
    /// button JOY11 instead (`gamepad::LEFT_TRIGGER_BUTTON`), bound to Crouch
    /// by the port's layout.
    pub fn joystick_axis(&mut self, axis: u8, value: f32) {
        let (index, scaled) = match axis {
            0 => (3, strafe_curve(value)),
            // A throttle is pushed forward to go: SDL's up is -1, so turned round.
            1 => (2, -left_stick_curve(value)),
            2 => (0, value),
            // The right stick looks around, and Drakan reads its Y as a flight
            // stick's (pulled back = nose up): turned round, so pushing up looks
            // up (user, 2026-11-27: "the y axis on the right stick seems to be
            // inverted when looking up and down").
            3 => (1, -value),
            5 => (5, value),
            _ => return,
        };
        let raw = (CENTRE as f32 + scaled.clamp(-1.0, 1.0) * (CENTRE as f32 - 1.0)).round() as u32;
        let before = self.told();
        self.joystick.axes[index] = raw;
        let after = self.told();
        self.joystick_changes(before, after);
    }

    /// A controller button, numbered as SDL does: 0-10 and 15+ are joystick
    /// buttons, the D-pad (11-14) is the POV hat.
    pub fn joystick_button(&mut self, button: u8, down: bool) {
        let before = self.told();
        self.record_button(button, down);
        let after = self.told();
        self.joystick_changes(before, after);
    }

    fn record_button(&mut self, button: u8, down: bool) {
        const DPAD_UP: u8 = 11;
        const DPAD_RIGHT: u8 = 14;
        if (DPAD_UP..=DPAD_RIGHT).contains(&button) {
            self.joystick.dpad[(button - DPAD_UP) as usize] = down;
            let [up, down_, left, right] = self.joystick.dpad;
            // Hundredths of a degree clockwise from up.
            let pov = match (up, right, down_, left) {
                (true, false, _, false) => 0,
                (true, true, _, _) => 4500,
                (false, true, false, _) => 9000,
                (_, true, true, _) => 13500,
                (false, false, true, false) => 18000,
                (_, _, true, true) => 22500,
                (false, _, false, true) => 27000,
                (true, _, _, true) => 31500,
                _ => POV_CENTRE,
            };
            self.joystick.pov = pov;
            return;
        }
        let index = if button > DPAD_RIGHT { button - 4 } else { button } as usize;
        if index < JOYSTICK_BUTTON_COUNT {
            self.joystick.buttons[index] = down;
        }
    }

    fn set(&mut self, id: usize, down: bool) {
        const MOUSE_BUTTON: u32 = 12;
        const MOST_KEPT: usize = 256;
        if std::mem::replace(&mut self.reported[id], down) == down {
            return; // Already so: a second report of the same press or release.
        }
        let value = if down { PRESSED as u32 } else { 0 };
        let queue = if id >= FIRST_BUTTON { &mut self.mouse_events } else { &mut self.keyboard_events };
        if queue.len() < MOST_KEPT {
            queue.push_back((if id >= FIRST_BUTTON { MOUSE_BUTTON + (id - FIRST_BUTTON) as u32 } else { id as u32 }, value));
        }
        let now = Instant::now();
        if down {
            self.releases.retain(|(waiting, _)| *waiting != id);
            self.held[id] = PRESSED;
            self.pressed_at.insert(id, now);
            return;
        }
        let earliest = self.pressed_at.get(&id).map_or(now, |pressed| *pressed + SHORTEST_PRESS);
        if earliest <= now {
            self.held[id] = 0;
        } else {
            self.releases.push((id, earliest));
        }
    }

    fn settle(&mut self) {
        let now = Instant::now();
        let held = &mut self.held;
        self.releases.retain(|(id, at)| {
            if *at <= now {
                held[*id] = 0;
            }
            *at > now
        });
    }

    /// Takes the keys and buttons from a message on its way to the window.
    pub fn note(&mut self, message: u32, wparam: u32) {
        match message {
            WM_KEYDOWN | WM_KEYUP => {
                if let Some(code) = code_of_virtual_key(wparam) {
                    self.set(code, message == WM_KEYDOWN);
                }
            }
            WM_LBUTTONDOWN | WM_LBUTTONUP => self.set(FIRST_BUTTON, message == WM_LBUTTONDOWN),
            WM_RBUTTONDOWN | WM_RBUTTONUP => self.set(FIRST_BUTTON + 1, message == WM_RBUTTONDOWN),
            WM_MBUTTONDOWN | WM_MBUTTONUP => self.set(FIRST_BUTTON + 2, message == WM_MBUTTONDOWN),
            // A DIMOUSESTATE has no room for the second side button.
            WM_XBUTTONDOWN | WM_XBUTTONUP if wparam >> 16 == 1 => self.set(FIRST_BUTTON + 3, message == WM_XBUTTONDOWN),
            WM_MOUSEWHEEL => self.turn_wheel((wparam >> 16) as u16 as i16 as i32),
            _ => {}
        }
    }

    /// The wheel turned. Each notch stays an event of its own, since Drakan
    /// takes one event as one press however far it says.
    fn turn_wheel(&mut self, delta: i32) {
        const MOST_KEPT: usize = 256;
        self.wheel += delta;
        if self.mouse_events.len() < MOST_KEPT {
            self.mouse_events.push_back((MOUSE_Z, delta as u32));
        }
    }

    /// The pointer moved to a place on the game's screen: buffered mouse
    /// data gets the movement.
    pub fn moved(&mut self, x: u32, y: u32) {
        const MOUSE_X: u32 = 0;
        const MOUSE_Y: u32 = 4;
        let (last_x, last_y) = self.last_motion.replace((x, y)).unwrap_or((x, y));
        if std::mem::take(&mut self.raw) {
            return;
        }
        self.push_motion(MOUSE_X, x.wrapping_sub(last_x) as i32);
        self.push_motion(MOUSE_Y, y.wrapping_sub(last_y) as i32);
    }

    /// The real mouse moved this far, in game pixels. Unlike the pointer's
    /// position, this isn't held at the screen's edges: a game that keeps its
    /// own pointer (Drakan's menus) would otherwise lose the movement while
    /// the host's pointer sits at an edge, and its pointer would stop short.
    pub fn raw_motion(&mut self, dx: i32, dy: i32) {
        const MOUSE_X: u32 = 0;
        const MOUSE_Y: u32 = 4;
        self.raw = true;
        self.push_motion(MOUSE_X, dx);
        self.push_motion(MOUSE_Y, dy);
    }

    /// For scripts: a long movement up and to the left, which puts a game's
    /// own pointer in the top left corner wherever it was, as games keep
    /// their pointer on the screen. The host's pointer goes there too, so the
    /// moves after it land where they say even if the game dropped earlier
    /// movement (Drakan flushes its input when a menu opens).
    pub fn home(&mut self) {
        const MOUSE_X: u32 = 0;
        const MOUSE_Y: u32 = 4;
        const FAR: i32 = -4000;
        self.push_motion(MOUSE_X, FAR);
        self.push_motion(MOUSE_Y, FAR);
        self.last_motion = Some((0, 0));
        self.raw = false;
    }

    /// Queues a movement in as few events as can be, since a game takes only
    /// so many a read (Drakan 64 a frame): in steps of 6, a fast mouse's
    /// pointer trailed frames behind it, across before down. A movement joins
    /// the one waiting on its axis unless
    /// - a button or the wheel changed since, which must happen where the
    ///   pointer was, or
    /// - it turns back, as a game's pointer stops at the screen's edge and
    ///   the sum would end elsewhere.
    ///
    /// No event is over `MOST`: in play Drakan cuts one off at 1200.
    fn push_motion(&mut self, offset: u32, delta: i32) {
        const MOST: i32 = 1000;
        let mut left = delta;
        if left == 0 {
            return;
        }
        let waiting = self
            .mouse_events
            .iter_mut()
            .rev()
            .take_while(|event| event.0 < MOUSE_Z)
            .find(|event| event.0 == offset);
        if let Some((_, value)) = waiting {
            let before = *value as i32;
            if before.signum() == left.signum() {
                let joined = (before + left).clamp(-MOST, MOST);
                *value = joined as u32;
                left -= joined - before;
            }
        }
        while left != 0 {
            let step = left.clamp(-MOST, MOST);
            self.mouse_events.push_back((offset, step as u32));
            left -= step;
        }
    }

    /// Whether a key, by Windows virtual key, or a mouse button is held.
    pub fn down_virtual(&self, key: u32) -> bool {
        match key {
            // VK_LBUTTON, VK_RBUTTON, VK_MBUTTON and VK_XBUTTON1.
            1 => self.held[FIRST_BUTTON] != 0,
            2 => self.held[FIRST_BUTTON + 1] != 0,
            4 => self.held[FIRST_BUTTON + 2] != 0,
            5 => self.held[FIRST_BUTTON + 3] != 0,
            _ => code_of_virtual_key(key).is_some_and(|code| self.held[code] != 0),
        }
    }

    /// A key of the real keyboard, which has more keys than messages carry.
    pub fn key(&mut self, scancode: u32, down: bool) {
        if let Some(code) = code_of_scancode(scancode) {
            self.set(code, down);
        }
    }
}

macro_rules! method {
    ($offset:expr, $arguments:expr, |_cpu| $body:block) => {
        ($offset, $arguments, (|cpu: &mut Cpu| { let result: u32 = $body; cpu.finish(crate::host::asked::constant(result), $arguments); }) as GuestFn)
    };
    ($offset:expr, $arguments:expr, |$cpu:ident| $body:block) => {
        ($offset, $arguments, (|$cpu: &mut Cpu| { let result: u32 = $body; $cpu.finish(result, $arguments); }) as GuestFn)
    };
}

fn common() -> Vec<Method> {
    vec![
        method!(0x00, 3, |cpu| { let (this, out) = (cpu.arg(0), cpu.arg(2)); cpu.w32(out, this); DI_OK }),
        method!(0x04, 1, |_cpu| { 1 }),
        method!(0x08, 1, |_cpu| { 0 }),
    ]
}

fn create_device(cpu: &mut Cpu) -> u32 {
    const SYSTEM_MOUSE: u32 = 0x6f1d_2b60;
    const SYSTEM_KEYBOARD: u32 = 0x6f1d_2b61;
    let (id, out) = (cpu.arg(1), cpu.arg(2));
    let kind = match cpu.r32(id) {
        SYSTEM_MOUSE => Device::Mouse,
        SYSTEM_KEYBOARD => Device::Keyboard,
        JOYSTICK_GUID => Device::Joystick,
        _ => return DIERR_DEVICE_NOT_REGISTERED,
    };
    let vtable = cpu.host.input.device_vtable;
    let device = object(cpu, vtable);
    cpu.host.input.devices.insert(device, kind);
    cpu.w32(out, device);
    DI_OK
}

/// EnumDevices(type, callback, context, flags): the system mouse and keyboard
/// and the controller as a joystick, each as a DIDEVICEINSTANCEA, when the
/// type asks for them (0 means all).
fn enumerate_devices(cpu: &mut Cpu) -> u32 {
    const INSTANCE_SIZE: u32 = 0x244;
    const MOUSE_TYPE: u32 = 2;
    const KEYBOARD_TYPE: u32 = 3;
    let (kind, callback, context) = (cpu.arg(1), cpu.arg(2), cpu.arg(3));
    let instance = cpu.allocate(INSTANCE_SIZE);
    let devices = [(0x6f1d_2b60u32, MOUSE_TYPE, "Mouse"), (0x6f1d_2b61, KEYBOARD_TYPE, "Keyboard"), (JOYSTICK_GUID, JOYSTICK_TYPE, "Controller")];
    for (guid_first, device_type, name) in devices {
        if kind != 0 && kind != device_type {
            continue;
        }
        cpu.fill(instance, INSTANCE_SIZE, 0);
        cpu.w32(instance, INSTANCE_SIZE);
        // The system devices' GUIDs: {6F1D2B6x-D5A0-11CF-BFC7-444553540000}.
        let guid = [guid_first, 0x11cf_d5a0, 0x4544_c7bf, 0x0000_5453];
        for (index, word) in guid.iter().enumerate() {
            cpu.w32(instance + 4 + index as u32 * 4, *word);
            cpu.w32(instance + 20 + index as u32 * 4, *word);
        }
        cpu.w32(instance + 36, device_type);
        cpu.write_string(instance + 40, name);
        cpu.write_string(instance + 300, name);
        if super::call_guest(cpu, callback, &[instance, context]) == 0 {
            break;
        }
    }
    cpu.release(instance);
    DI_OK
}

fn capabilities(cpu: &mut Cpu) -> u32 {
    const ATTACHED: u32 = 1;
    const TYPE_MOUSE: u32 = 2;
    const TYPE_KEYBOARD: u32 = 3;
    let (this, at) = (cpu.arg(0), cpu.arg(1));
    let device = cpu.host.input.devices.get(&this).copied();
    let size = cpu.r32(at);
    cpu.fill(at + 4, size.saturating_sub(4), 0);
    cpu.w32(at + 4, ATTACHED);
    // Type, then axes, buttons and POV hats.
    let (kind, axes, buttons, hats) = match device {
        Some(Device::Mouse) => (TYPE_MOUSE, MOUSE_AXES, BUTTONS as u32, 0),
        Some(Device::Joystick) => (JOYSTICK_TYPE, 6, JOYSTICK_BUTTON_COUNT as u32, 1),
        _ => (TYPE_KEYBOARD, 0, KEYS as u32, 0),
    };
    cpu.w32(at + 8, kind);
    cpu.w32(at + 12, axes);
    cpu.w32(at + 16, buttons);
    if size >= 24 {
        cpu.w32(at + 20, hats);
    }
    DI_OK
}

/// The mouse gives how far it moved since it was last read, and the keyboard
/// a byte for each key.
fn device_state(cpu: &mut Cpu) -> u32 {
    const MOUSE_STATE: u32 = 16;
    let (this, size, at) = (cpu.arg(0), cpu.arg(1), cpu.arg(2));
    pump_if_waiting(cpu);
    cpu.host.input.settle();
    if cpu.host.input.devices.get(&this) == Some(&Device::Keyboard) {
        let keys = cpu.host.input.held;
        let count = (size as usize).min(KEYS);
        cpu.bytes_mut(at, count as u32).copy_from_slice(&keys[..count]);
        return DI_OK;
    }
    if cpu.host.input.devices.get(&this) == Some(&Device::Joystick) {
        let joystick = cpu.host.input.told();
        cpu.fill(at, size, 0);
        if size >= JOYSTICK_STATE {
            for (index, value) in joystick.axes.iter().enumerate() {
                cpu.w32(at + index as u32 * 4, *value);
            }
            cpu.w32(at + JOYSTICK_POV, joystick.pov);
            for hat in 1..4 {
                cpu.w32(at + JOYSTICK_POV + hat * 4, POV_CENTRE);
            }
            for (index, down) in joystick.buttons.iter().enumerate() {
                cpu.w8(at + JOYSTICK_BUTTONS + index as u32, if *down { PRESSED } else { 0 });
            }
        }
        return DI_OK;
    }
    let pointer = cpu.host.pointer;
    let seen = cpu.host.input.seen.replace(pointer).unwrap_or(pointer);
    let buttons = cpu.host.input.held;
    cpu.fill(at, size, 0);
    cpu.w32(at, pointer.0.wrapping_sub(seen.0));
    cpu.w32(at + 4, pointer.1.wrapping_sub(seen.1));
    if size >= MOUSE_STATE {
        let wheel = std::mem::take(&mut cpu.host.input.wheel);
        cpu.w32(at + MOUSE_Z, wheel as u32);
        cpu.bytes_mut(at + 12, BUTTONS as u32).copy_from_slice(&buttons[FIRST_BUTTON..]);
    }
    DI_OK
}

/// GetDeviceData(size, data, count, flags): buffered input, made from what
/// changed since the game was last told: keys pressed or released, mouse
/// buttons, and how far the pointer moved. Each event is a
/// DIDEVICEOBJECTDATA: offset, value, time stamp, sequence number.
fn device_data(cpu: &mut Cpu) -> u32 {
    const PEEK: u32 = 1;
    let (this, size, data, count_at, flags) = (cpu.arg(0), cpu.arg(1).max(16), cpu.arg(2), cpu.arg(3), cpu.arg(4));
    if count_at == 0 {
        return DI_OK;
    }
    // Not for a flush: that only empties what came before.
    if data != 0 {
        pump_if_waiting(cpu);
    }
    let room = cpu.r32(count_at) as usize;
    let device = cpu.host.input.devices.get(&this).copied();
    let mouse = device == Some(Device::Mouse);
    if device == Some(Device::Joystick) {
        // Read into a buffer while the game listens; flushed in its menus.
        cpu.host.input.joystick_listened = data != 0;
    }
    let time = cpu.host.started.elapsed().as_millis() as u32;
    let queue = match device {
        Some(Device::Mouse) => &mut cpu.host.input.mouse_events,
        Some(Device::Joystick) => &mut cpu.host.input.joystick_events,
        _ => &mut cpu.host.input.keyboard_events,
    };
    // A key or button changes at most once in one read, so a press and its
    // release, which a script or a quick click gives together, land in
    // different frames, as they would with a hand on the mouse.
    let mut seen: Vec<u32> = Vec::new();
    let mut shown = 0;
    for (offset, _) in queue.iter().take(room) {
        // Axes are movement: several of one axis may go in one read.
        let movement = (mouse && *offset < 12) || (device == Some(Device::Joystick) && *offset < JOYSTICK_POV);
        if !movement && seen.contains(offset) {
            break;
        }
        seen.push(*offset);
        shown += 1;
    }
    if data == 0 {
        shown = queue.len().min(room);
    }
    // With no buffer, the events are removed unseen: a flush when the count
    // is INFINITE (0xffffffff).
    let events: Vec<(u32, u32)> = if flags & PEEK != 0 { queue.iter().take(shown).copied().collect() } else { queue.drain(..shown).collect() };
    let mut sequence = cpu.host.input.sequence;
    if data != 0 {
        for (index, (offset, value)) in events.iter().enumerate() {
            let at = data + index as u32 * size;
            cpu.fill(at, size, 0);
            cpu.w32(at, *offset);
            cpu.w32(at + 4, *value);
            cpu.w32(at + 8, time);
            cpu.w32(at + 12, sequence);
            sequence += 1;
        }
    }
    cpu.host.input.sequence = sequence;
    if cpu.trace && !events.is_empty() {
        let name = match device { Some(Device::Mouse) => "mouse", Some(Device::Joystick) => "joystick", _ => "keyboard" };
        println!("  {name} events {events:x?} to {} (room {room}, buffer {data:#x}, flags {flags})", if data != 0 { "the game" } else { "nowhere" });
    }
    cpu.w32(count_at, shown as u32);
    DI_OK
}

fn build_tables(cpu: &mut Cpu) {
    if cpu.host.input.vtable != 0 {
        return;
    }
    let mut input = common();
    input.push(method!(0x0c, 4, |cpu| { create_device(cpu) }));
    input.push(method!(0x10, 5, |cpu| { enumerate_devices(cpu) }));
    // GetDeviceStatus: the system mouse and keyboard and the controller.
    input.push(method!(0x14, 2, |cpu| {
        let id = cpu.r32(cpu.arg(1));
        if id == 0x6f1d_2b60 || id == 0x6f1d_2b61 || id == JOYSTICK_GUID { DI_OK } else { DIERR_DEVICE_NOT_REGISTERED }
    }));
    input.push(method!(0x18, 3, |_cpu| { DI_OK }));
    input.push(method!(0x1c, 3, |_cpu| { DI_OK }));
    let mut device = common();
    device.extend([
        method!(0x0c, 2, |cpu| { capabilities(cpu) }),
        method!(0x10, 4, |_cpu| { DI_OK }), // EnumObjects: none listed
        method!(0x14, 3, |_cpu| { DI_OK }), // GetProperty
        method!(0x28, 5, |cpu| { device_data(cpu) }),
        method!(0x30, 2, |_cpu| { DI_OK }),
        method!(0x38, 4, |_cpu| { DI_OK }),
        method!(0x3c, 2, |cpu| {
            let (this, at) = (cpu.arg(0), cpu.arg(1));
            let (guid, kind, name) = match cpu.host.input.devices.get(&this) {
                Some(Device::Mouse) => (0x6f1d_2b60, 2, "Mouse"),
                Some(Device::Joystick) => (JOYSTICK_GUID, JOYSTICK_TYPE, "Controller"),
                _ => (0x6f1d_2b61, 3, "Keyboard"),
            };
            let size = cpu.r32(at).max(8);
            cpu.fill(at + 4, size - 4, 0);
            cpu.w32(at + 4, guid);
            cpu.w32(at + 36, kind);
            cpu.write_string(at + 40, name);
            DI_OK
        }),
        method!(0x40, 3, |_cpu| { DI_OK }),
        method!(0x44, 3, |_cpu| { DI_OK }),
        method!(0x18, 3, |_cpu| { DI_OK }),
        method!(0x1c, 1, |_cpu| { DI_OK }),
        method!(0x20, 1, |_cpu| { DI_OK }),
        method!(0x24, 3, |cpu| { device_state(cpu) }),
        method!(0x2c, 2, |_cpu| { DI_OK }),
        method!(0x34, 3, |_cpu| { DI_OK }),
        // IDirectInputDevice2: effects (none), Escape, Poll, SendDeviceData.
        method!(0x48, 5, |_cpu| { DIERR_DEVICE_NOT_REGISTERED }),
        method!(0x4c, 4, |_cpu| { DI_OK }),
        method!(0x50, 3, |_cpu| { DIERR_DEVICE_NOT_REGISTERED }),
        method!(0x54, 2, |_cpu| { DIERR_DEVICE_NOT_REGISTERED }),
        method!(0x58, 2, |_cpu| { DIERR_DEVICE_NOT_REGISTERED }),
        method!(0x5c, 4, |_cpu| { DI_OK }),
        method!(0x60, 2, |_cpu| { DIERR_DEVICE_NOT_REGISTERED }),
        method!(0x64, 1, |_cpu| { DI_OK }),
        method!(0x68, 5, |_cpu| { DI_OK }),
    ]);
    cpu.host.input.vtable = build_vtable(cpu, "IDirectInput", 8, &input);
    cpu.host.input.device_vtable = build_vtable(cpu, "IDirectInputDevice", 27, &device);
}

pub fn find(name: &str) -> Option<GuestFn> {
    super::table! { name;
        "DirectInputCreateA" 4 |cpu| {
            build_tables(cpu);
            let vtable = cpu.host.input.vtable;
            let at = object(cpu, vtable);
            let out = cpu.arg(2);
            cpu.w32(out, at);
            DI_OK
        }
    }
}

/// The left stick walks and strafes. The game takes its tilt as the speed
/// straight away, so a slight push already moved Rynn a lot and jumps were
/// hard to aim (user, 2026-11-29: "decrease the sensitivity of the left
/// stick a bit ... the jump and run sequences are quite hard with a
/// controller"). Past a small dead zone the speed grows with the square of
/// the tilt: half tilt is a quarter speed, full tilt still full speed.
fn left_stick_curve(value: f32) -> f32 {
    // 0.2: user, 2026-11-30 (was 0.12).
    curve_past(value, 0.2)
}

/// The left stick's left and right. Strafing is bound like a key (JOYRX+ and
/// JOYRX-), so it is on or off and can't start slowly; a small sideways
/// drift while walking forward strafed in jerks (user, 2026-11-30: "the
/// strafe to the left and right feels very wonky ... increase the dead zone
/// of the x-axis"). A wider dead zone leaves it to a clear sideways push.
fn strafe_curve(value: f32) -> f32 {
    curve_past(value, 0.35)
}

fn curve_past(value: f32, dead_zone: f32) -> f32 {
    let beyond = ((value.abs() - dead_zone) / (1.0 - dead_zone)).clamp(0.0, 1.0);
    value.signum() * beyond * beyond
}

#[cfg(test)]
mod tests {
    use super::{key_lparam, left_stick_curve, Input, CENTRE, JOYSTICK_BUTTONS, JOYSTICK_POV, PRESSED, WM_KEYDOWN, WM_MBUTTONDOWN, WM_MOUSEWHEEL, WM_XBUTTONDOWN};

    #[test]
    fn the_middle_and_side_buttons_and_the_wheel_are_buffered() {
        let mut input = Input::default();
        input.note(WM_MBUTTONDOWN, 0x10);
        input.note(WM_XBUTTONDOWN, 1 << 16 | 0x20);
        // The second side button has no place in the mouse's data.
        input.note(WM_XBUTTONDOWN, 2 << 16 | 0x40);
        input.note(WM_MOUSEWHEEL, 120 << 16);
        input.note(WM_MOUSEWHEEL, 0xff88 << 16);
        assert_eq!(mouse(&input), [(14, PRESSED as i32), (15, PRESSED as i32), (8, 120), (8, -120)]);
        assert!(input.down_virtual(4) && input.down_virtual(5));
    }

    #[test]
    fn the_left_stick_is_gentle_near_the_centre() {
        assert_eq!(left_stick_curve(0.18), 0.0);
        assert_eq!(left_stick_curve(1.0), 1.0);
        assert_eq!(left_stick_curve(-1.0), -1.0);
        let half = left_stick_curve(0.6);
        assert!((half - 0.25).abs() < 0.01, "{half}");
        assert!(left_stick_curve(-0.6) < 0.0);
        assert_eq!(super::strafe_curve(0.3), 0.0);
        assert_eq!(super::strafe_curve(-1.0), -1.0);
    }

    #[test]
    fn key_messages_say_whether_the_key_was_already_down() {
        const WAS_DOWN: u32 = 1 << 30;
        const RELEASED: u32 = 1 << 31;
        let press = key_lparam(SCANCODE_I, true, false);
        assert_eq!(press, 1 | DIK_I << 16);
        // The keyboard's auto-repeat: the same key, already down.
        assert_eq!(key_lparam(SCANCODE_I, true, true), press | WAS_DOWN);
        assert_eq!(key_lparam(SCANCODE_I, false, false), press | WAS_DOWN | RELEASED);
        // An arrow key is an extended key: DirectInput's 0xc8 is scan code 0x48 with bit 24.
        const SCANCODE_UP: u32 = 82;
        assert_eq!(key_lparam(SCANCODE_UP, true, false), 1 | 0x48 << 16 | 1 << 24);
    }

    fn mouse(input: &Input) -> Vec<(u32, i32)> {
        input.mouse_events.iter().map(|&(offset, value)| (offset, value as i32)).collect()
    }

    #[test]
    fn a_fast_mouse_fits_in_one_read() {
        let mut input = Input::default();
        // An 8000 Hz mouse's reports during one frame at 60 a second.
        for _ in 0..133 {
            input.raw_motion(17, -5);
        }
        assert_eq!(mouse(&input), [(0, 1000), (4, -665), (0, 1000), (0, 261)]);
    }

    #[test]
    fn movement_keeps_its_place_around_a_click_and_a_turn() {
        let mut input = Input::default();
        input.raw_motion(40, 0);
        input.set(super::FIRST_BUTTON, true);
        input.raw_motion(30, 0);
        // Turning back at the screen's edge must not cancel out.
        input.raw_motion(-20, 0);
        input.raw_motion(-5, 0);
        assert_eq!(mouse(&input), [(0, 40), (12, PRESSED as i32), (0, 30), (0, -25)]);
    }

    const WM_KEYUP: u32 = 0x101;
    /// I:SDL's scancode, Windows' virtual key, DirectInput's code.
    const SCANCODE_I: u32 = 12;
    const VK_I: u32 = 0x49;
    const DIK_I: u32 = 0x17;

    #[test]
    fn a_muted_joystick_rests_and_comes_back() {
        let mut input = Input::default();
        input.joystick_axis(1, -1.0);
        input.joystick_button(0, true);
        input.joystick_events.clear();
        // The inventory opens with the stick pushed and A held: the game sees
        // them let go, and the D-pad still reaches it.
        input.mute_joystick(true);
        let z = 2 * 4;
        let a = JOYSTICK_BUTTONS;
        assert_eq!(input.joystick_events.drain(..).collect::<Vec<_>>(), [(z, CENTRE), (a, 0)]);
        input.joystick_axis(1, -0.5);
        input.joystick_button(0, false);
        assert!(input.joystick_events.is_empty());
        input.joystick_button(11, true);
        assert_eq!(input.joystick_events.drain(..).collect::<Vec<_>>(), [(JOYSTICK_POV, 0)]);
        // Closed again: the stick's place now.
        input.mute_joystick(false);
        let events: Vec<(u32, u32)> = input.joystick_events.drain(..).collect();
        assert_eq!(events, [(z, input.joystick.axes[2])]);
        assert!(input.joystick.axes[2] > CENTRE);
    }

    #[test]
    fn the_left_trigger_is_a_button_not_an_axis() {
        let mut input = Input::default();
        // The game would crouch for Ry whatever LT is bound to.
        input.joystick_axis(4, 1.0);
        assert!(input.joystick_events.is_empty());
        assert_eq!(input.joystick.axes[4], CENTRE);
        // SDL's misc button number, which the runtime gives for LT: JOY11.
        input.joystick_button(crate::host::gamepad::LEFT_TRIGGER_BUTTON, true);
        assert_eq!(input.joystick_events.drain(..).collect::<Vec<_>>(), [(JOYSTICK_BUTTONS + 11, PRESSED as u32)]);
        // It clicks in a mouse screen, so the game is told it's up there.
        input.mute_joystick(true);
        assert_eq!(input.joystick_events.drain(..).collect::<Vec<_>>(), [(JOYSTICK_BUTTONS + 11, 0)]);
    }

    #[test]
    fn a_real_key_press_is_buffered_once() {
        let mut input = Input::default();
        // A key from the window comes as its scan code and as a WM_KEYDOWN.
        input.key(SCANCODE_I, true);
        input.note(WM_KEYDOWN, VK_I);
        // The system's key repeat sends more presses while it's held.
        input.note(WM_KEYDOWN, VK_I);
        input.key(SCANCODE_I, true);
        input.key(SCANCODE_I, false);
        input.note(WM_KEYUP, VK_I);
        let events: Vec<(u32, u32)> = input.keyboard_events.iter().copied().collect();
        assert_eq!(events, [(DIK_I, PRESSED as u32), (DIK_I, 0)]);
        // The next press is one again.
        input.note(WM_KEYDOWN, VK_I);
        assert_eq!(input.keyboard_events.len(), 3);
    }
}
