//! The violence setting, chosen in the launcher. The German release ships
//! censored, and the game's own menu doesn't offer the setting: only
//! `set Violence "N"` in `Drakan.cfg` changes it (user, 2026-11-21):
//! 1 = no blood and no gibs, 2 = blood and gibs, 3 = blood, no gibs (0 is the
//! German default).
//!
//! `Dragon.rfl` keeps the value in a variable named in its settings table
//! (0x10176158: name "Violence" at 0x1017fb5c, value at 0x10185234; the
//! module is loaded 0x1000000 higher). The game reads it when blood or gibs
//! would appear, so this writes the chosen value there each frame, from the
//! input poll at `Drakan.exe` 0x405970, which runs in menus and in play.
//! "Game setting" leaves the value from `Drakan.cfg` alone. The game writes
//! the value it has back to `Drakan.cfg` when it quits. The default is full
//! blood and gibs (user, 2026-11-21).
//!
//! "No blood" writes 0, not the 1 that guides give for it: with 1 the game
//! still puts wounds on characters (message 0x10d4 calls `Dragon.rfl`
//! 0x1008c350, which checks only for a value other than 0), and the user saw
//! blood (English game, 2026-11-23). Only 0, the German default, turns all
//! of it off. 2 and 3 are as the guides say.
//!
//! launcher-choice: Violence = Game setting | No blood | *Blood and gibs | Blood, no gibs

use crate::code::*;
use recomp_runtime::{host, Cpu};

/// `Dragon.rfl`'s Violence variable, where the runtime loads the module.
const VIOLENCE: u32 = 0x1118_5234;

pub fn f_00405970(cpu: &mut Cpu) {
    // The row's values are 0 (game setting), then no blood, blood and gibs, and
    // blood without gibs: the game's 0, 2 and 3.
    let value = match host::mod_choice(cpu, "violence") {
        Some(1) => 0,
        Some(chosen @ 2..=3) => chosen as u32,
        _ => return o_00405970(cpu),
    };
    cpu.w32(VIOLENCE, value);
    o_00405970(cpu)
}
