//! HUD size. The original draws its HUD (health orb, inventory bar, weapon
//! box) in pixels at a fixed size, placed from the screen's edges, so at high
//! resolutions it gets tiny. This scales it with the screen height, taking
//! 1024x768 as the size the HUD was meant to have (user, 2026-11-21): at
//! "100%" the HUD covers the same share of the screen's height as it does at
//! 1024x768, and it never gets smaller than its pixel size. The other values
//! are relative to that, "Original" keeps the pixel size.
//!
//! `Drakan.exe` 0x437540 draws one 2D sprite (thiscall; 12 arguments the callee
//! pops): x, y, source x, source y, width, height, clip rectangle, flags (1 and
//! 2 mirror, 0x20 turns), colours, x scale, y scale (floats; a negative y scale
//! means the x scale), and one more. Menus, text and the HUD all draw through
//! it, so only sprites drawn while a HUD function runs are scaled:
//! `Dragon.rfl` 0x101379f0 (the in-game overlay: health orb) and 0x10081e90
//! (inventory bar and weapon box), each loaded 0x1000000 higher. Their text
//! goes through the same sprite function from inside them, so it scales too.
//!
//! Each sprite keeps to the screen edge it was placed from: by where its
//! centre is, in the left, middle or right third (and top, middle, bottom),
//! its distance from that edge or from the centre grows by the scale. Sprites
//! larger than half the screen (fades, full-screen pictures) stay as they are.
//! Three groups grow around one point instead, so that their parts stay
//! together: the inventory bar around the bottom centre, the weapon box with
//! its text and icon around the bottom right corner (the overlay draws those
//! between 0x1007fa70, which slides the box, and 0x10081e90), and what is
//! drawn at the mouse (the pointer, an item being carried) around the mouse,
//! whose position is the point that clicks.
//! A line of text in the overlay (messages, names) is placed as a whole, by
//! its measured width, and kept on the screen: glyph by glyph, a line that
//! crosses a third would come apart. `Dragon.rfl` 0x101364e0 draws a line
//! (cdecl: x, y, text, and a fifth argument that picks the font), 0x10136790
//! measures one (cdecl: text, that font). A line's icon, such as the item just
//! picked up, is drawn by another sprite function (see `f_00437c40`).
//!
//! The inventory's clicks: `Dragon.rfl` 0x10080450 compares the pointer with
//! the bar at its original place and size. While it runs, the pointer is taken
//! back through the bar's scaling. The functions it calls that need the
//! pointer on the screen get that: 0x10081700 (the point in the 3D scene, for
//! equipping on Rynn and dropping), 0x10081b20 (compares it with the view's
//! centre) and 0x10080de0 (sets the mouse's position when an item is picked
//! up). The carried item's offset from the pointer stays in original pixels.
//!
//! The size is chosen in the game, not in the launcher, where the player can't
//! see the result (user, 2026-11-21): F8 steps to the next size and shows it
//! in a note at the top, and the choice is kept in settings.ini for the next
//! start. `--mod=hud_scale:150%` still sets it from the command line.
//! The menus follow the same size. The launcher only switches each on or
//! off (`scaled_hud.rs`, `menu_scale.rs`); with both off F8 does nothing.
//!
//! setting-choice: HUD size = Original | 75% | 100% | *125% | 150%

use crate::code::*;
use recomp_runtime::host::hud_layout::AxisMap;
use recomp_runtime::{host, Cpu};
use std::cell::Cell;
use std::sync::atomic::{AtomicU32, Ordering};

/// How many HUD functions are running (they may call each other).
static IN_HUD: AtomicU32 = AtomicU32::new(0);
/// Whether the inventory bar is being drawn, and what's at the mouse.
static IN_BAR: AtomicU32 = AtomicU32::new(0);
static AT_POINTER: AtomicU32 = AtomicU32::new(0);
/// Whether the weapon box's text and icon are being drawn.
static IN_BOX: AtomicU32 = AtomicU32::new(0);

thread_local! {
    /// The pointer on the screen, while the game's copy is in the bar's
    /// original pixels.
    static ON_SCREEN: Cell<Option<(i32, i32)>> = const { Cell::new(None) };
}

