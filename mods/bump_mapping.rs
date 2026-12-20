//! The launcher's *Bump mapping* row, the original settings window's checkbox of that name
//! (user, 2026-12-11: "the bump mapping should be implemented and added as launcher row").
//! Off by default in the original, on by default here (user, 2026-12-13). The engine draws Arokh's scales and the water with environment-mapped
//! bump mapping (Direct3D's `BUMPENVMAP` texture operations, V8U8 bump textures) when the
//! device reports it and the settings' graphics flag 0x100 is set. The row makes the runtime
//! report the two bump operations and a third blend stage and set that flag (`host/d3d.rs`:
//! `bump_mapping`, `settings_read`), and the Direct3D layer then does the bump in its shader.
//! The row has no functions to replace, and `--bump-mapping=on` or `off` on the command line
//! wins.
//!
//! launcher-choice: graphics: Bump mapping = Off | *On
