//! Menu size. The original draws its menus (the gems, options, load and save,
//! questions) centred at their 640x480 pixel size, tiny on a big screen. They
//! grow with the HUD size (F8 works in them too), evenly on both axes, never
//! below their pixel size and never past what fits on the screen: the tallest
//! is 512 pixels, so at 150% they just fill the height.
//!
//! The windows are drawn one by one by `Dragon.rfl` 0x1012dcb0 (fastcall: the
//! window; its kind is at +0xc). While it runs, `d3d::set_zoom` scales all of
//! it around the screen's centre: sprites, text, the 3D gems and buttons and
//! their viewport. The game goes on working in its own pixels, so wherever a
//! menu takes the pointer it gets the original pixel under it:
//!
//! - 0x10016e40, the windows' mouse events (cdecl: event, button, x, y),
//! - drawing (the gems light up under the pointer, and the pointer itself is
//!   drawn by the window: that sprite is put where the mouse is, scaled),
//! - 0x10132bc0, dragging a scroll bar or slider, which asks outside both.
//!
//! The engine's input object (at +0x1cc of what 0x10185664 points to) holds
//! the pointer at +8 and +0xc.
//!
//! The gem menu also has lines at the screen's edges (the build number): those
//! grow from their edge, as scaled around the centre they'd leave the screen.
//! The pointer is never one of them, wherever it is: at 100% and 125% it can
//! be above, below or beside the menu in the game's pixels.
//! Pictures over the whole screen stay as they are. The map and the console
//! (kinds 0x14 and 0x17) use the whole screen and aren't scaled.
//!
//! Off in the launcher, all menus and questions are the original's.
//!
//! launcher: graphics: Scaled menus

use super::hud_scale;
use crate::code::*;
use recomp_runtime::{host, Cpu};
use std::cell::Cell;

/// The window on top, and the engine's objects (`Dragon.rfl` 0x101855d8 and
/// 0x10185664, loaded 0x1000000 higher).
const TOP_WINDOW: u32 = 0x1118_55d8;
const ENGINE: u32 = 0x1118_5664;
const INPUT: u32 = 0x1cc;

/// Where the window drawing draws the pointer from: the sprite call's return
/// address.
const POINTER_CALL: u32 = 0x1112_de00;

const KIND: u32 = 0xc;
const GEM_MENU: u32 = 0xd;
const MAP: u32 = 0x14;
const CONSOLE: u32 = 0x17;

/// What the biggest menu covers in the original's pixels.
const MENU_WIDTH: f32 = 640.0;
const MENU_HEIGHT: f32 = 512.0;

#[derive(Clone, Copy)]
struct Menu {
    kind: u32,
    scale: f32,
    width: f32,
    height: f32,
}

thread_local! {
    /// The menu being drawn.
    static DRAWING: Cell<Option<Menu>> = const { Cell::new(None) };
    /// The mouse on the screen, while the engine's pointer is in the menu's
    /// original pixels.
    static ON_SCREEN: Cell<Option<(i32, i32)>> = const { Cell::new(None) };
    /// Whether the engine's pointer is in the menu's original pixels now.
    static MAPPED: Cell<bool> = const { Cell::new(false) };
}

impl Menu {
    fn of(cpu: &Cpu, window: u32) -> Option<Menu> {
        if window == 0 || !on(cpu) {
            return None;
        }
        let kind = cpu.r32(window + KIND);
        if kind == MAP || kind == CONSOLE {
            return None;
        }
        let (width, height) = hud_scale::screen(cpu);
        let scale = hud_scale::chosen_scale(cpu, height).min(width / MENU_WIDTH).min(height / MENU_HEIGHT);
        (scale > 1.0).then_some(Menu { kind, scale, width, height })
    }

    fn centre(&self) -> [f32; 2] {
        [(self.width / 2.0).floor(), (self.height / 2.0).floor()]
    }

    fn zoom_around(&self, point: [f32; 2]) -> host::d3d::Zoom {
        host::d3d::Zoom { scale: self.scale, from: point, to: point }
    }

    fn to_game(&self, (x, y): (i32, i32)) -> (i32, i32) {
        let [cx, cy] = self.centre();
        (hud_scale::original_pixel(x, cx, self.scale), hud_scale::original_pixel(y, cy, self.scale))
    }

    fn to_screen(&self, (x, y): (i32, i32)) -> (i32, i32) {
        let [cx, cy] = self.centre();
        let on = |value: i32, centre: f32, size: f32| (centre + (value as f32 - centre) * self.scale).round().clamp(0.0, size - 1.0) as i32;
        (on(x, cx, self.width), on(y, cy, self.height))
    }
}

pub(crate) fn on(cpu: &Cpu) -> bool {
    host::mod_enabled(cpu, "menu_scale")
}

fn input(cpu: &Cpu) -> Option<u32> {
    let engine = cpu.r32(ENGINE);
    if engine == 0 {
        return None;
    }
    Some(cpu.r32(engine + INPUT)).filter(|&input| input != 0)
}

