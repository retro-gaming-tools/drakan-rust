//! Arokh frozen by an enemy, with bump mapping on: the original shows no ice on
//! him, and crashes when he shatters. UCyborg's AiO patch found both ("Fixed ice
//! effect not showing up on Arokh after being frozen by an enemy and game crashing
//! the moment he is supposed to blow into pieces"); this is a fix of our own, from
//! reading 445's code, and contains nothing of the patch.
//!
//! The ice is a second colour per vertex, kept behind the first ones in the model
//! instance's colour array while flag `SECOND_COLOUR` is set (`Dragon.rfl`
//! 0x100bd760 sets it, 0x100be260 writes the colours). `Drakan.exe` 0x447690, which
//! prepares the vertices, copies either the bump coordinates or the second colour,
//! never both, so a bump-mapped model loses its ice. Here the second colour is added
//! after it, and he keeps his relief under the ice.
//!
//! The pieces (`Dragon.rfl` 0x100a4230) get his flags, `BUMP` included, and colours of
//! their own, which tells the engine not to light them. Only lighting allocates the
//! bump coordinates, so a piece has none, and 0x447690 reads them from address 0. Here
//! a model without them is drawn without bump mapping.

use crate::code::*;
use recomp_runtime::Cpu;

/// Bits of a model instance's flags.
mod flag {
    /// One colour per face instead of per vertex.
    pub const FACE_COLOURS: u32 = 1;
    pub const VERTEX_COLOURS: u32 = 2;
    /// The colour array holds a second colour (added to the picture) for each first one.
    pub const SECOND_COLOUR: u32 = 8;
    pub const BUMP: u32 = 0x40;
}

/// A model instance in the level, 0xe8 bytes (see `docs/formats.md`).
struct Model(u32);

impl Model {
    const STATE: u32 = 0x4;
    /// In `STATE`: the colours were set by the game, and the engine doesn't light it.
    const OWN_COLOURS: u32 = 0x2000;
    const FLAGS: u32 = 0x8c;
    const COLOURS: u32 = 0x90;
    const BUMP_COORDINATES: u32 = 0x94;

    fn has_own_colours(&self, cpu: &Cpu) -> bool {
        cpu.r32(self.0 + Self::STATE) & Self::OWN_COLOURS != 0
    }
    fn flags(&self, cpu: &Cpu) -> u32 {
        cpu.r32(self.0 + Self::FLAGS)
    }
    fn set_flags(&self, cpu: &mut Cpu, flags: u32) {
        cpu.w32(self.0 + Self::FLAGS, flags);
    }
    fn colours(&self, cpu: &Cpu) -> u32 {
        cpu.r32(self.0 + Self::COLOURS)
    }
    fn bump_coordinates(&self, cpu: &Cpu) -> u32 {
        cpu.r32(self.0 + Self::BUMP_COORDINATES)
    }
}

/// The engine's array of prepared vertices (`Drakan.exe`, pointer at 0x4885a8).
struct Vertices;

impl Vertices {
    const POINTER: u32 = 0x0048_85a8;
    const SIZE: u32 = 0x38;
    /// The second colour, with the fog in its top byte.
    const SECOND_COLOUR: u32 = 0x14;
}

/// Whether 0x447690 leaves out a second colour this model has.
fn loses_second_colour(flags: u32) -> bool {
    let needed = flag::VERTEX_COLOURS | flag::SECOND_COLOUR | flag::BUMP;
    flags & (needed | flag::FACE_COLOURS) == needed
}

/// The flags to draw a model with.
fn drawable_flags(flags: u32, has_bump_coordinates: bool) -> u32 {
    if has_bump_coordinates { flags } else { flags & !flag::BUMP }
}

/// A vertex's second colour: the model's, and the fog the engine worked out.
fn with_fog(colour: u32, fog: u32) -> u32 {
    colour & 0x00ff_ffff | fog & 0xff00_0000
}

/// Draws a model instance (thiscall). One with colours of its own is never lit, so if
/// it has no bump coordinates now it never gets any: the flag goes for good, and the
/// engine takes its other way to draw, which shows the second colour too.
pub fn f_00446e70(cpu: &mut Cpu) {
    let model = Model(cpu.ecx);
    if model.has_own_colours(cpu) {
        let (flags, has_bump_coordinates) = (model.flags(cpu), model.bump_coordinates(cpu) != 0);
        let drawable = drawable_flags(flags, has_bump_coordinates);
        if drawable != flags {
            model.set_flags(cpu, drawable);
        }
    }
    o_00446e70(cpu)
}

/// Prepares a model instance's vertices (thiscall); the result is their number. A model
/// outside every room isn't lit either, but may be later, so it keeps its flag.
pub fn f_00447690(cpu: &mut Cpu) {
    let model = Model(cpu.ecx);
    let flags = model.flags(cpu);
    let drawable = drawable_flags(flags, model.bump_coordinates(cpu) != 0);
    if drawable != flags {
        model.set_flags(cpu, drawable);
        o_00447690(cpu);
        model.set_flags(cpu, flags);
        return;
    }
    o_00447690(cpu);
    let colours = model.colours(cpu);
    if !loses_second_colour(flags) || colours == 0 {
        return;
    }
    let count = cpu.eax;
    let vertices = cpu.r32(Vertices::POINTER);
    for i in 0..count {
        let at = vertices + i * Vertices::SIZE + Vertices::SECOND_COLOUR;
        let colour = with_fog(cpu.r32(colours + (count + i) * 4), cpu.r32(at));
        cpu.w32(at, colour);
    }
}

#[cfg(test)]
mod tests {
    use super::{drawable_flags, flag, loses_second_colour, with_fog};

    const AROKH: u32 = flag::VERTEX_COLOURS | flag::BUMP;

    #[test]
    fn only_a_frozen_bump_mapped_model_lacks_its_second_colour() {
        assert!(loses_second_colour(AROKH | flag::SECOND_COLOUR));
        assert!(!loses_second_colour(AROKH));
        assert!(!loses_second_colour(flag::VERTEX_COLOURS | flag::SECOND_COLOUR));
        assert!(!loses_second_colour(AROKH | flag::SECOND_COLOUR | flag::FACE_COLOURS));
    }

    #[test]
    fn a_piece_without_bump_coordinates_is_drawn_without_bump_mapping() {
        let piece = AROKH | flag::SECOND_COLOUR;
        assert_eq!(drawable_flags(piece, false), flag::VERTEX_COLOURS | flag::SECOND_COLOUR);
        assert_eq!(drawable_flags(piece, true), piece);
    }

    #[test]
    fn the_second_colour_leaves_the_fog_alone() {
        assert_eq!(with_fog(0xff00_0040, 0x8000_0000), 0x8000_0040);
        assert_eq!(with_fog(0x0012_3456, 0xff00_0000), 0xff12_3456);
    }
}
