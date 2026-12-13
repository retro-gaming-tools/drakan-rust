//! A controller, working as a mouse. Strategy games like these have too many
//! buttons on screen to map to a controller's, so the left stick moves the
//! pointer, the right stick moves it slowly for small targets, and buttons or
//! triggers click. The game only ever sees mouse messages and keys.
//!
//! Drakan: the controller is also a DirectInput joystick (`dinput.rs`), with
//! the triggers as two more of its buttons (`set_trigger`). While the
//! game reads that joystick (in play), it isn't a mouse; in the menus it is.
//! The game keeps reading the joystick in some screens that want the mouse
//! (the inventory, menus opened in play), so a mod can say what is on screen
//! (`set_probe`): then the controller is a mouse there too, the game is told
//! the sticks rest, and the buttons that don't click still reach it as
//! joystick buttons (the D-pad's inventory binding closes the inventory).
//! In a screen that names something (a save), A's click on a slot types a name
//! and Enter once the name field opens.

use crate::cpu::Cpu;
use crate::host::video;
use std::time::{Duration, Instant};

const WM_KEYDOWN: u32 = 0x100;
const WM_KEYUP: u32 = 0x101;
const WM_MOUSEMOVE: u32 = 0x200;
const WM_LBUTTONDOWN: u32 = 0x201;
const WM_LBUTTONUP: u32 = 0x202;
const WM_RBUTTONDOWN: u32 = 0x204;
const WM_RBUTTONUP: u32 = 0x205;
const MK_LBUTTON: u32 = 1;
const MK_RBUTTON: u32 = 2;

pub const AXIS_LEFT_TRIGGER: u8 = 4;
pub const AXIS_RIGHT_TRIGGER: u8 = 5;
const TRIGGER_PRESS: f32 = 0.5;
const TRIGGER_RELEASE: f32 = 0.3;
pub const BUTTON_SOUTH: u8 = 0;
pub const BUTTON_EAST: u8 = 1;
pub const BUTTON_NORTH: u8 = 3;
pub const BUTTON_BACK: u8 = 4;
pub const BUTTON_START: u8 = 6;
const BUTTON_LEFT_SHOULDER: u8 = 9;
const BUTTON_RIGHT_SHOULDER: u8 = 10;
const BUTTON_DPAD_UP: u8 = 11;
pub const BUTTON_DPAD_DOWN: u8 = 12;
/// Back with a shoulder: SDL's second and third paddles, which few pads
/// have, so the game sees two more joystick buttons (JOY13 and JOY14).
pub const BUTTON_BACK_LEFT_SHOULDER: u8 = 17;
pub const BUTTON_BACK_RIGHT_SHOULDER: u8 = 18;
/// The right trigger as a joystick button: SDL's fourth paddle (JOY15 to the
/// game), whose own presses don't reach the game.
pub const RIGHT_TRIGGER_BUTTON: u8 = 19;
/// The left trigger as a joystick button: SDL's misc button (Share, Capture;
/// JOY11 to the game), whose own presses don't reach the game. The game
/// knows only 16 joystick buttons, and every other one is taken (user,
/// 2026-12-12: "every button on the controller should be bindable ... also
/// lt").
pub const LEFT_TRIGGER_BUTTON: u8 = 15;
const BUTTON_DPAD_LEFT: u8 = 13;
const BUTTON_DPAD_RIGHT: u8 = 14;
const KEY_ESCAPE: u32 = 0x1b;
const KEY_LEFT: u32 = 0x25;
const KEY_UP: u32 = 0x26;
const KEY_RIGHT: u32 = 0x27;
const KEY_DOWN: u32 = 0x28;

const SCREEN_RIGHT: i32 = 639;
const SCREEN_BOTTOM: i32 = 479;
/// Worn sticks don't quite centre, so small readings count as none.
const DEAD_ZONE: f32 = 0.18;
/// Pixels a second at full tilt, for the left stick and the right stick.
const SPEEDS: [f32; 2] = [420.0, 90.0];
/// Longer gaps are a stall, which shouldn't throw the pointer across the screen.
const LONGEST_STEP: f32 = 0.1;

pub struct Pad {
    /// Each stick's x and y, from -1 to 1.
    pub sticks: [[f32; 2]; 2],
    /// Whether the left and right triggers are pressed.
    triggers: [bool; 2],
    /// Whether each trigger's press began a mouse click, which its release
    /// ends.
    clicking: [bool; 2],
    last: Instant,
    /// Fractions of a pixel carried over, so slow movement still moves.
    leftover: [f32; 2],
    held: u32,
    probe: Option<Probe>,
    /// Back is held: the shoulders are other buttons then.
    back_held: bool,
    /// Which shoulders (left, right) went down with Back held, so their
    /// release lets go of the same button.
    combos: [bool; 2],
    /// A clicked on a screen that asks for a name while its field was
    /// closed, this long ago: the name is typed if the field opens
    /// (`Screen::naming`).
    name_after_click: Option<Instant>,
}

