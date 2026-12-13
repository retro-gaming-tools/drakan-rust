//! The original's *Enable A3D Support* box. It holds no function: the engine's
//! own A3D creation (Aureal's driver) can't exist here, so the runtime never
//! lets the engine ask for it, and does what A3D was for itself
//! (`host/audio/spatial.rs`).
//!
//! On places the 3D sounds with OpenAL Soft's HRTF whichever of *Stereo* and
//! *Headphones* is chosen, as A3D's did on two speakers; *Surround 5.1* keeps
//! its six channels. It needs *3D sound* on. It isn't Aureal's HRTF.
//!
//! launcher-choice: A3D = Off | *On
