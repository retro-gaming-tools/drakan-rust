//! The first inventory after loading a save closes at once (user, 2026-11-21:
//! "slides in and out again", only the first time after a load, on every
//! save, never in a new game).
//!
//! While the inventory is open, the HUD overlay (`Dragon.rfl` 0x101379f0)
//! compares Rynn's position with one stored in her data at +0x782 and closes
//! the inventory once she is too far from it, so the player can't walk away
//! with it open. That reference is written in one place only, `Dragon.rfl`
//! 0x10064b00, part of her state code, which a loaded save hasn't run yet when
//! the player first opens the inventory: the reference is still what that
//! memory held before, Rynn is "far" from it, and the inventory closes on the
//! first frame. After that, later opens find a reference set.
//!
//! The limit is 1024 units (the float at 0x10175188). In the port's own
//! test runs the stale reference was about 60 units off, so the inventory
//! stayed open there; on the user's machine it must have been further.
//!
//! So when the inventory opens (`Dragon.rfl` 0x100814a0, fastcall, ECX = her
//! data + 0x55c, opening only while the open flag at 0x10184fe8 is clear),
//! this stores her position (three floats at +8 in the object at her data's
//! +4, as 0x10064b00 reads it) as both the reference and the current
//! position, as 0x10064b00 would have. Each module is loaded 0x1000000 higher.

use crate::code::*;
use recomp_runtime::Cpu;

/// `Dragon.rfl`'s flag: the inventory is open (0x10184fe8 in the file).
const INVENTORY_OPEN: u32 = 0x1118_4fe8;
/// Where the inventory's data sits in Rynn's, and her reference and current
/// positions in hers.
const INVENTORY: u32 = 0x55c;
const REFERENCE: u32 = 0x782;
const CURRENT: u32 = 0x78e;

/// The game's command handler (`Dragon.rfl` 0x1000d020, cdecl: command, key,
/// pressed, time) runs a key's command on its press and again on its release.
/// For the inventory (0x4030) the press opens it, and the release goes to the
/// close path, which closes only once the bar has stopped sliding: normally
/// the release comes while it still slides, but the first time after a load
/// the bar was already in place, and the release closed it again. The user's
/// trace showed exactly that (open after I's press, close after its release,
/// from 0x1000e70c in this handler). Only presses toggle the inventory now.
pub fn f_1100d020(cpu: &mut Cpu) {
    const INVENTORY_COMMAND: u32 = 0x4030;
    let (command, pressed) = (cpu.r32(cpu.esp + 4), cpu.r32(cpu.esp + 12));
    if command == INVENTORY_COMMAND && pressed == 0 {
        cpu.eax = 1;
        cpu.pop();
        return;
    }
    super::pad_skip::run_callback(cpu)
}

/// Closes the inventory. Tells who closed it (the nearest code addresses on
/// the stack): the first inventory after a load still closed at once with
/// the position fixed (user, 2026-11-21), and the game closes it from
/// several places (the command handler for movement and other commands, the
/// HUD overlay's distance check, the save code).
pub fn f_110815d0(cpu: &mut Cpu) {
    const CLOSING: u32 = 8;
    if cpu.r32(INVENTORY_OPEN) != 0 && cpu.r32(cpu.ecx + CLOSING) == 0 {
        let in_code = |v: u32| (0x401000..0x480000).contains(&v) || (0x1100_1000..0x1120_0000).contains(&v);
        let callers: Vec<String> = (0..200).map(|i| cpu.r32(cpu.esp + i * 4)).filter(|&v| in_code(v)).take(8).map(|v| format!("{v:x}")).collect();
        println!("inventory closes, called from {}", callers.join(","));
    }
    o_110815d0(cpu)
}

/// Opens the inventory.
pub fn f_110814a0(cpu: &mut Cpu) {
    if cpu.r32(INVENTORY_OPEN) == 0 {
        let data = cpu.ecx.wrapping_sub(INVENTORY);
        let player = cpu.r32(data + 4);
        if player != 0 {
            let position: Vec<u32> = (0..3).map(|i| cpu.r32(player + 8 + i * 4)).collect();
            let old: Vec<f32> = (0..3).map(|i| f32::from_bits(cpu.r32(data + REFERENCE + i * 4))).collect();
            let distance = (0..3).map(|i| (f32::from_bits(position[i]) - old[i]).powi(2)).sum::<f32>().sqrt();
            println!("inventory opens: the stored position was {distance:.1} away");
            for (i, value) in position.iter().enumerate() {
                cpu.w32(data + REFERENCE + i as u32 * 4, *value);
                cpu.w32(data + CURRENT + i as u32 * 4, *value);
            }
        }
    }
    o_110814a0(cpu)
}
