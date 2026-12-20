//! The fog distance: the Options page's *Max Fog Distance* bar reaches 100% in the
//! game (the variable `FogDistance` is 12 to 30 there, 40% to 100%). Players of the
//! AiO and Community patches use up to 200% (60), the value of the original's
//! "foghack" cheat. Here the bar reaches 200% too (user, 2026-12-19: no launcher row,
//! "the player can adjust it ingame"). Nothing changes until the bar is moved past
//! 100%.
//!
//! `Dragon.rfl` (loaded 0x1000000 higher): the variable is at 0x101851b8, the
//! settings table's entry for "FogDistance" is at 0x101760c8. The Options page sets
//! the bar's range with 0x10134560 (thiscall, minimum and maximum as float bits; the
//! call from 0x101419f0 gives 12.0 and 30.0), and 0x10016fc0 applies the value
//! (cdecl, value and force). With force 0 it clamps the value between the level's own
//! minimum and maximum, 12 and 30 in the stock level that was checked, so 200% would
//! come to nothing there; with force 1, the way the cheat calls it, the value goes
//! through as it is. A value up to 100% keeps force 0, so a level that limits its own
//! fog lower still does as in the original. The Community Patch's levels carry
//! visibility data for 200%; the stock ones don't, so geometry may pop in above 100%
//! there (AiO says the same of its `IgnoreMaxFogDepth`).
//!
//! The game's own keys that step the distance (commands 0x4053 and 0x4054, not bound
//! in the default `Drakan.cfg`) stop at 30 in the game's code.

use crate::code::*;
use recomp_runtime::Cpu;

/// The stock maximum, 100%.
const STOCK_MAX: i32 = 30;
/// The bar's range as the game sets it, as float bits: 12.0 and 30.0, and the new 60.0 (200%).
const RANGE_MIN_BITS: u32 = 0x4140_0000;
const RANGE_MAX_BITS: u32 = 0x41f0_0000;
const RANGE_NEW_MAX_BITS: u32 = 0x4270_0000;

/// The bar's maximum (float bits): 200% for the Options page's own range of 12.0 to
/// 30.0, any other slider's stays.
pub fn bar_maximum(minimum: u32, maximum: u32) -> u32 {
    if minimum == RANGE_MIN_BITS && maximum == RANGE_MAX_BITS {
        RANGE_NEW_MAX_BITS
    } else {
        maximum
    }
}

/// Whether a fog distance is applied without the level's own limit: only above 100%.
pub fn beyond_the_level_limit(value: i32) -> bool {
    value > STOCK_MAX
}

/// Sets a slider's range (thiscall: minimum, maximum).
pub fn f_11134560(cpu: &mut Cpu) {
    let minimum = cpu.r32(cpu.esp.wrapping_add(4));
    let maximum = cpu.r32(cpu.esp.wrapping_add(8));
    let wanted = bar_maximum(minimum, maximum);
    if wanted != maximum {
        cpu.w32(cpu.esp.wrapping_add(8), wanted);
    }
    o_11134560(cpu)
}

/// Applies the fog distance (cdecl: value, force).
pub fn f_11016fc0(cpu: &mut Cpu) {
    if beyond_the_level_limit(cpu.r32(cpu.esp.wrapping_add(4)) as i32) {
        // Force: the level's own limit doesn't clamp the value.
        cpu.w32(cpu.esp.wrapping_add(8), 1);
    }
    o_11016fc0(cpu)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_bar_reaches_200_percent_only_for_the_fog_bar() {
        assert_eq!(bar_maximum(RANGE_MIN_BITS, RANGE_MAX_BITS), RANGE_NEW_MAX_BITS);
        // The page's other slider (5.0 to 15.0) keeps its range.
        assert_eq!(bar_maximum(0x40a0_0000, 0x4170_0000), 0x4170_0000);
        assert_eq!(f32::from_bits(RANGE_NEW_MAX_BITS), 60.0);
        assert_eq!(f32::from_bits(RANGE_MIN_BITS), 12.0);
        assert_eq!(f32::from_bits(RANGE_MAX_BITS), 30.0);
    }

    #[test]
    fn only_a_value_above_100_percent_skips_the_levels_limit() {
        assert!(!beyond_the_level_limit(12));
        assert!(!beyond_the_level_limit(24));
        assert!(!beyond_the_level_limit(30));
        assert!(beyond_the_level_limit(31));
        assert!(beyond_the_level_limit(60));
    }
}
