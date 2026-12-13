//! The controller: always on, a layout for a modern pad, and its buttons by
//! their names (user, 2026-11-25: "the gamepad has to be enabled to make the
//! controller work", "i couldn't find a controller button for map or
//! inventory").
//!
//! - **Always on.** The game reads the joystick only with the Controls page's
//!   "Enable Joystick/GamePad" (`UseJoystick`, the settings' +0x5c). It turns
//!   the device on or off when it applies the settings (`Dragon.rfl`
//!   0x100266c0, fastcall, ECX = the settings at 0x101851a0, which ends with
//!   the input object's +0xc (2, on)). The switch is set before each apply,
//!   so the page shows it on too.
//! - **Layout.** The game's own controller bindings were made for flight
//!   sticks: nothing for the inventory and the map, Back and Guide change
//!   weapons, Start jumps (and opens the menu, as the runtime sends Escape).
//!   Both built-in tables (first start without `Drakan.cfg`, 0x10175318, and
//!   the Commands page's Defaults button, 0x101777b4: 6-byte entries of key
//!   and command) bind only 9 joystick buttons, so the layout is added through
//!   the input object's bind call (+0x54, thiscall: key, command; command 0
//!   unbinds) after either table: once after the first start's table (the
//!   config loader 0x100258a0 failed, then 0x10026500 applies the settings),
//!   and after the Defaults button (the Commands page's handler 0x10140900,
//!   event 15 from the widget with id 6 at +0x16). A player's own bindings
//!   in `Drakan.cfg` stay as they are until Defaults is pressed (the port
//!   isn't released, so settings from older builds are only the user's,
//!   which Defaults sets right: user, 2026-12-12).
//! - **Every button can be bound** in Options → Commands (user, 2026-12-12),
//!   the triggers included, as the runtime gives both as joystick buttons.
//!   Start is left out: it cancels the wait (it opens the menu).
//! - **Names.** The Commands page shows joystick keys as JOY00 to JOY15,
//!   JOYX+ to JOYRZ- and JOYPOV…: its list fills each key column with the
//!   key's name through 0x1012fee0 (thiscall: text, 0, 0), from 0x10140ebb.
//!   There the name is swapped for the pad's. `Drakan.cfg` keeps the game's
//!   names: it gets them from the string table, not from the list.
//!
//! Keys are DirectInput codes: the mouse at 0x100, JOY00-JOY15 at 0x120,
//! then the axes' directions (X+, X-, Y+, Y-, Z+, Z-, Rx+, Rx-, Ry+, Ry-, Rz+,
//! Rz-) and the POV hat (up, down, left, right) to 0x13f. The runtime's
//! controller (`host/dinput.rs`) gives SDL's buttons in SDL's order and the
//! sticks as X/Y (right), Rx/Z (left), Rz (right trigger). The triggers are
//! the buttons JOY11 (LT, in place of SDL's misc button) and JOY15 (RT), as
//! the game makes no key from an axis; LT's axis Ry stays at rest, since
//! `Dragon.rfl` 0x10012560 would make it Jump or Crouch whatever it's bound to.

use super::pad_screen::Input;
use crate::code::*;
use recomp_runtime::{host, Cpu};
use std::cell::Cell;

/// `Dragon.rfl`'s settings (0x101851a0 in the file; the module is loaded
/// 0x1000000 higher), the part this reads.
struct Settings;

impl Settings {
    const AT: u32 = 0x1118_51a0;
    const USE_JOYSTICK: u32 = 0x5c;
}

/// The engine object `Dragon.rfl` keeps at 0x10185664, and its input object
/// (`pad_screen::Input`).
struct Engine;

impl Engine {
    const POINTER: u32 = 0x1118_5664;
    const INPUT: u32 = 0x1cc;

    /// The input object, if there is one yet.
    fn input(cpu: &Cpu) -> Option<u32> {
        Some(cpu.r32(cpu.r32(Self::POINTER) + Self::INPUT)).filter(|&input| input != 0)
    }
}

/// The Commands page's widgets: the id at +0x16.
const WIDGET_ID: u32 = 0x16;
const DEFAULTS_BUTTON: u16 = 6;
const CLICKED: u32 = 15;
/// Refills the Commands page's list (fastcall, ECX = the page).
const REFILL_LIST: u32 = 0x1114_0cc0;
/// Where the list's key columns get their text.
const KEY_COLUMN_TEXT: u32 = 0x1114_0ec0;

