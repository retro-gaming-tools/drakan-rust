//! EAX as OpenAL Soft 1.25.2 renders it, the reference every port follows
//! (user, 2026-12-12). DSOAL, DirectSound on OpenAL Soft, hands a game's EAX
//! property sets to OpenAL Soft's own EAX code unchanged, so this is what a
//! game hears there. Followed from `al/effects/reverb.cpp`
//! (`EaxReverbCommitter::translate` for EAX 1.0, the EAX 1.0 presets in
//! `al/eax/api.cpp`) and `alc/alu.cpp` (`CalcAttnSourceParams`, the send by
//! distance). Every environment's parameters are `ROOMS`.
//!
//! What it means for a port: the room is `Eax1::room`; a 3D sound's level into
//! it is `room_send`, without the port's own adjustments of the direct sound
//! (such as a headphones level, which makes up for the HRTF, and the room
//! isn't heard through the HRTF). A 2D sound sends nothing (DSOAL gives
//! non-3D buffers no effect slot).

use crate::{Room, ROOMS};

/// EAX 1.0's listener: an environment and the three numbers a game can set.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Eax1 {
    /// 0 GENERIC to 25 PSYCHOTIC.
    pub environment: usize,
    /// 0 to 1: the level of the late reverb.
    pub volume: f32,
    /// Seconds, 0.1 to 20.
    pub decay_time: f32,
    /// 0 to 2: the high frequencies' decay against the low ones'.
    pub damping: f32,
}

/// EAX 1.0's presets (`eax.h`), by environment: volume, decay time, damping.
/// A game that sets only the environment keeps the other three as they were
/// (OpenAL Soft's EAX 1.0, unlike EAX 2.0, doesn't reset them); these are what
/// a game that sets the whole preset sends.
#[rustfmt::skip]
pub const EAX1_PRESETS: [(f32, f32, f32); 26] = [
    (0.5, 1.493, 0.5), (0.25, 0.1, 0.0), (0.417, 0.4, 0.666), (0.653, 1.499, 0.166),
    (0.208, 0.478, 0.0), (0.5, 2.309, 0.888), (0.403, 4.279, 0.5), (0.5, 3.961, 0.5),
    (0.5, 2.886, 1.304), (0.361, 7.284, 0.332), (0.5, 10.0, 0.3), (0.153, 0.259, 2.0),
    (0.361, 1.493, 0.0), (0.444, 2.697, 0.638), (0.25, 1.752, 0.776), (0.111, 3.145, 0.472),
    (0.111, 2.767, 0.224), (0.194, 7.841, 0.472), (1.0, 1.499, 0.5), (0.097, 2.767, 0.224),
    (0.208, 1.652, 1.5), (0.652, 2.886, 0.25), (1.0, 1.499, 0.0), (0.875, 8.392, 1.388),
    (0.139, 17.234, 0.666), (0.486, 7.563, 0.806),
];

impl Default for Eax1 {
    /// A fresh listener: GENERIC's preset, as OpenAL Soft starts one.
    fn default() -> Eax1 {
        Eax1::preset(0).expect("GENERIC")
    }
}

impl Eax1 {
    /// The whole preset of an environment.
    pub fn preset(environment: usize) -> Option<Eax1> {
        let (volume, decay_time, damping) = *EAX1_PRESETS.get(environment)?;
        Some(Eax1 { environment, volume, decay_time, damping })
    }

    /// The reverb: the environment's parameters, its decay time, damping as the
    /// high frequencies' decay ratio, and the volume as the late reverb's level
    /// (`lReverb = gain_to_mB(volume)`, never above 0 dB). The reflections and
    /// the room's own level stay the environment's. None for an environment past
    /// the table.
    pub fn room(&self) -> Option<Room> {
        let mut room = *ROOMS.get(self.environment)?;
        room.decay_time = self.decay_time.clamp(0.1, 20.0);
        room.decay_hf_ratio = self.damping.clamp(0.1, 2.0);
        room.late_gain = self.volume.clamp(0.0, 1.0);
        Some(room)
    }
}

/// OpenAL Soft's speed of sound and the level a reverb has decayed to after its
/// decay time (-60 dB), from `alc/alu.cpp`.
const SPEED_OF_SOUND: f32 = 343.3;
const DECAYED: f32 = 0.001;

/// How loud a 3D sound goes into the room, against its own level (its volume,
/// before the distance): what OpenAL Soft's mixer gives a source with the
/// automatic send of an EAX environment. Every environment's room rolloff is 0,
/// so the send doesn't fall off as the direct sound does (`direct`, the direct
/// sound's distance factor, 1 at or inside the minimum distance); it only takes
/// on the room's initial decay over `meters` beyond the minimum distance (those
/// are already times the rolloff factor and the meters a unit), so a far sound
/// is wetter than a near one.
pub fn room_send(direct: f32, meters: f32, decay_time: f32) -> f32 {
    let direct = direct.clamp(0.0, 1.0);
    if meters <= 0.0 || decay_time <= 0.0 {
        return 1.0;
    }
    DECAYED.powf(meters / (decay_time * SPEED_OF_SOUND)) * (1.0 - direct) + direct
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn eax1_is_the_environment_with_its_decay_damping_and_late_level() {
        // CAVE, as the engine of Drakan sets it: the preset with its own volume.
        let cave = Eax1::preset(8).unwrap().room().unwrap();
        assert_eq!((cave.decay_time, cave.decay_hf_ratio, cave.late_gain), (2.886, 1.304, 0.5));
        // The rest is the environment's (OpenAL Soft keeps lRoom and lReflections).
        assert_eq!((cave.gain, cave.reflections_gain, cave.density), (ROOMS[8].gain, ROOMS[8].reflections_gain, ROOMS[8].density));
        // Damping 0 is the slowest high frequencies OpenAL allows, volume 0 no late reverb.
        let dry = Eax1 { environment: 1, volume: 0.0, decay_time: 0.0, damping: 0.0 }.room().unwrap();
        assert_eq!((dry.late_gain, dry.decay_hf_ratio, dry.decay_time), (0.0, 0.1, 0.1));
        assert_eq!(Eax1 { environment: 26, ..Eax1::default() }.room(), None);
    }

    #[test]
    fn a_fresh_listener_is_generic() {
        assert_eq!(Eax1::default(), Eax1 { environment: 0, volume: 0.5, decay_time: 1.493, damping: 0.5 });
    }

    #[test]
    fn the_send_stays_near_full_and_a_far_sound_is_wetter() {
        // Inside the minimum distance the send is the sound's level.
        assert_eq!(room_send(1.0, 0.0, 2.0), 1.0);
        // 20 m beyond it in a 2.9 s room: the direct sound fell to a quarter,
        // the send only to about 0.9 (the room's initial decay over 20 m).
        let near = room_send(1.0, 0.0, 2.9);
        let far = room_send(0.25, 20.0, 2.9);
        assert!(far > 0.85 && far < 0.95, "{far}");
        assert!(far / 0.25 > near * 3.5, "relative to the direct sound the room is louder far away");
        // Far beyond the room's decay distance it goes to the direct sound's level.
        assert!((room_send(0.1, 50_000.0, 1.0) - 0.1).abs() < 0.01);
    }
}
