//! The speakers the 3D sounds are drawn for. Like `sound.rs` it holds no
//! function: the runtime reads the choice (`host/audio/spatial.rs`).
//!
//! Stereo pans them between two speakers. Headphones place them round the
//! head with OpenAL Soft's HRTF. Surround 5.1 opens a six-channel stream to the
//! device and puts the 3D sounds in all of its speakers but the subwoofer,
//! which stays silent (the receiver's bass management feeds it); music, speech
//! and the other 2D sounds play in the front pair. It needs *3D sound* on.
//!
//! launcher-choice: Speakers = *Stereo | Headphones | Surround 5.1
