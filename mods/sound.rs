//! The sound settings of the launcher. They change nothing in the game's code:
//! the runtime's DirectSound answers by them (`host/audio.rs`), so this file
//! only gives the launcher its rows and holds no function.
//!
//! 3D sound: the sounds that have a 3D buffer get their place, distance and
//! Doppler shift, and OpenAL Soft pans them (`host/audio/spatial.rs`). Off
//! refuses the 3D interfaces, so that the game mixes plain stereo as before.
//!
//! launcher-choice: 3D sound = Off | *On
