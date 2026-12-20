//! Lens flares: `Dragon.rfl` 0x100a3ca0 gives a flare its brightness by counting the points
//! of a small box around it where the depth buffer shows nothing nearer. For that it locks
//! the whole depth buffer, every frame for every flare. The runtime reads the depth back from
//! the graphics card for a lock, which is slow for a whole screen, so this tells it which box
//! the test looks at. The test itself is the game's. (Its box went one row and one column past
//! the buffer's end at the screen's edges, as UCyborg's AiO patch found: `recompPatches` in
//! `port.json`, our own fix.)

use crate::code::*;
use recomp_runtime::host::d3d;
use recomp_runtime::Cpu;

/// A lens flare in `Dragon.rfl`, the part this reads (see `docs/formats.md`).
struct Flare(u32);

impl Flare {
    /// Where it is on the screen, in pixels.
    const X: u32 = 0x10;
    const Y: u32 = 0x14;

    fn at(&self, cpu: &Cpu) -> [f32; 2] {
        [Self::X, Self::Y].map(|offset| f32::from_bits(cpu.r32(self.0 + offset)))
    }
}

/// The box (left, top, right, bottom, the last two not included) whose depths the test reads
/// for a flare at `x`, `y`: from 5 pixels before it, or from the screen's edge, 10 further.
fn tested_box([x, y]: [f32; 2]) -> [i32; 4] {
    const BEFORE: i32 = 5;
    const SIZE: i32 = 10;
    let [left, top] = [x, y].map(|place| (place as i32).saturating_sub(BEFORE).max(0));
    [left, top, left.saturating_add(SIZE + 1), top.saturating_add(SIZE + 1)]
}

/// Gives a flare its brightness (thiscall, no arguments).
pub fn f_110a3ca0(cpu: &mut Cpu) {
    let this = cpu.ecx;
    let area = tested_box(Flare(this).at(cpu));
    d3d::set_depth_area(cpu, Some(area));
    o_110a3ca0(cpu);
    d3d::set_depth_area(cpu, None);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_box_lies_round_the_flare() {
        assert_eq!(tested_box([322.6, 153.6]), [317, 148, 328, 159]);
    }

    #[test]
    fn the_box_starts_at_the_screens_edge() {
        assert_eq!(tested_box([2.0, -40.0]), [0, 0, 11, 11]);
        // A flare behind the camera can be anywhere.
        assert_eq!(tested_box([f32::INFINITY, f32::NEG_INFINITY]), [i32::MAX - 5, 0, i32::MAX, 11]);
    }
}