/// The game's commands.
mod command {
    pub const NONE: u16 = 0;
    pub const PRIMARY_ATTACK: u16 = 0x4006;
    pub const ALTERNATE_ATTACK: u16 = 0x4007;
    pub const DRAGON_ACTION: u16 = 0x4008;
    pub const USE_ITEM: u16 = 0x4009;
    pub const SNEAK: u16 = 0x4010;
    pub const JUMP: u16 = 0x4011;
    pub const CROUCH: u16 = 0x4012;
    pub const STRAFE_LEFT: u16 = 0x4013;
    pub const STRAFE_RIGHT: u16 = 0x4014;
    pub const INVENTORY: u16 = 0x4030;
    pub const MAP: u16 = 0x4031;
    pub const PREVIOUS_WEAPON: u16 = 0x4034;
    pub const NEXT_WEAPON: u16 = 0x4035;
    pub const STOW_WEAPON: u16 = 0x403a;
    pub const QUICK_SAVE: u16 = 0x4002;
    pub const QUICK_LOAD: u16 = 0x4003;
    pub const HEALTH_POTION: u16 = 0x4036;
}

const JOYSTICK_BUTTON: u32 = 0x120;
const JOYSTICK_AXIS: u32 = 0x130;
const JOYSTICK_POV: u32 = 0x13c;

/// SDL's buttons, as the runtime numbers them for the game.
mod pad {
    pub const A: u32 = 0;
    pub const B: u32 = 1;
    pub const X: u32 = 2;
    pub const Y: u32 = 3;
    pub const BACK: u32 = 4;
    pub const GUIDE: u32 = 5;
    pub const START: u32 = 6;
    pub const LEFT_STICK: u32 = 7;
    pub const RIGHT_STICK: u32 = 8;
    pub const LEFT_SHOULDER: u32 = 9;
    pub const RIGHT_SHOULDER: u32 = 10;
    /// The triggers (the runtime's `gamepad::LEFT_TRIGGER_BUTTON` and
    /// `RIGHT_TRIGGER_BUTTON`).
    pub const LEFT_TRIGGER: u32 = 11;
    pub const RIGHT_TRIGGER: u32 = 15;
    /// Back held with a shoulder (the runtime's `gamepad::combo`).
    pub const BACK_LEFT_SHOULDER: u32 = 13;
    pub const BACK_RIGHT_SHOULDER: u32 = 14;
}

/// Each joystick button's name, by its number.
const BUTTON_NAMES: [&str; 16] = [
    "A", "B", "X", "Y", "BACK", "GUIDE", "START", "LS CLICK", "RS CLICK", "LB", "RB", "LT", "PADDLE1", "BACK+LB", "BACK+RB", "RT",
];
/// The axes' directions after "JOY", and what they are on the pad. The
/// triggers' axes are named apart from their buttons: a binding of an axis
/// does nothing (the game makes no key from one), and Ry stays at rest.
const AXIS_NAMES: [(&str, &str); 12] = [
    ("X+", "RS RIGHT"),
    ("X-", "RS LEFT"),
    ("Y+", "RS DOWN"),
    ("Y-", "RS UP"),
    ("Z+", "LS UP"),
    ("Z-", "LS DOWN"),
    ("RX+", "LS RIGHT"),
    ("RX-", "LS LEFT"),
    ("RY+", "LT AXIS"),
    ("RY-", "LT AXIS-"),
    ("RZ+", "RT AXIS"),
    ("RZ-", "RT AXIS-"),
];
/// The POV hat's directions after "JOYPOV", English and German.
const POV_NAMES: [(&[&str], &str); 4] = [
    (&["UP", "OBEN"], "DPAD UP"),
    (&["DOWN", "UNTEN"], "DPAD DOWN"),
    (&["LEFT", "LINKS"], "DPAD LEFT"),
    (&["RIGHT", "RECHTS"], "DPAD RIGHT"),
];

/// The layout: key, command. Start opens the menu (the runtime sends
/// Escape), so it and Guide are unbound.
const LAYOUT: [(u32, u16); 21] = [
    (JOYSTICK_BUTTON + pad::A, command::JUMP),
    // Crouch is used a lot in fights (user, 2026-11-25): the left trigger.
    // B uses the item (user, 2026-11-29), as D-pad down does.
    (JOYSTICK_BUTTON + pad::B, command::USE_ITEM),
    (JOYSTICK_BUTTON + pad::LEFT_TRIGGER, command::CROUCH),
    (JOYSTICK_BUTTON + pad::X, command::PRIMARY_ATTACK),
    // RT attacks too (user, 2026-11-30).
    (JOYSTICK_BUTTON + pad::RIGHT_TRIGGER, command::PRIMARY_ATTACK),
    (JOYSTICK_BUTTON + pad::Y, command::ALTERNATE_ATTACK),
    // Back is only held for the shoulders' second meaning (user, 2026-11-29).
    (JOYSTICK_BUTTON + pad::BACK, command::NONE),
    (JOYSTICK_BUTTON + pad::BACK_RIGHT_SHOULDER, command::QUICK_SAVE),
    (JOYSTICK_BUTTON + pad::BACK_LEFT_SHOULDER, command::QUICK_LOAD),
    (JOYSTICK_BUTTON + pad::GUIDE, command::NONE),
    (JOYSTICK_BUTTON + pad::START, command::NONE),
    (JOYSTICK_BUTTON + pad::LEFT_STICK, command::SNEAK),
    (JOYSTICK_BUTTON + pad::RIGHT_STICK, command::DRAGON_ACTION),
    (JOYSTICK_BUTTON + pad::LEFT_SHOULDER, command::PREVIOUS_WEAPON),
    (JOYSTICK_BUTTON + pad::RIGHT_SHOULDER, command::NEXT_WEAPON),
    (JOYSTICK_POV, command::INVENTORY),
    (JOYSTICK_POV + 1, command::MAP),
    // Stow Weapon had only HOME (user, 2026-11-29).
    (JOYSTICK_POV + 2, command::STOW_WEAPON),
    (JOYSTICK_POV + 3, command::HEALTH_POTION),
    (JOYSTICK_AXIS + 6, command::STRAFE_RIGHT),
    (JOYSTICK_AXIS + 7, command::STRAFE_LEFT),
];