/// How long after A's press a name field may still open.
const NAME_FIELD_WAIT: Duration = Duration::from_millis(600);

/// What a mod says is on screen.
#[derive(Default)]
pub struct Screen {
    /// The screen is worked with the mouse.
    pub pointer: bool,
    /// The screen asks for a name: what is typed.
    pub name: Option<fn(&Cpu) -> String>,
    /// Whether the screen's name field takes typing now. A click of A that
    /// opens it types the name, so A on a save slot saves there.
    pub naming: Option<fn(&Cpu) -> bool>,
    /// The game's screen in pixels, when it isn't 640x480: the pointer
    /// reaches its edges and moves as fast across it.
    pub size: Option<(u32, u32)>,
    /// Buttons that press a key on this screen instead, for one that no
    /// longer reads the joystick button that opened it (Drakan's map: Tab
    /// closes it).
    pub keys: &'static [(u8, u32)],
    /// The button that right-clicks on this screen instead of B (and the left
    /// trigger), which then do nothing: Drakan's save menu deletes the save
    /// under the pointer on a right click, too easy to hit with B (user,
    /// 2026-11-29: map it to Back).
    pub right_click: Option<u8>,
    /// The game waits for a button to bind (Drakan's Options → Commands):
    /// every button is the game's joystick's, none clicks, until it's taken.
    /// Without this, a press soon after the click that started the wait was
    /// still a mouse click, as the menu counts as shown a while after its
    /// last frame: B bound nothing, A bound the left mouse button (user,
    /// 2026-12-12: "assigning the b button on the controller in game doesn't
    /// work").
    pub binding: bool,
}

pub type Probe = fn(&Cpu) -> Screen;

impl Default for Pad {
    fn default() -> Pad {
        Pad {
            sticks: [[0.0; 2]; 2],
            triggers: [false; 2],
            clicking: [false; 2],
            last: Instant::now(),
            leftover: [0.0; 2],
            held: 0,
            probe: None,
            back_held: false,
            combos: [false; 2],
            name_after_click: None,
        }
    }
}

impl Pad {
    /// The mouse buttons the controller holds down, as Windows' MK_ flags.
    pub fn held_buttons(&self) -> u32 {
        self.held
    }
}

/// A mod's way of saying what is on screen.
pub fn set_probe(cpu: &mut Cpu, probe: Probe) {
    cpu.host.pad.probe = Some(probe);
}

fn screen(cpu: &Cpu) -> Screen {
    cpu.host.pad.probe.map(|probe| probe(cpu)).unwrap_or_default()
}

/// Whether the controller is the game's joystick now rather than a mouse.
/// Mutes the joystick while the game reads it but the screen wants a mouse.
fn as_joystick(cpu: &mut Cpu) -> bool {
    let shown = screen(cpu);
    if shown.binding {
        cpu.host.input.mute_joystick(false);
        return true;
    }
    let listened = cpu.host.input.joystick_in_use();
    let pointer = listened && shown.pointer;
    cpu.host.input.mute_joystick(pointer);
    listened && !pointer
}

/// Past the dead zone, a squared curve gives fine control near the centre.
fn curve(value: f32) -> f32 {
    let beyond = ((value.abs() - DEAD_ZONE) / (1.0 - DEAD_ZONE)).clamp(0.0, 1.0);
    value.signum() * beyond * beyond
}

/// Records an axis, numbered as SDL does: left x and y, right x and y, then the
/// left and right triggers.
pub fn set_axis(cpu: &mut Cpu, axis: u8, value: f32) {
    // Drakan reads the controller as a DirectInput joystick while the player
    // plays; it works as a mouse only in the menus.
    cpu.host.input.joystick_axis(axis, value);
    // Kept in play too, so a stick already pushed moves the pointer as soon
    // as the inventory opens.
    if axis <= 3 {
        cpu.host.pad.sticks[(axis / 2) as usize][(axis % 2) as usize] = value;
    }
    let mouse = !as_joystick(cpu);
    match axis {
        AXIS_LEFT_TRIGGER => set_trigger(cpu, 0, BUTTON_EAST, LEFT_TRIGGER_BUTTON, value, mouse),
        AXIS_RIGHT_TRIGGER => set_trigger(cpu, 1, BUTTON_SOUTH, RIGHT_TRIGGER_BUTTON, value, mouse),
        _ => {}
    }
}

