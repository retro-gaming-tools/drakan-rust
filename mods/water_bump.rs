//! Purple water with bump mapping on (user, 2026-12-19: "when arokh moves the water turns
//! sometimes purple in this specific scene").
//!
//! With bump mapping the engine draws the water layer with its own texture setup
//! (`Drakan.exe` 0x43da80, flag 0x80000 in the renderer object's flags at +0x164): stage 0
//! is the bump map (`BUMPENVMAPLUMINANCE`, which moves the next stage's coordinates) and
//! stage 1 the water's colour texture. A texture record's second texture (+0x3c) is its bump
//! map. 0x43c630, which draws a terrain face, binds them in that order, the colour texture to
//! stage 1 and the bump map to stage 0, but first asks whether the face's texture is the one
//! the renderer last put on stage 0 (its cache at +0x188) and then binds nothing. After plain
//! faces drawn with the water's texture, the first water face finds just that: stage 0 keeps
//! the colour texture, stage 1 keeps whichever bump map the models used last, and the water
//! is drawn with a bump map as its colour, which the port shows violet. It depends on the
//! faces drawn before, so some frames are right and some are not.
//!
//! Here the cache entry of stage 0 is forgotten before such a face, so the game's own code
//! binds both textures. Nothing else changes: the other setups (models, 0x40000) and faces
//! without a bump map are left to the game.

use crate::code::*;
use recomp_runtime::Cpu;

/// The renderer object (`Drakan.exe` pointer at 0x487a28): its flags and the texture it
/// believes is on stage 0 (a texture record, not a Direct3D texture).
struct Renderer(u32);

impl Renderer {
    const POINTER: u32 = 0x0048_7a28;
    const FLAGS: u32 = 0x164;
    const STAGE_0_TEXTURE: u32 = 0x188;

    fn flags(&self, cpu: &Cpu) -> u32 {
        cpu.r32(self.0 + Self::FLAGS)
    }
    fn forget_stage_0(&self, cpu: &mut Cpu) {
        cpu.w32(self.0 + Self::STAGE_0_TEXTURE, 0);
    }
}

/// Bits of the renderer's flags.
mod flag {
    /// The models' bump setup (0x43dda0): the colour texture on stage 0, the bump map on 1.
    pub const MODEL_BUMP: u32 = 0x40000;
    /// The water's bump setup (0x43da80): the bump map on stage 0, the colour texture on 1.
    pub const WATER_BUMP: u32 = 0x80000;
}

/// A texture record: the offset of its bump map, 0 for none.
const BUMP_MAP: u32 = 0x3c;

/// Whether a face must have its textures bound again: the water setup is on (and not the
/// models'), and the face's texture has a bump map. The game's shortcut would otherwise leave
/// stage 0 as the last plain face left it.
pub fn must_bind_again(flags: u32, has_bump_map: bool) -> bool {
    flags & (flag::WATER_BUMP | flag::MODEL_BUMP) == flag::WATER_BUMP && has_bump_map
}

/// Draws a face of the terrain (thiscall: vertices, their number, the texture record).
pub fn f_0043c630(cpu: &mut Cpu) {
    let record = cpu.r32(cpu.esp.wrapping_add(12));
    let renderer = Renderer(cpu.r32(Renderer::POINTER));
    if renderer.0 != 0 && record != 0 {
        let has_bump_map = cpu.r32(record.wrapping_add(BUMP_MAP)) != 0;
        if must_bind_again(renderer.flags(cpu), has_bump_map) {
            renderer.forget_stage_0(cpu);
        }
    }
    o_0043c630(cpu)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_water_face_with_a_bump_map_binds_its_textures_again() {
        // The renderer's flags as the trace of the purple water showed them.
        assert!(must_bind_again(0x18d105, true));
    }

    #[test]
    fn other_faces_and_setups_are_left_to_the_game() {
        // No bump map on the face.
        assert!(!must_bind_again(0x18d105, false));
        // The water setup is off.
        assert!(!must_bind_again(0x10d105, true));
        // The models' setup is on as well: the textures go the other way round.
        assert!(!must_bind_again(0x1cd105, true));
        assert!(!must_bind_again(flag::MODEL_BUMP, true));
    }
}
