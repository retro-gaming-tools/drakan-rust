//! The map at its own shape. The original stretches its 640x480 picture over
//! whatever the screen is, so on a wide one it is squashed (user, 2026-11-22:
//! show it unstretched, with a launcher switch, off being the original's).
//!
//! `Dragon.rfl` 0x1013be50 is the map window's handler (thiscall: argument,
//! message); message 9 draws it: six tiles of the picture and the markers,
//! through the sprite function with x scale width/640 and y scale height/480,
//! then the player's arrow, a 3D model placed over the pixel it works out from
//! the map position it keeps at +0x68 and +0x6c, in the picture's pixels.
//! While that message runs, the sprites are moved and narrowed around the
//! screen's centre, and the arrow's position is the picture's pixel that lies
//! on the same spot of the stretched picture.
//!
//! launcher: graphics: Unstretched map

use super::hud_scale;
use crate::code::*;
use recomp_runtime::{host, Cpu};
use std::cell::Cell;

const DRAW: u32 = 9;
const PLAYER: u32 = 0x68;
const PICTURE: [f32; 2] = [640.0, 480.0];

#[derive(Clone, Copy)]
struct Shape {
    screen: [f32; 2],
    /// How much of each axis of the screen the picture takes.
    share: [f32; 2],
}

/// The map window's draw message in progress.
#[derive(Clone, Copy)]
enum Drawing {
    No,
    /// Drawn as the original does (stretched, or a screen of the picture's
    /// shape), but with sharp sampling.
    Stretched,
    Reshaped(Shape),
}

thread_local! {
    static DRAWING: Cell<Drawing> = const { Cell::new(Drawing::No) };
}

impl Shape {
    /// None when the screen has the picture's shape.
    fn of(screen: [f32; 2]) -> Option<Shape> {
        let stretch = [screen[0] / PICTURE[0], screen[1] / PICTURE[1]];
        let even = stretch[0].min(stretch[1]);
        let share = stretch.map(|axis| even / axis);
        (even > 0.0 && (share[0] < 0.999 || share[1] < 0.999)).then_some(Shape { screen, share })
    }
}

/// The map window's messages.
pub fn f_1113be50(cpu: &mut Cpu) {
    if cpu.r32(cpu.esp + 8) != DRAW {
        return o_1113be50(cpu);
    }
    let (width, height) = hud_scale::screen(cpu);
    let shape = Shape::of([width, height]).filter(|_| host::mod_enabled(cpu, "map_shape"));
    let Some(shape) = shape else {
        // The sharp sampling is a fix, not part of the row: the stretched map
        // showed the light pixels along its right edge too (user, 2026-12-10).
        let outer = DRAWING.replace(Drawing::Stretched);
        o_1113be50(cpu);
        DRAWING.set(outer);
        return;
    };
    let at = [cpu.ecx + PLAYER, cpu.ecx + PLAYER + 4];
    let kept = at.map(|address| cpu.r32(address));
    for axis in 0..2 {
        let middle = PICTURE[axis] / 2.0;
        let moved = middle + (kept[axis] as i32 as f32 - middle) * shape.share[axis];
        cpu.w32(at[axis], moved.round() as i32 as u32);
    }
    let outer = DRAWING.replace(Drawing::Reshaped(shape));
    o_1113be50(cpu);
    DRAWING.set(outer);
    black_bars(cpu, shape);
    for axis in 0..2 {
        cpu.w32(at[axis], kept[axis]);
    }
}

/// Paints the screen beside the picture black, as a 4:3 screen has none: the
/// game is drawn behind the map, and showed in the bars (user, 2026-11-23,
/// with stray light pixels along the picture's right edge, where its narrowed
/// tiles end between pixels). The picture's edges are taken inward by a pixel,
/// so that those half-covered columns are black too.
fn black_bars(cpu: &mut Cpu, shape: Shape) {
    let [width, height] = shape.screen;
    let picture = width * shape.share[0];
    let left = ((width - picture) / 2.0).ceil() as i32 + 1;
    let right = ((width + picture) / 2.0).floor() as i32 - 1;
    let (width, height) = (width as i32, height as i32);
    if shape.share[0] < 0.999 {
        host::d3d::fill_area(cpu, [0, 0, left, height], 0);
        host::d3d::fill_area(cpu, [right, 0, width, height], 0);
        // The narrowed tiles can also stop a row short of the screen's top or
        // bottom (1280x800: a grey line under the bottom right tiles).
        host::d3d::fill_area(cpu, [0, 0, width, 1], 0);
        host::d3d::fill_area(cpu, [0, height - 1, width, height], 0);
    }
    if shape.share[1] < 0.999 {
        let picture = height as f32 * shape.share[1];
        let top = ((height as f32 - picture) / 2.0).ceil() as i32 + 1;
        let bottom = ((height as f32 + picture) / 2.0).floor() as i32 - 1;
        host::d3d::fill_area(cpu, [0, 0, width, top], 0);
        host::d3d::fill_area(cpu, [0, bottom, width, height], 0);
    }
}

/// A 2D sprite (`Drakan.exe` 0x437540, whose hook is in `hud_scale`): draws it
/// and returns true while the map is being drawn.
pub(crate) fn sprite(cpu: &mut Cpu, original: fn(&mut Cpu)) -> bool {
    let shape = match DRAWING.get() {
        Drawing::No => return false,
        Drawing::Stretched => {
            host::d3d::set_sharp(cpu, true);
            original(cpu);
            host::d3d::set_sharp(cpu, false);
            return true;
        }
        Drawing::Reshaped(shape) => shape,
    };
    let at = cpu.esp + 4;
    let scale = [f32::from_bits(cpu.r32(at + 9 * 4)), f32::from_bits(cpu.r32(at + 10 * 4))];
    // A negative y scale means the x scale.
    let scale = [scale[0], if scale[1] < 0.0 { scale[0] } else { scale[1] }];
    for axis in 0..2 {
        let place = at + axis as u32 * 4;
        let middle = shape.screen[axis] / 2.0;
        let moved = middle + (cpu.r32(place) as i32 as f32 - middle) * shape.share[axis];
        cpu.w32(place, moved.floor() as i32 as u32);
        cpu.w32(at + (9 + axis as u32) * 4, (scale[axis] * shape.share[axis]).to_bits());
    }
    // Sharp sampling keeps each tile's samples inside its own rectangle: with
    // plain filtering, a tile whose edge falls between screen pixels blended
    // in the texels beyond it (wrapped round to the tile's other side), the
    // light pixels along the right edges at 2560x1440 (user, 2026-11-24). The
    // menus and HUD draw the same way when scaled.
    host::d3d::set_sharp(cpu, true);
    original(cpu);
    host::d3d::set_sharp(cpu, false);
    true
}
