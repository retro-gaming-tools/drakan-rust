//! Aiming without a player: `Dragon.rfl` 0x100342c0 turns an object to where Rynn
//! aims. It checks that the player is Rynn on foot, but not that there is a player at
//! all, and reads address 0xa8 when there is none. UCyborg's AiO patch changes this
//! place; this is a fix of our own, from reading 445's code, and contains nothing of
//! the patch. Without a player there is nobody to aim for, so it does nothing, as it
//! does for a player who isn't Rynn on foot.

use crate::code::*;
use recomp_runtime::Cpu;

/// The engine object `Dragon.rfl` keeps at 0x10185664, the part this reads (see
/// `docs/formats.md`).
struct Engine;

impl Engine {
    const POINTER: u32 = 0x1118_5664;
    /// The player's object, 0 while there is none.
    const PLAYER: u32 = 0x25c;

    fn has_player(cpu: &Cpu) -> bool {
        let engine = cpu.r32(Self::POINTER);
        engine != 0 && cpu.r32(engine + Self::PLAYER) != 0
    }
}

/// Turns an object to Rynn's aim (thiscall, no arguments, no result).
pub fn f_110342c0(cpu: &mut Cpu) {
    if !Engine::has_player(cpu) {
        cpu.pop();
        return;
    }
    o_110342c0(cpu)
}
