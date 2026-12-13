//! Sound shared by the recompiled games' runtimes: 3D sound, reverb, speaker
//! setups and lower output qualities. OpenAL Soft renders the 3D sound through
//! its loopback device, which opens no sound device of its own: the runtime
//! asks for frames and adds them to its mix, so everything else about sound,
//! headless test runs included, stays the runtime's.
//!
//! A port uses it with `"recompOpenAl": true` in `port.json`, which brings this
//! crate and the OpenAL Soft library into its builds.

pub mod eax;
mod lefthanded;
mod matrix;
mod openal;
mod playback;
mod quality;
mod rooms;
pub mod speaker_test;

pub use lefthanded::{direction, right_of};
pub use openal::{Layout, Renderer, Sound, Stream};
pub use playback::Playback;
pub use quality::Quality;
pub use rooms::{Room, ROOMS};

/// Frames a second of everything rendered here: the runtimes' mixing rate.
pub const RATE: u32 = 44_100;
