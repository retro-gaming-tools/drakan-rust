//! What is on screen, for the controller (user, 2026-11-25: "the menu can not
//! be used with the controller", "the inventory has no way to be used with
//! the controller", "when saving with controller, is there anyways to fill
//! the save text field?").
//!
//! With the controller always on (`pad_layout`), the game reads the joystick
//! in the menus opened from play and in the inventory, so the runtime kept it
//! a joystick there and the pointer never moved. This tells the runtime
//! (`host::gamepad::set_probe`) when the screen is worked with the mouse:
//!
//! - a window is drawn (`Dragon.rfl` 0x1012dcb0, each frame while it shows;
//!   the one on top at 0x101855d8, kind at +0xc, which still names the gem
//!   menu in play after it closed): a menu or the map (0x14), any kind but
//!   the console (0x17), which wants typing;
//! - the inventory is open (its flag at 0x10184fe8, see `inventory_open`).
//!
//! The runtime then moves the pointer with the sticks, A clicks, B is the
//! right button, and the other buttons still reach the game, so the D-pad's
//! up (the inventory) closes the inventory again and Start opens the menu.
//!
//! In the save menu (kind 0xa) A on a slot opens its name field (the window's
//! focus at +0x3c then has the text field's table, `Dragon.rfl` 0x10177120),
//! and the runtime types a name, "Save" and a number one higher than the saves
//! in `Saves`, over what the field held, and presses Enter: so A saves there
//! (user, 2026-11-30: "do not use y to fill in the text field, but use a"). A
//! right click there deletes the save under the pointer, so Back is the right
//! button in the save and load menus (kind 9) and B does nothing. Each module
//! is loaded 0x1000000 higher.

use recomp_runtime::host::gamepad::{self, Screen};
use recomp_runtime::{host, Cpu};
use std::cell::Cell;
use std::time::{Duration, Instant};

/// The window on top (`Dragon.rfl` 0x101855d8): a window's kind at +0xc.
struct Window;

impl Window {
    const TOP: u32 = 0x1118_55d8;
    const KIND: u32 = 0xc;
    /// The widget with the focus.
    const FOCUS: u32 = 0x3c;
}

/// A widget's function table at +0: a text field's (`Dragon.rfl`
/// 0x10177120), which the save menu's name field has the focus with.
const TEXT_FIELD_TABLE: u32 = 0x1117_7120;

mod kind {
    pub const LOAD: u32 = 0x9;
    pub const SAVE: u32 = 0xa;
    pub const CONSOLE: u32 = 0x17;
    pub const MAP: u32 = 0x14;
}

/// `Dragon.rfl`'s flag: the inventory is open (0x10184fe8 in the file).
const INVENTORY_OPEN: u32 = 0x1118_4fe8;

/// The game's input object (`Drakan.exe`, static at 0x483c38; its poll is
/// 0x405970, its table at 0x4793cc). While Options → Commands waits for a
/// button to bind, its mode is `CAPTURING` and it hands each press to the
/// page's callback instead of running the bound command (`Drakan.exe`
/// 0x405ed0 calls `CALLBACK`; the poll does nothing in that mode without one).
/// Its bindings are a command (16 bits, 0 for none) per key at +0x338, read
/// by 0x405ed0 for the joystick's buttons and the POV hat; `BIND` in its
/// function table changes one.
pub(crate) struct Input;

impl Input {
    const OBJECT: u32 = 0x0048_3c38;
    const MODE: u32 = 0x5bc;
    const CALLBACK: u32 = 0x5c4;
    const CAPTURING: u32 = 1;
    /// The bind call in the function table (thiscall: key, command; command 0
    /// unbinds).
    const BIND: u32 = 0x54;

    /// Options → Commands waits for a button to bind.
    fn binding(cpu: &Cpu) -> bool {
        cpu.r32(Self::OBJECT + Self::MODE) == Self::CAPTURING && cpu.r32(Self::OBJECT + Self::CALLBACK) != 0
    }