thread_local! {
    /// The config loader failed: the first start's table comes next.
    static FIRST_START: Cell<bool> = const { Cell::new(false) };
}

fn bind_layout(cpu: &mut Cpu) {
    let Some(input) = Engine::input(cpu) else { return };
    for (key, command) in LAYOUT {
        Input::bind(cpu, input, key, command);
    }
}

/// The pad's name for a joystick key's name, if it is one.
pub fn pad_name(name: &str) -> Option<&'static str> {
    let rest = name.strip_prefix("JOY")?;
    if let Some(direction) = rest.strip_prefix("POV") {
        return POV_NAMES.iter().find(|(names, _)| names.contains(&direction)).map(|(_, pad)| *pad);
    }
    if let Ok(number) = rest.parse::<usize>() {
        return BUTTON_NAMES.get(number).copied();
    }
    AXIS_NAMES.iter().find(|(axis, _)| *axis == rest).map(|(_, pad)| *pad)
}

/// Applies the settings.
pub fn f_110266c0(cpu: &mut Cpu) {
    super::pad_screen::register(cpu);
    super::pad_skip::register(cpu);
    cpu.w32(Settings::AT + Settings::USE_JOYSTICK, 1);
    o_110266c0(cpu)
}

/// Loads `Drakan.cfg`.
pub fn f_110258a0(cpu: &mut Cpu) {
    o_110258a0(cpu);
    if cpu.eax == 0 {
        FIRST_START.with(|first| first.set(true));
    }
}

/// Applies the settings after the first start's table.
pub fn f_11026500(cpu: &mut Cpu) {
    let first = FIRST_START.with(|first| first.replace(false));
    o_11026500(cpu);
    if first {
        bind_layout(cpu);
    }
}

/// The Commands page's events (thiscall: widget, event).
pub fn f_11140900(cpu: &mut Cpu) {
    let (page, widget, event) = (cpu.ecx, cpu.r32(cpu.esp + 4), cpu.r32(cpu.esp + 8));
    let defaults = event == CLICKED && widget != 0 && cpu.r16(widget + WIDGET_ID) == DEFAULTS_BUTTON;
    o_11140900(cpu);
    if defaults {
        let eax = cpu.eax;
        bind_layout(cpu);
        cpu.ecx = page;
        host::call_guest(cpu, REFILL_LIST, &[]);
        cpu.eax = eax;
    }
}

/// Sets a list cell's text (thiscall: text, 0, 0).
pub fn f_1112fee0(cpu: &mut Cpu) {
    if cpu.r32(cpu.esp) == KEY_COLUMN_TEXT {
        let text = cpu.r32(cpu.esp + 4);
        let name: String = (0..64).map(|i| cpu.r8(text + i)).take_while(|&b| b != 0).map(|b| b as char).collect();
        if let Some(pad) = pad_name(&name) {
            for (i, byte) in pad.bytes().chain([0]).enumerate() {
                cpu.w8(text + i as u32, byte);
            }
        }
    }
    o_1112fee0(cpu)
}

#[cfg(test)]
mod tests {
    use super::pad_name;

    #[test]
    fn names_buttons_sticks_and_the_dpad() {
        assert_eq!(pad_name("JOY00"), Some("A"));
        assert_eq!(pad_name("JOY04"), Some("BACK"));
        assert_eq!(pad_name("JOY10"), Some("RB"));
        assert_eq!(pad_name("JOY11"), Some("LT"));
        assert_eq!(pad_name("JOY15"), Some("RT"));
        assert_eq!(pad_name("JOYRX-"), Some("LS LEFT"));
        assert_eq!(pad_name("JOYRY+"), Some("LT AXIS"));
        assert_eq!(pad_name("JOYRZ+"), Some("RT AXIS"));
        assert_eq!(pad_name("JOYPOVUP"), Some("DPAD UP"));
        assert_eq!(pad_name("JOYPOVOBEN"), Some("DPAD UP"));
        assert_eq!(pad_name("UPARROW"), None);
        assert_eq!(pad_name("JOY16"), None);
    }
}
