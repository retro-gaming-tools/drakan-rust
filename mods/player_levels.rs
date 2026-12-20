//! The launcher's *Player-made levels* row (user, 2026-12-19: "launcher row for player-made
//! levels"). The engine's developer mode, bit 0x10 of the settings' developer options
//! (`Settings101` at 4, `Drakan.exe` 0x4835ac), is what lets New Game list every `.lvl` under the
//! game folder by its title, so that a level made by a player (the Community Patch's
//! `CommunitySP` folders, Mountain World Sandbox) can be started. The original sets it on the
//! settings window's hidden Developer page, which the port's launcher replaces.
//!
//! The row has no functions to replace: the runtime reads it when the engine reads its settings
//! (`host/developer.rs`) and sets or clears the bit. What else the bit does is handled there
//! and in this file's neighbours: see `docs/development.md`, "Player-made levels".
//!
//! launcher-choice: Player-made levels (developer mode) = *Off | On