/// Runs `original` with the engine's pointer in the menu's original pixels.
fn with_game_pointer(cpu: &mut Cpu, menu: Menu, original: fn(&mut Cpu)) {
    let Some(input) = input(cpu).filter(|_| !MAPPED.get()) else { return original(cpu) };
    let read = |cpu: &Cpu| (cpu.r32(input + 8) as i32, cpu.r32(input + 12) as i32);
    let write = |cpu: &mut Cpu, (x, y): (i32, i32)| {
        cpu.w32(input + 8, x as u32);
        cpu.w32(input + 12, y as u32);
    };
    let on_screen = read(cpu);
    let in_game = menu.to_game(on_screen);
    write(cpu, in_game);
    ON_SCREEN.set(Some(on_screen));
    MAPPED.set(true);
    original(cpu);
    MAPPED.set(false);
    ON_SCREEN.set(None);
    // A window may put the pointer somewhere itself, in its own pixels.
    let now = read(cpu);
    write(cpu, if now == in_game { on_screen } else { menu.to_screen(now) });
}

/// Draws one window.
pub fn f_1112dcb0(cpu: &mut Cpu) {
    hud_scale::follow_f8(cpu);
    super::pad_screen::drawn(cpu, cpu.ecx);
    let Some(menu) = Menu::of(cpu, cpu.ecx) else { return o_1112dcb0(cpu) };
    let outer = DRAWING.replace(Some(menu));
    let before = host::d3d::set_zoom(cpu, Some(menu.zoom_around(menu.centre())));
    with_game_pointer(cpu, menu, o_1112dcb0);
    host::d3d::set_zoom(cpu, before);
    DRAWING.set(outer);
}

/// The windows' mouse events.
pub fn f_11016e40(cpu: &mut Cpu) {
    let Some(menu) = Menu::of(cpu, cpu.r32(TOP_WINDOW)) else { return o_11016e40(cpu) };
    let at = cpu.esp + 12;
    let on_screen = (cpu.r32(at) as i32, cpu.r32(at + 4) as i32);
    let (x, y) = menu.to_game(on_screen);
    cpu.w32(at, x as u32);
    cpu.w32(at + 4, y as u32);
    with_game_pointer(cpu, menu, o_11016e40);
    cpu.w32(at, on_screen.0 as u32);
    cpu.w32(at + 4, on_screen.1 as u32);
}

/// Dragging a scroll bar or slider.
pub fn f_11132bc0(cpu: &mut Cpu) {
    match Menu::of(cpu, cpu.r32(TOP_WINDOW)) {
        Some(menu) => with_game_pointer(cpu, menu, o_11132bc0),
        None => o_11132bc0(cpu),
    }
}

/// A 2D sprite (`Drakan.exe` 0x437540, whose hook is in `hud_scale`): draws it
/// and returns true while a menu is being drawn.
pub(crate) fn sprite(cpu: &mut Cpu, original: fn(&mut Cpu)) -> bool {
    let Some(menu) = DRAWING.get() else { return false };
    let at = cpu.esp + 4;
    let argument = |n: u32| cpu.r32(at + n * 4);
    let (x, y) = (argument(0) as i32 as f32, argument(1) as i32 as f32);
    let (sx, sy) = (f32::from_bits(argument(9)), f32::from_bits(argument(10)));
    let sy = if sy < 0.0 { sx } else { sy };
    let (w, h) = (argument(4) as f32 * sx, argument(5) as f32 * sy);

    let [cx, cy] = menu.centre();
    let mouse = ON_SCREEN.get().filter(|_| cpu.r32(cpu.esp) == POINTER_CALL);
    let zoom = if let Some((mx, my)) = mouse {
        // Its tip exactly on the mouse: the game's pixel under it is only as
        // fine as the menu's scale.
        Some(host::d3d::Zoom { scale: menu.scale, from: [x, y], to: [mx as f32, my as f32] })
    } else if x <= 0.0 && y <= 0.0 && x + w >= menu.width && y + h >= menu.height {
        None
    } else if menu.kind == GEM_MENU && (y >= cy + MENU_HEIGHT / 2.0 || y + h <= cy - MENU_HEIGHT / 2.0) {
        let edge_x = if x < cx - MENU_WIDTH / 2.0 { 0.0 } else if x >= cx + MENU_WIDTH / 2.0 { menu.width } else { cx };
        Some(menu.zoom_around([edge_x, if y < cy { 0.0 } else { menu.height }]))
    } else {
        Some(menu.zoom_around([cx, cy]))
    };
    let before = host::d3d::set_zoom(cpu, zoom);
    host::d3d::set_sharp(cpu, zoom.is_some());
    original(cpu);
    host::d3d::set_sharp(cpu, false);
    host::d3d::set_zoom(cpu, before);
    true
}