/// A trigger is a button with two thresholds, so a finger resting near one
/// doesn't press over and over. While the controller is a mouse it clicks, and
/// the click's release goes through even if the screen has changed. In play
/// each trigger is a joystick button for the game (`button`), which makes no
/// key from an axis (`Drakan.exe` 0x405ed0), so both can be bound in Options
/// → Commands.
fn set_trigger(cpu: &mut Cpu, index: usize, click: u8, button: u8, value: f32, mouse: bool) {
    let held = cpu.host.pad.triggers[index];
    let down = value >= if held { TRIGGER_RELEASE } else { TRIGGER_PRESS };
    if down == held {
        return;
    }
    cpu.host.pad.triggers[index] = down;
    if down && mouse {
        cpu.host.pad.clicking[index] = true;
        set_button(cpu, click, true);
        return;
    }
    cpu.host.input.joystick_button(button, down);
    if !down && std::mem::take(&mut cpu.host.pad.clicking[index]) {
        set_button(cpu, click, false);
    }
}

/// Moves the pointer for the time since the last call.
pub fn advance(cpu: &mut Cpu) {
    if as_joystick(cpu) {
        cpu.host.pad.leftover = [0.0; 2];
        cpu.host.pad.last = Instant::now();
        return;
    }
    let shown = screen(cpu);
    if let Some(clicked) = cpu.host.pad.name_after_click {
        if clicked.elapsed() > NAME_FIELD_WAIT || shown.name.is_none() {
            cpu.host.pad.name_after_click = None;
        } else if let (Some(name), Some(naming)) = (shown.name, shown.naming) {
            if naming(cpu) {
                cpu.host.pad.name_after_click = None;
                let name = name(cpu);
                type_name(cpu, &name);
            }
        }
    }
    let (width, height) = shown.size.filter(|&(w, h)| w > 0 && h > 0).unwrap_or((SCREEN_RIGHT as u32 + 1, SCREEN_BOTTOM as u32 + 1));
    let faster = height as f32 / (SCREEN_BOTTOM + 1) as f32;
    let pad = &mut cpu.host.pad;
    let now = Instant::now();
    let elapsed = (now - pad.last).as_secs_f32().min(LONGEST_STEP);
    pad.last = now;
    let mut whole = [0i32; 2];
    for axis in 0..2 {
        let wanted: f32 = (0..2).map(|stick| curve(pad.sticks[stick][axis]) * SPEEDS[stick] * faster * elapsed).sum();
        let total = pad.leftover[axis] + wanted;
        whole[axis] = total.trunc() as i32;
        pad.leftover[axis] = total.fract();
    }
    if whole == [0, 0] {
        return;
    }
    let (from_x, from_y) = cpu.host.pointer;
    let x = (from_x as i32 + whole[0]).clamp(0, width as i32 - 1) as u32;
    let y = (from_y as i32 + whole[1]).clamp(0, height as i32 - 1) as u32;
    // Drakan's menus keep their own pointer and read only how far the mouse
    // moved. Movement held at our edge would be lost, and the game's
    // pointer, which started elsewhere, would stop short of its edge (user,
    // 2026-11-27: the left third of the menu was out of reach). So the
    // movement goes as the real mouse's does, unclamped.
    cpu.host.input.raw_motion(whole[0], whole[1]);
    cpu.host.pointer = (x, y);
    let held = video::held_keys(cpu);
    cpu.host.post((WM_MOUSEMOVE, held, x | (y << 16)));
}

/// The button a press stands for: a shoulder pressed while Back is held is
/// a button of its own (Drakan: Back+RB quick save, Back+LB quick load), and
/// its release is that button's too, even if Back went up first.
fn combo(cpu: &mut Cpu, button: u8, down: bool) -> u8 {
    let pad = &mut cpu.host.pad;
    let (index, combined) = match button {
        BUTTON_BACK => {
            pad.back_held = down;
            return button;
        }
        BUTTON_LEFT_SHOULDER => (0, BUTTON_BACK_LEFT_SHOULDER),
        BUTTON_RIGHT_SHOULDER => (1, BUTTON_BACK_RIGHT_SHOULDER),
        _ => return button,
    };
    if down {
        pad.combos[index] = pad.back_held;
    }
    let held = pad.combos[index];
    if !down {
        pad.combos[index] = false;
    }
    if held { combined } else { button }
}

