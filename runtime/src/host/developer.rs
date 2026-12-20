//! The launcher's *Player-made levels* row (`mods/player_levels.rs`): the engine's developer mode.
//!
//! `Settings101`'s developer options (offset 4, at 0x4835ac in `Drakan.exe`) hold 0x1, the
//! statistics switch (F5 flips it in play), and 0x10, developer mode. With 0x10 set, New Game
//! opens a list of every `.lvl` under the game folder, by title, instead of the difficulty
//! screen and the campaign's first level. The original sets the bit on the hidden Developer page
//! of its settings window, which the port never opens, so the row decides: the bit follows it
//! each time the engine reads its settings, whatever a saved block says.

use crate::cpu::Cpu;

/// The developer options word in `Settings101`.
const DEVELOPER_OPTIONS: u32 = 4;
/// Developer mode: the list of levels, the developer commands.
pub(crate) const DEVELOPER_MODE: u32 = 0x10;

/// The developer options as the row says: only bit 0x10 follows it, the statistics switch and
/// any other bit stay as saved.
pub(crate) fn developer_options(saved: u32, player_levels: bool) -> u32 {
    if player_levels {
        saved | DEVELOPER_MODE
    } else {
        saved & !DEVELOPER_MODE
    }
}

/// Whether the launcher's *Player-made levels* row is *On* (off when there is no row).
pub(crate) fn player_levels(cpu: &Cpu) -> bool {
    crate::host::mod_choice(cpu, "player_levels") == Some(1)
}

/// The engine's `Settings101` block was just read to `data`: set or clear developer mode by the row.
pub(crate) fn settings_read(cpu: &mut Cpu, data: u32, size: u32) {
    if size < DEVELOPER_OPTIONS + 4 {
        return;
    }
    let saved = cpu.r32(data + DEVELOPER_OPTIONS);
    let options = developer_options(saved, player_levels(cpu));
    if options != saved {
        crate::host::patch445::log_line(&format!("player-made levels: the saved settings' developer options {saved:#x} are {options:#x} by the launcher's row"));
        cpu.w32(data + DEVELOPER_OPTIONS, options);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_row_sets_only_the_developer_mode_bit() {
        assert_eq!(developer_options(0, true), 0x10);
        assert_eq!(developer_options(0x1, true), 0x11, "the statistics switch stays");
        assert_eq!(developer_options(0x11, false), 0x1, "off clears the bit and keeps the switch");
        assert_eq!(developer_options(0x10, false), 0, "a saved developer mode is cleared by Off");
        assert_eq!(developer_options(0x10, true), 0x10);
    }
}