thread_local! {
    /// The line of text being drawn in the overlay: its original start and
    /// width.
    static LINE: Cell<Option<(f32, f32)>> = const { Cell::new(None) };
}

/// F8 presses already acted on.
static F8_SEEN: AtomicU32 = AtomicU32::new(0);

/// The size before the player picks one: 125% (user, 2026-11-28).
const DEFAULT: usize = 3;

const NAMES: [&str; 5] = ["Original", "75%", "100%", "125%", "150%"];

/// The size after `chosen` when F8 is pressed, round to the first.
fn next_size(chosen: usize) -> usize {
    (chosen + 1) % NAMES.len()
}

/// Steps the size once for each F8 press since the last look, and says so.
pub(crate) fn follow_f8(cpu: &mut Cpu) {
    let presses = host::f8_presses(cpu);
    let seen = F8_SEEN.swap(presses, Ordering::Relaxed);
    let (hud, menus) = (super::scaled_hud::on(cpu), super::menu_scale::on(cpu));
    if presses == seen || !(hud || menus) {
        return;
    }
    let mut chosen = host::mod_choice(cpu, "hud_scale").unwrap_or(DEFAULT);
    for _ in seen..presses {
        chosen = next_size(chosen);
    }
    host::set_mod_choice(cpu, "hud_scale", chosen);
    // With the scaled HUD off in the launcher, F8 sizes only the menus: the
    // note says so, so that it isn't taken for the HUD's size in play (user,
    // 2026-11-23).
    let note = if hud {
        format!("HUD size {} (F8)", NAMES[chosen])
    } else {
        format!("Menu size {} (F8), HUD not scaled", NAMES[chosen])
    };
    host::show_note(cpu, &note);
}

/// The engine's renderer, which holds the screen's width and height at
/// 0x660 and 0x664.
pub(crate) const RENDERER: u32 = 0x487a2c;

/// `Dragon.rfl`'s copy of the mouse position, and the carried item's offset
/// from it (0x10185ea4 and 0x10185e90, loaded 0x1000000 higher).
const POINTER: u32 = 0x1118_5ea4;
const CARRIED_OFFSET: u32 = 0x1118_5e90;

/// Where 0x10081e90 draws the weapon box from: the one sprite of it that
/// isn't part of the bar.
const WEAPON_BOX_CALL: u32 = 0x1108_1fa6;
/// The overlay's two draws of the lock-on marker (sheet 0x1031): each centres
/// the sprite on the target's point on the screen, so it grows around its
/// own middle and stays on the target.
const MARKER_CALLS: [u32; 2] = [0x1113_828b, 0x1113_83b6];
/// Where the message list (0x10137580) draws a line's icon, such as the item
/// just picked up: the return address of its call.
const MESSAGE_ICON_CALL: u32 = 0x1113_77ad;

/// The share of the screen's height relative to 1024x768, for each row value.
/// 150% is the most (user, 2026-11-22: more is too big).
const SIZES: [f32; 5] = [0.0, 0.75, 1.0, 1.25, 1.5];

pub(crate) fn screen(cpu: &Cpu) -> (f32, f32) {
    let renderer = cpu.r32(RENDERER);
    (cpu.r32(renderer + 0x660) as f32, cpu.r32(renderer + 0x664) as f32)
}

/// The HUD's scale: 1 when the launcher has it off.
fn scale(cpu: &Cpu, height: f32) -> f32 {
    if super::scaled_hud::on(cpu) { chosen_scale(cpu, height) } else { 1.0 }
}

/// The scale of the size chosen with F8, which the menus follow too.
pub(crate) fn chosen_scale(cpu: &Cpu, height: f32) -> f32 {
    let chosen = host::mod_choice(cpu, "hud_scale").unwrap_or(DEFAULT);
    let size = SIZES.get(chosen).copied().unwrap_or(1.0);
    if size == 0.0 {
        return 1.0;
    }
    let scale = size * height / 768.0;
    // At 100% and above the HUD never shrinks below its pixel size.
    if size >= 1.0 { scale.max(1.0) } else { scale }
}

/// Where a sprite from `start` with `length` goes on an axis of `screen`
/// pixels, scaled by `scale` away from the edge or centre it's placed from.
fn place(start: f32, length: f32, screen: f32, scale: f32) -> f32 {
    AxisMap::thirds(start, length, screen, scale).at(start)
}

