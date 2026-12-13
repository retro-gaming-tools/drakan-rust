//! The launcher's switch for the scaled HUD (user, 2026-11-22: what the port
//! changes in the original's interface is optional). Off, the health orb,
//! inventory and weapon box are the original's: their pixel size, at their
//! own places. The size itself is F8's in the game (`hud_scale.rs`), and the
//! menus have their own switch (`menu_scale.rs`), so each works without the
//! other.
//!
//! launcher: graphics: Scaled HUD

use recomp_runtime::{host, Cpu};

pub(crate) fn on(cpu: &Cpu) -> bool {
    host::mod_enabled(cpu, "scaled_hud")
}
