//! The controller's A skips a cut-scene, as Space does (user, 2026-11-26:
//! "in the intro escape opens the menu. space skips the intro").
//!
//! `Dragon.rfl` 0x1000d020 (cdecl: command, key, down, source) is the input
//! object's callback for every bound key. While a sequence with flag 0x40
//! runs (a cut-scene), key Space (DIK 0x39) or Enter (0x1c) sets the
//! sequence player's skip flag and returns; key 1 (Escape) opens the menu.
//! A arrives as joystick key 0x120 and never matches, so while a cut-scene
//! runs it is handed over as Space. Elsewhere A goes through unchanged. In
//! the opening cut-scene, Space (and so A) moves on to its next shot.
//!
//! LT: `Dragon.rfl` 0x10012560, made for flight sticks, reads axis 4 (Ry)
//! itself, whatever the bindings, and sends Jump with key 0x132 forward and
//! Crouch with 0x133 back. LT was that axis, and its Jump was turned into
//! Crouch here (2026-11-26); since 2026-12-12 LT is the joystick button JOY11
//! and Ry stays at rest (`host/dinput.rs`), so it can be bound like any
//! button (`pad_layout`).

use crate::code::*;
use recomp_runtime::Cpu;

/// The engine object `Dragon.rfl` keeps at 0x10185664 (module loaded
/// 0x1000000 higher), the part this reads.
struct Engine;

impl Engine {
    const POINTER: u32 = 0x1118_5664;
    /// The sequence player (`engine[0x6e]`).
    const SEQUENCES: u32 = 0x1b8;
}

/// The sequence player: its running entries and the sequence table.
struct Sequences;

impl Sequences {
    const TABLE: u32 = 0x0c;
    const RUNNING: u32 = 0x18;
    const RUNNING_COUNT: u32 = 0x20;
    /// One running entry: the sequence's index at +4.
    const RUNNING_SIZE: u32 = 0x34;
    const RUNNING_INDEX: u32 = 4;
    /// One sequence: flags at +0xc.
    const SEQUENCE_SIZE: u32 = 0x28;
    const SEQUENCE_FLAGS: u32 = 0x0c;
    const CUT_SCENE: u8 = 0x40;
}

const KEY_SPACE: u32 = 0x39;
const JOYSTICK_A: u32 = 0x120;

/// Whether a cut-scene runs, as 0x1000d020 decides it.
fn cut_scene(cpu: &Cpu) -> bool {
    let engine = cpu.r32(Engine::POINTER);
    if engine == 0 {
        return false;
    }
    let player = cpu.r32(engine + Engine::SEQUENCES);
    if player == 0 {
        return false;
    }
    let count = cpu.r32(player + Sequences::RUNNING_COUNT) as i32;
    let (running, table) = (cpu.r32(player + Sequences::RUNNING), cpu.r32(player + Sequences::TABLE));
    (0..count.max(0) as u32).any(|i| {
        let index = cpu.r32(running + i * Sequences::RUNNING_SIZE + Sequences::RUNNING_INDEX);
        cpu.r8(table + index * Sequences::SEQUENCE_SIZE + Sequences::SEQUENCE_FLAGS) & Sequences::CUT_SCENE != 0
    })
}

/// Tells the check's scripts when a cut-scene is over (`until:cut-scene-over`),
/// so a zone acts in the level after the intro however slowly the game runs.
pub fn register(cpu: &mut Cpu) {
    recomp_runtime::host::script::set_condition(cpu, "cut-scene-over", |cpu| !cut_scene(cpu));
}

/// Runs the input callback (cdecl: command, key, down, source; called at its
/// entry by `inventory_open.rs`, which replaces it) with A as Space while a
/// cut-scene runs.
pub fn run_callback(cpu: &mut Cpu) {
    let key_at = cpu.esp + 8;
    if cpu.r32(key_at) == JOYSTICK_A && cut_scene(cpu) {
        cpu.w32(key_at, KEY_SPACE);
        o_1100d020(cpu);
        cpu.w32(key_at, JOYSTICK_A);
        return;
    }
    o_1100d020(cpu)
}