/// The sprite's scale on one axis that makes `source` pixels of it cover
/// `covered` screen pixels, or `fallback` for an empty sprite.
fn scale_to_cover(covered: f32, source: f32, fallback: f32) -> f32 {
    if source > 0.0 { covered / source } else { fallback }
}

/// Where a line of text starts, placed as a whole and not past the screen's
/// edges, as far as it fits.
fn place_line(start: f32, length: f32, screen: f32, scale: f32) -> f32 {
    place(start, length, screen, scale).min(screen - length * scale).max(0.0)
}

/// The point the inventory bar grows around. The game halves the width with
/// the fraction cut off.
fn bar_anchor(width: f32, height: f32) -> (f32, f32) {
    ((width / 2.0).floor(), height)
}

/// The bar's original pixel that is drawn over screen pixel `pixel`: the
/// inverse of `AxisMap::away_from`, taken at the pixel's middle.
pub(crate) fn original_pixel(pixel: i32, anchor: f32, scale: f32) -> i32 {
    (anchor + (pixel as f32 + 0.5 - anchor) / scale).floor() as i32
}

fn pointer(cpu: &Cpu) -> (i32, i32) {
    (cpu.r32(POINTER) as i32, cpu.r32(POINTER + 4) as i32)
}

/// The pointer in the bar's original pixels.
fn pointer_in_bar(cpu: &Cpu, (x, y): (i32, i32)) -> (i32, i32) {
    let (width, height) = screen(cpu);
    let scale = scale(cpu, height);
    if scale == 1.0 || scale <= 0.0 {
        return (x, y);
    }
    let (ax, ay) = bar_anchor(width, height);
    (original_pixel(x, ax, scale), original_pixel(y, ay, scale))
}

/// Runs `original` with the game's pointer at `position`, then puts it back.
fn with_pointer(cpu: &mut Cpu, position: (i32, i32), original: fn(&mut Cpu)) {
    let before = pointer(cpu);
    cpu.w32(POINTER, position.0 as u32);
    cpu.w32(POINTER + 4, position.1 as u32);
    original(cpu);
    cpu.w32(POINTER, before.0 as u32);
    cpu.w32(POINTER + 4, before.1 as u32);
}

fn with_screen_pointer(cpu: &mut Cpu, original: fn(&mut Cpu)) {
    let position = ON_SCREEN.get().unwrap_or_else(|| pointer(cpu));
    with_pointer(cpu, position, original);
}

/// The inventory's mouse handling: which slot is pointed at, picked up from
/// or dropped on.
pub fn f_11080450(cpu: &mut Cpu) {
    let on_screen = pointer(cpu);
    let in_bar = pointer_in_bar(cpu, on_screen);
    ON_SCREEN.set(Some(on_screen));
    with_pointer(cpu, in_bar, o_11080450);
    ON_SCREEN.set(None);
}

/// The point in the 3D scene under the pointer.
pub fn f_11081700(cpu: &mut Cpu) {
    with_screen_pointer(cpu, o_11081700)
}

/// The slot an item is for, and whether the pointer is near Rynn for it.
pub fn f_11081b20(cpu: &mut Cpu) {
    with_screen_pointer(cpu, o_11081b20)
}

/// Picks an item up (thiscall: slot, item, flag), or lets go with no slot and
/// no item. It puts the mouse at the pointer, so it needs the screen's, and
/// stores the slot's distance from the pointer, which has to be in the bar's
/// pixels.
pub fn f_11080de0(cpu: &mut Cpu) {
    let (slot, flag) = (cpu.r32(cpu.esp + 4), cpu.r32(cpu.esp + 12));
    let on_screen = ON_SCREEN.get().unwrap_or_else(|| pointer(cpu));
    let in_bar = pointer_in_bar(cpu, on_screen);
    with_pointer(cpu, on_screen, o_11080de0);
    // Only then does it measure from the slot; otherwise the offset is fixed.
    if flag == 0 && slot != u32::MAX {
        for (at, shift) in [(CARRIED_OFFSET, on_screen.0 - in_bar.0), (CARRIED_OFFSET + 4, on_screen.1 - in_bar.1)] {
            cpu.w32(at, cpu.r32(at).wrapping_add(shift as u32));
        }
    }
}

