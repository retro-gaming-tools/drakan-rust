//! The original's *Enable EAX (Environmental Audio)* box. It holds no
//! function: the runtime answers the engine's EAX property set by it
//! (`host/audio/eax.rs`), and sets the engine's EAX flag as the settings are
//! read (`host/audio.rs`). It needs *3D sound* on.
//!
//! On gives the caves and halls their reverb, as the levels' EAX objects name
//! them; the room is OpenAL Soft's estimate, never compared with the original
//! hardware.
//!
//! launcher-choice: EAX = Off | *On
