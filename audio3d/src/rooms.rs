//! The 26 EAX environments, GENERIC to PSYCHOTIC in EAX's numbering, as
//! reverb parameters: the values of OpenAL Soft 1.25.2's `efx-presets.h`
//! (`EFX_REVERB_PRESET_*`), which the fields' names follow.

/// One environment's EAX reverb parameters.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Room {
    pub density: f32,
    pub diffusion: f32,
    pub gain: f32,
    pub gain_hf: f32,
    pub gain_lf: f32,
    pub decay_time: f32,
    pub decay_hf_ratio: f32,
    pub decay_lf_ratio: f32,
    pub reflections_gain: f32,
    pub reflections_delay: f32,
    pub reflections_pan: [f32; 3],
    pub late_gain: f32,
    pub late_delay: f32,
    pub late_pan: [f32; 3],
    pub echo_time: f32,
    pub echo_depth: f32,
    pub modulation_time: f32,
    pub modulation_depth: f32,
    pub air_absorption_gain_hf: f32,
    pub hf_reference: f32,
    pub lf_reference: f32,
    pub room_rolloff: f32,
    pub decay_hf_limit: bool,
}

/// By EAX environment number.
#[rustfmt::skip]
pub const ROOMS: [Room; 26] = [
    // GENERIC
    Room { density: 1.0000, diffusion: 1.0000, gain: 0.3162, gain_hf: 0.8913, gain_lf: 1.0000, decay_time: 1.4900, decay_hf_ratio: 0.8300, decay_lf_ratio: 1.0000,
        reflections_gain: 0.0500, reflections_delay: 0.0070, reflections_pan: [0.0000, 0.0000, 0.0000], late_gain: 1.2589, late_delay: 0.0110, late_pan: [0.0000, 0.0000, 0.0000],
        echo_time: 0.2500, echo_depth: 0.0000, modulation_time: 0.2500, modulation_depth: 0.0000, air_absorption_gain_hf: 0.9943, hf_reference: 5000.0000, lf_reference: 250.0000,
        room_rolloff: 0.0000, decay_hf_limit: true },
    // PADDEDCELL
    Room { density: 0.1715, diffusion: 1.0000, gain: 0.3162, gain_hf: 0.0010, gain_lf: 1.0000, decay_time: 0.1700, decay_hf_ratio: 0.1000, decay_lf_ratio: 1.0000,
        reflections_gain: 0.2500, reflections_delay: 0.0010, reflections_pan: [0.0000, 0.0000, 0.0000], late_gain: 1.2691, late_delay: 0.0020, late_pan: [0.0000, 0.0000, 0.0000],
        echo_time: 0.2500, echo_depth: 0.0000, modulation_time: 0.2500, modulation_depth: 0.0000, air_absorption_gain_hf: 0.9943, hf_reference: 5000.0000, lf_reference: 250.0000,
        room_rolloff: 0.0000, decay_hf_limit: true },
    // ROOM
    Room { density: 0.4287, diffusion: 1.0000, gain: 0.3162, gain_hf: 0.5929, gain_lf: 1.0000, decay_time: 0.4000, decay_hf_ratio: 0.8300, decay_lf_ratio: 1.0000,
        reflections_gain: 0.1503, reflections_delay: 0.0020, reflections_pan: [0.0000, 0.0000, 0.0000], late_gain: 1.0629, late_delay: 0.0030, late_pan: [0.0000, 0.0000, 0.0000],
        echo_time: 0.2500, echo_depth: 0.0000, modulation_time: 0.2500, modulation_depth: 0.0000, air_absorption_gain_hf: 0.9943, hf_reference: 5000.0000, lf_reference: 250.0000,
        room_rolloff: 0.0000, decay_hf_limit: true },
    // BATHROOM
    Room { density: 0.1715, diffusion: 1.0000, gain: 0.3162, gain_hf: 0.2512, gain_lf: 1.0000, decay_time: 1.4900, decay_hf_ratio: 0.5400, decay_lf_ratio: 1.0000,
        reflections_gain: 0.6531, reflections_delay: 0.0070, reflections_pan: [0.0000, 0.0000, 0.0000], late_gain: 3.2734, late_delay: 0.0110, late_pan: [0.0000, 0.0000, 0.0000],
        echo_time: 0.2500, echo_depth: 0.0000, modulation_time: 0.2500, modulation_depth: 0.0000, air_absorption_gain_hf: 0.9943, hf_reference: 5000.0000, lf_reference: 250.0000,
        room_rolloff: 0.0000, decay_hf_limit: true },
    // LIVINGROOM
    Room { density: 0.9766, diffusion: 1.0000, gain: 0.3162, gain_hf: 0.0010, gain_lf: 1.0000, decay_time: 0.5000, decay_hf_ratio: 0.1000, decay_lf_ratio: 1.0000,
        reflections_gain: 0.2051, reflections_delay: 0.0030, reflections_pan: [0.0000, 0.0000, 0.0000], late_gain: 0.2805, late_delay: 0.0040, late_pan: [0.0000, 0.0000, 0.0000],
        echo_time: 0.2500, echo_depth: 0.0000, modulation_time: 0.2500, modulation_depth: 0.0000, air_absorption_gain_hf: 0.9943, hf_reference: 5000.0000, lf_reference: 250.0000,
        room_rolloff: 0.0000, decay_hf_limit: true },
    // STONEROOM
    Room { density: 1.0000, diffusion: 1.0000, gain: 0.3162, gain_hf: 0.7079, gain_lf: 1.0000, decay_time: 2.3100, decay_hf_ratio: 0.6400, decay_lf_ratio: 1.0000,
        reflections_gain: 0.4411, reflections_delay: 0.0120, reflections_pan: [0.0000, 0.0000, 0.0000], late_gain: 1.1003, late_delay: 0.0170, late_pan: [0.0000, 0.0000, 0.0000],
        echo_time: 0.2500, echo_depth: 0.0000, modulation_time: 0.2500, modulation_depth: 0.0000, air_absorption_gain_hf: 0.9943, hf_reference: 5000.0000, lf_reference: 250.0000,
        room_rolloff: 0.0000, decay_hf_limit: true },
    // AUDITORIUM
    Room { density: 1.0000, diffusion: 1.0000, gain: 0.3162, gain_hf: 0.5781, gain_lf: 1.0000, decay_time: 4.3200, decay_hf_ratio: 0.5900, decay_lf_ratio: 1.0000,
        reflections_gain: 0.4032, reflections_delay: 0.0200, reflections_pan: [0.0000, 0.0000, 0.0000], late_gain: 0.7170, late_delay: 0.0300, late_pan: [0.0000, 0.0000, 0.0000],
        echo_time: 0.2500, echo_depth: 0.0000, modulation_time: 0.2500, modulation_depth: 0.0000, air_absorption_gain_hf: 0.9943, hf_reference: 5000.0000, lf_reference: 250.0000,
        room_rolloff: 0.0000, decay_hf_limit: true },
    // CONCERTHALL
    Room { density: 1.0000, diffusion: 1.0000, gain: 0.3162, gain_hf: 0.5623, gain_lf: 1.0000, decay_time: 3.9200, decay_hf_ratio: 0.7000, decay_lf_ratio: 1.0000,
        reflections_gain: 0.2427, reflections_delay: 0.0200, reflections_pan: [0.0000, 0.0000, 0.0000], late_gain: 0.9977, late_delay: 0.0290, late_pan: [0.0000, 0.0000, 0.0000],
        echo_time: 0.2500, echo_depth: 0.0000, modulation_time: 0.2500, modulation_depth: 0.0000, air_absorption_gain_hf: 0.9943, hf_reference: 5000.0000, lf_reference: 250.0000,
        room_rolloff: 0.0000, decay_hf_limit: true },
    // CAVE
    Room { density: 1.0000, diffusion: 1.0000, gain: 0.3162, gain_hf: 1.0000, gain_lf: 1.0000, decay_time: 2.9100, decay_hf_ratio: 1.3000, decay_lf_ratio: 1.0000,
        reflections_gain: 0.5000, reflections_delay: 0.0150, reflections_pan: [0.0000, 0.0000, 0.0000], late_gain: 0.7063, late_delay: 0.0220, late_pan: [0.0000, 0.0000, 0.0000],
        echo_time: 0.2500, echo_depth: 0.0000, modulation_time: 0.2500, modulation_depth: 0.0000, air_absorption_gain_hf: 0.9943, hf_reference: 5000.0000, lf_reference: 250.0000,
        room_rolloff: 0.0000, decay_hf_limit: false },
    // ARENA
    Room { density: 1.0000, diffusion: 1.0000, gain: 0.3162, gain_hf: 0.4477, gain_lf: 1.0000, decay_time: 7.2400, decay_hf_ratio: 0.3300, decay_lf_ratio: 1.0000,
        reflections_gain: 0.2612, reflections_delay: 0.0200, reflections_pan: [0.0000, 0.0000, 0.0000], late_gain: 1.0186, late_delay: 0.0300, late_pan: [0.0000, 0.0000, 0.0000],
        echo_time: 0.2500, echo_depth: 0.0000, modulation_time: 0.2500, modulation_depth: 0.0000, air_absorption_gain_hf: 0.9943, hf_reference: 5000.0000, lf_reference: 250.0000,
        room_rolloff: 0.0000, decay_hf_limit: true },
    // HANGAR
    Room { density: 1.0000, diffusion: 1.0000, gain: 0.3162, gain_hf: 0.3162, gain_lf: 1.0000, decay_time: 10.0500, decay_hf_ratio: 0.2300, decay_lf_ratio: 1.0000,
        reflections_gain: 0.5000, reflections_delay: 0.0200, reflections_pan: [0.0000, 0.0000, 0.0000], late_gain: 1.2560, late_delay: 0.0300, late_pan: [0.0000, 0.0000, 0.0000],
        echo_time: 0.2500, echo_depth: 0.0000, modulation_time: 0.2500, modulation_depth: 0.0000, air_absorption_gain_hf: 0.9943, hf_reference: 5000.0000, lf_reference: 250.0000,
        room_rolloff: 0.0000, decay_hf_limit: true },
    // CARPETEDHALLWAY
    Room { density: 0.4287, diffusion: 1.0000, gain: 0.3162, gain_hf: 0.0100, gain_lf: 1.0000, decay_time: 0.3000, decay_hf_ratio: 0.1000, decay_lf_ratio: 1.0000,
        reflections_gain: 0.1215, reflections_delay: 0.0020, reflections_pan: [0.0000, 0.0000, 0.0000], late_gain: 0.1531, late_delay: 0.0300, late_pan: [0.0000, 0.0000, 0.0000],
        echo_time: 0.2500, echo_depth: 0.0000, modulation_time: 0.2500, modulation_depth: 0.0000, air_absorption_gain_hf: 0.9943, hf_reference: 5000.0000, lf_reference: 250.0000,
        room_rolloff: 0.0000, decay_hf_limit: true },
    // HALLWAY
    Room { density: 0.3645, diffusion: 1.0000, gain: 0.3162, gain_hf: 0.7079, gain_lf: 1.0000, decay_time: 1.4900, decay_hf_ratio: 0.5900, decay_lf_ratio: 1.0000,
        reflections_gain: 0.2458, reflections_delay: 0.0070, reflections_pan: [0.0000, 0.0000, 0.0000], late_gain: 1.6615, late_delay: 0.0110, late_pan: [0.0000, 0.0000, 0.0000],
        echo_time: 0.2500, echo_depth: 0.0000, modulation_time: 0.2500, modulation_depth: 0.0000, air_absorption_gain_hf: 0.9943, hf_reference: 5000.0000, lf_reference: 250.0000,
        room_rolloff: 0.0000, decay_hf_limit: true },
    // STONECORRIDOR
    Room { density: 1.0000, diffusion: 1.0000, gain: 0.3162, gain_hf: 0.7612, gain_lf: 1.0000, decay_time: 2.7000, decay_hf_ratio: 0.7900, decay_lf_ratio: 1.0000,
        reflections_gain: 0.2472, reflections_delay: 0.0130, reflections_pan: [0.0000, 0.0000, 0.0000], late_gain: 1.5758, late_delay: 0.0200, late_pan: [0.0000, 0.0000, 0.0000],
        echo_time: 0.2500, echo_depth: 0.0000, modulation_time: 0.2500, modulation_depth: 0.0000, air_absorption_gain_hf: 0.9943, hf_reference: 5000.0000, lf_reference: 250.0000,
        room_rolloff: 0.0000, decay_hf_limit: true },
    // ALLEY
    Room { density: 1.0000, diffusion: 0.3000, gain: 0.3162, gain_hf: 0.7328, gain_lf: 1.0000, decay_time: 1.4900, decay_hf_ratio: 0.8600, decay_lf_ratio: 1.0000,
        reflections_gain: 0.2500, reflections_delay: 0.0070, reflections_pan: [0.0000, 0.0000, 0.0000], late_gain: 0.9954, late_delay: 0.0110, late_pan: [0.0000, 0.0000, 0.0000],
        echo_time: 0.1250, echo_depth: 0.9500, modulation_time: 0.2500, modulation_depth: 0.0000, air_absorption_gain_hf: 0.9943, hf_reference: 5000.0000, lf_reference: 250.0000,
        room_rolloff: 0.0000, decay_hf_limit: true },
    // FOREST
    Room { density: 1.0000, diffusion: 0.3000, gain: 0.3162, gain_hf: 0.0224, gain_lf: 1.0000, decay_time: 1.4900, decay_hf_ratio: 0.5400, decay_lf_ratio: 1.0000,
        reflections_gain: 0.0525, reflections_delay: 0.1620, reflections_pan: [0.0000, 0.0000, 0.0000], late_gain: 0.7682, late_delay: 0.0880, late_pan: [0.0000, 0.0000, 0.0000],
        echo_time: 0.1250, echo_depth: 1.0000, modulation_time: 0.2500, modulation_depth: 0.0000, air_absorption_gain_hf: 0.9943, hf_reference: 5000.0000, lf_reference: 250.0000,
        room_rolloff: 0.0000, decay_hf_limit: true },
    // CITY
    Room { density: 1.0000, diffusion: 0.5000, gain: 0.3162, gain_hf: 0.3981, gain_lf: 1.0000, decay_time: 1.4900, decay_hf_ratio: 0.6700, decay_lf_ratio: 1.0000,
        reflections_gain: 0.0730, reflections_delay: 0.0070, reflections_pan: [0.0000, 0.0000, 0.0000], late_gain: 0.1427, late_delay: 0.0110, late_pan: [0.0000, 0.0000, 0.0000],
        echo_time: 0.2500, echo_depth: 0.0000, modulation_time: 0.2500, modulation_depth: 0.0000, air_absorption_gain_hf: 0.9943, hf_reference: 5000.0000, lf_reference: 250.0000,
        room_rolloff: 0.0000, decay_hf_limit: true },
    // MOUNTAINS
    Room { density: 1.0000, diffusion: 0.2700, gain: 0.3162, gain_hf: 0.0562, gain_lf: 1.0000, decay_time: 1.4900, decay_hf_ratio: 0.2100, decay_lf_ratio: 1.0000,
        reflections_gain: 0.0407, reflections_delay: 0.3000, reflections_pan: [0.0000, 0.0000, 0.0000], late_gain: 0.1919, late_delay: 0.1000, late_pan: [0.0000, 0.0000, 0.0000],
        echo_time: 0.2500, echo_depth: 1.0000, modulation_time: 0.2500, modulation_depth: 0.0000, air_absorption_gain_hf: 0.9943, hf_reference: 5000.0000, lf_reference: 250.0000,
        room_rolloff: 0.0000, decay_hf_limit: false },
    // QUARRY
    Room { density: 1.0000, diffusion: 1.0000, gain: 0.3162, gain_hf: 0.3162, gain_lf: 1.0000, decay_time: 1.4900, decay_hf_ratio: 0.8300, decay_lf_ratio: 1.0000,
        reflections_gain: 0.0000, reflections_delay: 0.0610, reflections_pan: [0.0000, 0.0000, 0.0000], late_gain: 1.7783, late_delay: 0.0250, late_pan: [0.0000, 0.0000, 0.0000],
        echo_time: 0.1250, echo_depth: 0.7000, modulation_time: 0.2500, modulation_depth: 0.0000, air_absorption_gain_hf: 0.9943, hf_reference: 5000.0000, lf_reference: 250.0000,
        room_rolloff: 0.0000, decay_hf_limit: true },
    // PLAIN
    Room { density: 1.0000, diffusion: 0.2100, gain: 0.3162, gain_hf: 0.1000, gain_lf: 1.0000, decay_time: 1.4900, decay_hf_ratio: 0.5000, decay_lf_ratio: 1.0000,
        reflections_gain: 0.0585, reflections_delay: 0.1790, reflections_pan: [0.0000, 0.0000, 0.0000], late_gain: 0.1089, late_delay: 0.1000, late_pan: [0.0000, 0.0000, 0.0000],
        echo_time: 0.2500, echo_depth: 1.0000, modulation_time: 0.2500, modulation_depth: 0.0000, air_absorption_gain_hf: 0.9943, hf_reference: 5000.0000, lf_reference: 250.0000,
        room_rolloff: 0.0000, decay_hf_limit: true },
    // PARKINGLOT
    Room { density: 1.0000, diffusion: 1.0000, gain: 0.3162, gain_hf: 1.0000, gain_lf: 1.0000, decay_time: 1.6500, decay_hf_ratio: 1.5000, decay_lf_ratio: 1.0000,
        reflections_gain: 0.2082, reflections_delay: 0.0080, reflections_pan: [0.0000, 0.0000, 0.0000], late_gain: 0.2652, late_delay: 0.0120, late_pan: [0.0000, 0.0000, 0.0000],
        echo_time: 0.2500, echo_depth: 0.0000, modulation_time: 0.2500, modulation_depth: 0.0000, air_absorption_gain_hf: 0.9943, hf_reference: 5000.0000, lf_reference: 250.0000,
        room_rolloff: 0.0000, decay_hf_limit: false },
    // SEWERPIPE
    Room { density: 0.3071, diffusion: 0.8000, gain: 0.3162, gain_hf: 0.3162, gain_lf: 1.0000, decay_time: 2.8100, decay_hf_ratio: 0.1400, decay_lf_ratio: 1.0000,
        reflections_gain: 1.6387, reflections_delay: 0.0140, reflections_pan: [0.0000, 0.0000, 0.0000], late_gain: 3.2471, late_delay: 0.0210, late_pan: [0.0000, 0.0000, 0.0000],
        echo_time: 0.2500, echo_depth: 0.0000, modulation_time: 0.2500, modulation_depth: 0.0000, air_absorption_gain_hf: 0.9943, hf_reference: 5000.0000, lf_reference: 250.0000,
        room_rolloff: 0.0000, decay_hf_limit: true },
    // UNDERWATER
    Room { density: 0.3645, diffusion: 1.0000, gain: 0.3162, gain_hf: 0.0100, gain_lf: 1.0000, decay_time: 1.4900, decay_hf_ratio: 0.1000, decay_lf_ratio: 1.0000,
        reflections_gain: 0.5963, reflections_delay: 0.0070, reflections_pan: [0.0000, 0.0000, 0.0000], late_gain: 7.0795, late_delay: 0.0110, late_pan: [0.0000, 0.0000, 0.0000],
        echo_time: 0.2500, echo_depth: 0.0000, modulation_time: 1.1800, modulation_depth: 0.3480, air_absorption_gain_hf: 0.9943, hf_reference: 5000.0000, lf_reference: 250.0000,
        room_rolloff: 0.0000, decay_hf_limit: true },
    // DRUGGED
    Room { density: 0.4287, diffusion: 0.5000, gain: 0.3162, gain_hf: 1.0000, gain_lf: 1.0000, decay_time: 8.3900, decay_hf_ratio: 1.3900, decay_lf_ratio: 1.0000,
        reflections_gain: 0.8760, reflections_delay: 0.0020, reflections_pan: [0.0000, 0.0000, 0.0000], late_gain: 3.1081, late_delay: 0.0300, late_pan: [0.0000, 0.0000, 0.0000],
        echo_time: 0.2500, echo_depth: 0.0000, modulation_time: 0.2500, modulation_depth: 1.0000, air_absorption_gain_hf: 0.9943, hf_reference: 5000.0000, lf_reference: 250.0000,
        room_rolloff: 0.0000, decay_hf_limit: false },
    // DIZZY
    Room { density: 0.3645, diffusion: 0.6000, gain: 0.3162, gain_hf: 0.6310, gain_lf: 1.0000, decay_time: 17.2300, decay_hf_ratio: 0.5600, decay_lf_ratio: 1.0000,
        reflections_gain: 0.1392, reflections_delay: 0.0200, reflections_pan: [0.0000, 0.0000, 0.0000], late_gain: 0.4937, late_delay: 0.0300, late_pan: [0.0000, 0.0000, 0.0000],
        echo_time: 0.2500, echo_depth: 1.0000, modulation_time: 0.8100, modulation_depth: 0.3100, air_absorption_gain_hf: 0.9943, hf_reference: 5000.0000, lf_reference: 250.0000,
        room_rolloff: 0.0000, decay_hf_limit: false },
    // PSYCHOTIC
    Room { density: 0.0625, diffusion: 0.5000, gain: 0.3162, gain_hf: 0.8404, gain_lf: 1.0000, decay_time: 7.5600, decay_hf_ratio: 0.9100, decay_lf_ratio: 1.0000,
        reflections_gain: 0.4864, reflections_delay: 0.0200, reflections_pan: [0.0000, 0.0000, 0.0000], late_gain: 2.4378, late_delay: 0.0300, late_pan: [0.0000, 0.0000, 0.0000],
        echo_time: 0.2500, echo_depth: 0.0000, modulation_time: 4.0000, modulation_depth: 1.0000, air_absorption_gain_hf: 0.9943, hf_reference: 5000.0000, lf_reference: 250.0000,
        room_rolloff: 0.0000, decay_hf_limit: false },
];