pub fn f_00437540(cpu: &mut Cpu) {
    if cpu.trace && cpu.trace_filter.as_deref() == Some("hud") {
        let at = cpu.esp;
        let args: Vec<String> = (1..=12).map(|i| format!("{:x}", cpu.r32(at + i * 4))).collect();
        println!("  sprite from {:x} object {:x} args {} hud {}", cpu.r32(at), cpu.ecx, args.join(","), IN_HUD.load(Ordering::Relaxed));
    }
    if super::map_shape::sprite(cpu, o_00437540) || super::menu_scale::sprite(cpu, o_00437540) {
        return;
    }
    if IN_HUD.load(Ordering::Relaxed) > 0 {
        let (width, height) = screen(cpu);
        let scale = scale(cpu, height);
        let at = cpu.esp;
        let arg = |cpu: &Cpu, n: u32| cpu.r32(at + 4 + n * 4);
        let (x, y) = (arg(cpu, 0) as i32 as f32, arg(cpu, 1) as i32 as f32);
        let (sx, sy) = (f32::from_bits(arg(cpu, 9)), f32::from_bits(arg(cpu, 10)));
        let sy = if sy < 0.0 { sx } else { sy };
        // Flag 0x20 draws the source turned, so width and height swap on screen.
        let (mut w, mut h) = (arg(cpu, 4) as f32 * sx, arg(cpu, 5) as f32 * sy);
        if arg(cpu, 7) & 0x20 != 0 {
            std::mem::swap(&mut w, &mut h);
        }
        if scale != 1.0 && width > 0.0 && height > 0.0 && w <= width / 2.0 && h <= height / 2.0 {
            let anchor = if MARKER_CALLS.contains(&cpu.r32(at)) {
                Some((x + w / 2.0, y + h / 2.0))
            } else if AT_POINTER.load(Ordering::Relaxed) > 0 {
                let (px, py) = pointer(cpu);
                Some((px as f32, py as f32))
            } else if IN_BOX.load(Ordering::Relaxed) > 0 {
                Some((width, height))
            } else if IN_BAR.load(Ordering::Relaxed) > 0 {
                Some(if cpu.r32(at) == WEAPON_BOX_CALL { (width, height) } else { bar_anchor(width, height) })
            } else {
                None
            };
            let (across, down) = match anchor {
                Some((ax, ay)) => (AxisMap::away_from(ax, scale), AxisMap::away_from(ay, scale)),
                None => {
                    let across = match LINE.get() {
                        Some((start, length)) => AxisMap::moved_to(start, place_line(start, length, width, scale), scale),
                        None => AxisMap::thirds(x, w, width, scale),
                    };
                    (across, AxisMap::thirds(y, h, height, scale))
                }
            };
            // Both edges rounded, and the sprite stretched to fill them, so
            // sprites that touch in the original touch on the screen: the
            // health orb's two halves left a dark column between them at some
            // scales when only the start was rounded (user, 2026-12-12).
            let (left, right) = across.span(x, w);
            let (top, bottom) = down.span(y, h);
            // Turned (0x20), the source's width runs down the screen.
            let turned = arg(cpu, 7) & 0x20 != 0;
            let (for_width, for_height) = if turned { (bottom - top, right - left) } else { (right - left, bottom - top) };
            let new_sx = scale_to_cover(for_width, arg(cpu, 4) as f32, sx * scale);
            let new_sy = scale_to_cover(for_height, arg(cpu, 5) as f32, sy * scale);
            cpu.w32(at + 4, left as i32 as u32);
            cpu.w32(at + 8, top as i32 as u32);
            cpu.w32(at + 4 + 9 * 4, new_sx.to_bits());
            cpu.w32(at + 4 + 10 * 4, new_sy.to_bits());
            // Sharp sampling: plain bilinear filtering blurs the pixel font at
            // a scale that isn't a whole number (1.41 at 1080p, "100%").
            host::d3d::set_sharp(cpu, true);
            o_00437540(cpu);
            host::d3d::set_sharp(cpu, false);
            return;
        }
    }
    o_00437540(cpu)
}

