//! The launcher's *Anti-aliasing* row (user, 2026-12-11: "anti-aliasing with msaa would be
//! great"): smooths the edges of what the game draws by taking 2, 4 or 8 samples per pixel on
//! the graphics card. The 3D is drawn into framebuffers of the runtime's own, so the window's
//! multisampling would do nothing; `host/d3d.rs` makes a multisampled copy of each target the
//! game draws to and resolves it before anything reads the picture, with the shared crate
//! `recomp-msaa` (`tools/recomp/msaa`, which Glide uses too). The row has no functions to
//! replace: the renderer reads it (`row_msaa`), and `--msaa=N` on the command line wins. The
//! card may offer fewer samples than asked (the log says how many it gave); it costs speed and
//! video memory, most at 8x and high resolutions.
//!
//! launcher-choice: graphics: Anti-aliasing = *Off | 2x | 4x | 8x