/// Handles a controller button going down or up.
pub fn set_button(cpu: &mut Cpu, button: u8, down: bool) {
    let button = combo(cpu, button, down);
    // The triggers have these numbers.
    if matches!(button, RIGHT_TRIGGER_BUTTON | LEFT_TRIGGER_BUTTON) {
        return;
    }
    // A screen that wants a key for a button gets it instead of the joystick
    // button: a button bound to the same command (Drakan's map) held at the
    // same time would make the two one press. A release always reaches the
    // joystick, so no button is left held.
    let screen_key = screen(cpu).keys.iter().find(|(pressed, _)| *pressed == button).map(|(_, key)| *key);
    // A press that clicks (A, B and the triggers) is the mouse's alone. Given
    // to the game as well, the A that chose a save reached it as joystick A
    // once the level ran, and Rynn jumped (user, 2026-11-30).
    let clicks = down && matches!(button, BUTTON_SOUTH | BUTTON_EAST) && !as_joystick(cpu);
    // Start cancels a wait for a binding, as Escape, rather than be bound
    // itself: it opens the menu, which a player mustn't lose.
    let cancels = down && button == BUTTON_START && screen(cpu).binding;
    if (screen_key.is_none() || !down) && !clicks && !cancels {
        cpu.host.input.joystick_button(button, down);
    }
    if let Some(key) = screen_key {
        // As the keyboard does: Tab, Enter and Escape are characters too,
        // and some screens read only the character.
        const WM_CHAR: u32 = 0x102;
        cpu.host.post((if down { WM_KEYDOWN } else { WM_KEYUP }, key, 0));
        if down && matches!(key, 8 | 9 | 13 | 27) {
            cpu.host.post((WM_CHAR, key, 0));
        }
        return;
    }
    // In play the game has the controller as a joystick. Start still opens
    // the menu (Escape), as a player expects. A release always goes through,
    // so a button pressed in a menu isn't left held.
    if as_joystick(cpu) && down && button != BUTTON_START {
        return;
    }
    // A mouse screen in play: only the clicks and Start are the mouse's and
    // the keyboard's; the game reads the other buttons as joystick buttons.
    // A screen with its own right-click button: that one is B, B itself
    // nothing. A release still goes through, so a right button held when
    // the screen changed comes up.
    let button = match screen(cpu).right_click {
        Some(right) if button == right => BUTTON_EAST,
        Some(_) if button == BUTTON_EAST && down => return,
        _ => button,
    };
    if cpu.host.input.joystick_in_use() && !matches!(button, BUTTON_SOUTH | BUTTON_EAST | BUTTON_START) {
        return;
    }
    if button == BUTTON_RIGHT_SHOULDER {
        if down {
            video::toggle_stats(cpu);
        }
        return;
    }
    let (x, y) = cpu.host.pointer;
    let position = x | (y << 16);
    let mouse = |pressed, released, flag| (if down { pressed } else { released }, flag);
    let click = match button {
        BUTTON_SOUTH => Some(mouse(WM_LBUTTONDOWN, WM_LBUTTONUP, MK_LBUTTON)),
        BUTTON_EAST => Some(mouse(WM_RBUTTONDOWN, WM_RBUTTONUP, MK_RBUTTON)),
        _ => None,
    };
    if let Some((message, flag)) = click {
        let pad = &mut cpu.host.pad;
        // Only a click that went down comes up: A bound as the game's joystick
        // button and let go once the game took it would click the menu there.
        if !down && pad.held & flag == 0 {
            return;
        }
        pad.held = if down { pad.held | flag } else { pad.held & !flag };
        let held = video::held_keys(cpu);
        cpu.host.post((message, held, position));
        // A on a naming screen: watch for its field to open. Only a field
        // that opens after the press counts: with one open already, A may be
        // on Cancel, which mustn't save.
        if button == BUTTON_SOUTH && down {
            if let Some(naming) = screen(cpu).naming {
                cpu.host.pad.name_after_click = (!naming(cpu)).then(Instant::now);
            }
        }
        return;
    }
    let key = match button {
        BUTTON_START => KEY_ESCAPE,
        BUTTON_DPAD_UP => KEY_UP,
        BUTTON_DPAD_DOWN => KEY_DOWN,
        BUTTON_DPAD_LEFT => KEY_LEFT,
        BUTTON_DPAD_RIGHT => KEY_RIGHT,
        _ => return,
    };
    cpu.host.post((if down { WM_KEYDOWN } else { WM_KEYUP }, key, 0));
}

/// Types a name as the keyboard would, over whatever the field held, and
/// presses Enter.
fn type_name(cpu: &mut Cpu, name: &str) {
    const WM_CHAR: u32 = 0x102;
    const KEY_BACK: u32 = 8;
    const KEY_RETURN: u32 = 0xd;
    const LONGEST_NAME: usize = 40;
    let press = |cpu: &mut Cpu, key: u32, character: u32| {
        cpu.host.post((WM_KEYDOWN, key, 0));
        cpu.host.post((WM_CHAR, character, 0));
        cpu.host.post((WM_KEYUP, key, 0));
    };
    for _ in 0..LONGEST_NAME {
        press(cpu, KEY_BACK, KEY_BACK);
    }
    for character in name.chars().filter(char::is_ascii) {
        press(cpu, character.to_ascii_uppercase() as u32, character as u32);
    }
    press(cpu, KEY_RETURN, KEY_RETURN);
}