/// `Drakan.exe` 0x437c40 draws a sprite that can be turned (thiscall; 10
/// arguments the callee pops: x, y of the top left corner, source x, source y,
/// width, height, flags, colours, scale and angle, both floats). A message
/// line's icon goes through it, so it needs the HUD's scale like the line's
/// text: placed by the same rule as the text, and grown from its corner.
pub fn f_00437c40(cpu: &mut Cpu) {
    let at = cpu.esp;
    if cpu.trace && cpu.trace_filter.as_deref() == Some("hud") {
        let args: Vec<String> = (1..=10).map(|i| format!("{:x}", cpu.r32(at + i * 4))).collect();
        println!("  turned sprite from {:x} object {:x} args {} hud {}", cpu.r32(at), cpu.ecx, args.join(","), IN_HUD.load(Ordering::Relaxed));
    }
    if IN_HUD.load(Ordering::Relaxed) == 0 || cpu.r32(at) != MESSAGE_ICON_CALL {
        return o_00437c40(cpu);
    }
    let (width, height) = screen(cpu);
    let scale = scale(cpu, height);
    if scale == 1.0 || width <= 0.0 || height <= 0.0 {
        return o_00437c40(cpu);
    }
    let arg = |cpu: &Cpu, n: u32| cpu.r32(at + 4 + n * 4);
    let (x, y) = (arg(cpu, 0) as i32 as f32, arg(cpu, 1) as i32 as f32);
    let own = f32::from_bits(arg(cpu, 8));
    let (w, h) = (arg(cpu, 4) as f32 * own, arg(cpu, 5) as f32 * own);
    cpu.w32(at + 4, place(x, w, width, scale).round() as i32 as u32);
    cpu.w32(at + 8, place(y, h, height, scale).round() as i32 as u32);
    cpu.w32(at + 4 + 8 * 4, (own * scale).to_bits());
    host::d3d::set_sharp(cpu, true);
    o_00437c40(cpu);
    host::d3d::set_sharp(cpu, false);
}

fn in_hud(cpu: &mut Cpu, original: fn(&mut Cpu)) {
    follow_f8(cpu);
    IN_HUD.fetch_add(1, Ordering::Relaxed);
    original(cpu);
    IN_HUD.fetch_sub(1, Ordering::Relaxed);
}

/// One line of text.
pub fn f_111364e0(cpu: &mut Cpu) {
    let grouped = [&IN_BOX, &IN_BAR, &AT_POINTER].iter().any(|flag| flag.load(Ordering::Relaxed) > 0);
    if grouped || IN_HUD.load(Ordering::Relaxed) == 0 {
        return o_111364e0(cpu);
    }
    let at = cpu.esp;
    let (start, text, font) = (cpu.r32(at + 4) as i32, cpu.r32(at + 0xc), cpu.r32(at + 0x14));
    let saved = (cpu.eax, cpu.ecx, cpu.edx);
    cpu.push(font);
    cpu.push(text);
    cpu.push(0x1113_64e0); // the return address, which the original only pops
    f_11136790(cpu);
    let length = cpu.eax as i32;
    cpu.esp = at;
    (cpu.eax, cpu.ecx, cpu.edx) = saved;
    let outer = LINE.replace(Some((start as f32, length as f32)));
    o_111364e0(cpu);
    LINE.set(outer);
}

/// The in-game overlay: health orb.
pub fn f_111379f0(cpu: &mut Cpu) {
    in_hud(cpu, o_111379f0)
}

/// Inventory bar and weapon box.
pub fn f_11081e90(cpu: &mut Cpu) {
    IN_BOX.store(0, Ordering::Relaxed);
    IN_BAR.fetch_add(1, Ordering::Relaxed);
    in_hud(cpu, o_11081e90);
    IN_BAR.fetch_sub(1, Ordering::Relaxed);
}

/// Slides the weapon box: the overlay draws the box's text and icon right
/// after, until it draws the bar and the box itself.
pub fn f_1107fa70(cpu: &mut Cpu) {
    o_1107fa70(cpu);
    IN_BOX.store(1, Ordering::Relaxed);
}

/// The mouse pointer, or the item being carried in its place: drawn by the
/// overlay, at the mouse.
pub fn f_1113a560(cpu: &mut Cpu) {
    AT_POINTER.fetch_add(1, Ordering::Relaxed);
    o_1113a560(cpu);
    AT_POINTER.fetch_sub(1, Ordering::Relaxed);
}
