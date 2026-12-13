//! Hor+ view on wide screens. The engine keeps the horizontal field of view
//! and derives the vertical one from the screen's shape, so at 16:9 the top
//! and bottom of the 4:3 view are cut off and the camera looks nearer (user,
//! 2026-11-24: "when using a 16:9 resolution the camera is much nearer to
//! rynn than with 4:3"). This keeps the vertical field of view at 4:3's and
//! widens the horizontal one instead.
//!
//! `Drakan.exe` 0x43a9a0 (renderer vtable +0x1c, SetFov) stores the focal
//! length `64 / tan(fov / 2)` and calls 0x43a9e0 (vtable +0x20, SetViewport;
//! thiscall: x, y, width, height, 0 meaning the screen's), which derives from
//! it the projection, the frustum's side planes (half-extents 64 and 64 * h / w
//! in focal units) and a factor `16 / (f - 60)`. So the projection and the
//! culling both follow the focal length: scaling it by `(4/3) / (w/h)` before
//! SetViewport widens the view and its clipping together. The unscaled focal
//! length is kept here, so a repeated SetViewport doesn't scale it twice, and
//! the factor is worked out from it, as the original's (a scaled focal length
//! can fall below 60). Screens 4:3 or narrower are left alone.
//!
//! launcher: graphics: Adjusted widescreen (no cut-off)

use crate::code::*;
use recomp_runtime::{host, Cpu};
use std::cell::Cell;

/// The engine's renderer object (`Drakan.exe` global 0x487a2c): only the
/// fields this mod reads or writes (see `docs/formats.md`).
struct Renderer(u32);

impl Renderer {
    const SCREEN_WIDTH: u32 = 0x660;
    const SCREEN_HEIGHT: u32 = 0x664;
    const FOCAL: u32 = 0x684;
    const DISTANCE_FACTOR: u32 = 0x688;

    fn screen(&self, cpu: &Cpu) -> (u32, u32) {
        (cpu.r32(self.0 + Self::SCREEN_WIDTH), cpu.r32(self.0 + Self::SCREEN_HEIGHT))
    }
    fn focal(&self, cpu: &Cpu) -> f32 {
        f32::from_bits(cpu.r32(self.0 + Self::FOCAL))
    }
    fn set_focal(&self, cpu: &mut Cpu, value: f32) {
        cpu.w32(self.0 + Self::FOCAL, value.to_bits());
    }
    fn set_distance_factor(&self, cpu: &mut Cpu, value: f32) {
        cpu.w32(self.0 + Self::DISTANCE_FACTOR, value.to_bits());
    }
}

thread_local! {
    /// The focal length the game set, and the scaled one written in its place.
    static FOCAL: Cell<(f32, f32)> = const { Cell::new((0.0, f32::NAN)) };
}

/// How much to scale the focal length for a view `width` x `height`.
fn scale(width: f32, height: f32) -> f32 {
    if width <= 0.0 || height <= 0.0 {
        return 1.0;
    }
    ((4.0 / 3.0) / (width / height)).min(1.0)
}

/// SetViewport.
pub fn f_0043a9e0(cpu: &mut Cpu) {
    if !host::mod_enabled(cpu, "wide_view") {
        return o_0043a9e0(cpu);
    }
    let renderer = Renderer(cpu.ecx);
    let (screen_width, screen_height) = renderer.screen(cpu);
    let (mut width, mut height) = (cpu.r32(cpu.esp + 12), cpu.r32(cpu.esp + 16));
    if width == 0 || height == 0 {
        (width, height) = (screen_width, screen_height);
    }
    let (mut base, scaled) = FOCAL.get();
    let now = renderer.focal(cpu);
    if now.to_bits() != scaled.to_bits() {
        base = now;
    }
    let focal = base * scale(width as f32, height as f32);
    renderer.set_focal(cpu, focal);
    FOCAL.set((base, focal));
    o_0043a9e0(cpu);
    renderer.set_distance_factor(cpu, 16.0 / (base - 60.0));
}

#[cfg(test)]
mod tests {
    use super::scale;

    #[test]
    fn keeps_the_vertical_view_of_four_by_three() {
        assert_eq!(scale(640.0, 480.0), 1.0);
        assert_eq!(scale(1280.0, 1024.0), 1.0);
        assert!((scale(1920.0, 1080.0) - 0.75).abs() < 1e-6);
        assert!((scale(2560.0, 1440.0) - 0.75).abs() < 1e-6);
        assert!((scale(1920.0, 1200.0) - 0.833_333).abs() < 1e-5);
        assert_eq!(scale(0.0, 0.0), 1.0);
    }
}