    /// Binds a key to a command through the game's own call, as the Commands
    /// page does.
    pub(crate) fn bind(cpu: &mut Cpu, input: u32, key: u32, command: u16) {
        let call = cpu.r32(cpu.r32(input) + Self::BIND);
        let ecx = cpu.ecx;
        cpu.ecx = input;
        host::call_guest(cpu, call, &[key, command as u32]);
        cpu.ecx = ecx;
    }
}

/// The Tab key (Windows' virtual key), which opens and closes the map.
const KEY_TAB: u32 = 0x9;
const MAP_KEYS: &[(u8, u32)] = &[(gamepad::BUTTON_DPAD_DOWN, KEY_TAB), (gamepad::BUTTON_BACK, KEY_TAB)];

pub fn register(cpu: &mut Cpu) {
    gamepad::set_probe(cpu, screen);
}

thread_local! {
    /// The kind of the window last drawn, and when.
    static DRAWN: Cell<Option<(u32, Instant)>> = const { Cell::new(None) };
}

/// A window counts as on screen this long after it was last drawn: a few
/// frames, as the game draws it each frame (slow ones in the check's
/// software rendering included).
const SHOWN_FOR: Duration = Duration::from_millis(500);

/// A window is drawn (`Dragon.rfl` 0x1012dcb0, hooked in `menu_scale`).
pub fn drawn(cpu: &Cpu, window: u32) {
    if window != 0 {
        DRAWN.set(Some((cpu.r32(window + Window::KIND), Instant::now())));
    }
}

/// The kind of window on screen. The pointer to the top window keeps the
/// gem menu in play after it closed, so what counts is a window drawn now.
fn top_kind(cpu: &Cpu) -> Option<u32> {
    let window = cpu.r32(Window::TOP);
    let recent = DRAWN.get().filter(|(_, at)| at.elapsed() < SHOWN_FOR)?;
    Some(if window != 0 { cpu.r32(window + Window::KIND) } else { recent.0 })
}

fn screen(cpu: &Cpu) -> Screen {
    let kind = top_kind(cpu);
    // The map too (user, 2026-11-25: "map also with mouse mode").
    let menu = kind.is_some_and(|kind| kind != kind::CONSOLE);
    Screen {
        pointer: menu || cpu.r32(INVENTORY_OPEN) != 0,
        name: (kind == Some(kind::SAVE)).then_some(save_name as fn(&Cpu) -> String),
        naming: (kind == Some(kind::SAVE)).then_some(name_field_open as fn(&Cpu) -> bool),
        // D-pad down opens the map (`pad_layout`), but the map reads no
        // joystick buttons: there D-pad down and Back press Tab, the map's
        // key, to close it again (user, 2026-11-28: "once i opened the map,
        // i can not close it").
        keys: if kind == Some(kind::MAP) { MAP_KEYS } else { &[] },
        // A right click on a slot deletes that save: Back, not B, there
        // (user, 2026-11-29).
        right_click: matches!(kind, Some(kind::SAVE | kind::LOAD)).then_some(gamepad::BUTTON_BACK),
        size: (cpu.r32(super::hud_scale::RENDERER) != 0).then(|| super::hud_scale::screen(cpu)).map(|(w, h)| (w as u32, h as u32)),
        // Every button is the joystick's there, A and B too (user,
        // 2026-12-12: B couldn't be bound in the game's own menu).
        binding: Input::binding(cpu),
    }
}

/// The save menu's name field has the focus.
fn name_field_open(cpu: &Cpu) -> bool {
    let window = cpu.r32(Window::TOP);
    let focus = if window == 0 { 0 } else { cpu.r32(window + Window::FOCUS) };
    focus != 0 && cpu.r32(focus) == TEXT_FIELD_TABLE
}

/// "Save" and one more than the saves there are.
fn save_name(cpu: &Cpu) -> String {
    let saves = std::fs::read_dir(host::game_path(cpu, "Saves"))
        .map(|entries| entries.flatten().filter(|entry| entry.file_name().to_string_lossy().to_ascii_lowercase().ends_with(".rsg")).count())
        .unwrap_or(0);
    format!("Save {}", saves + 1)
}
