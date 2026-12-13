//! 3D sound: DirectSound3D's buffer and listener interfaces, and the playing of
//! the sounds that have a 3D buffer through OpenAL Soft (`recomp-audio3d`).
//!
//! The engine asks the primary buffer for the listener, and each sound buffer
//! made with `DSBCAPS_CTRL3D` for its 3D buffer (`QueryInterface`). Where this
//! says no, as with the launcher's *3D sound* row off, the engine drops its 3D
//! flags and mixes plain stereo, which is what the port did before.
//!
//! The model is DirectSound3D's: a sound's gain falls with the distance as
//! `(min / distance) ^ rolloff` from its minimum distance on (6 dB per doubling
//! at a rolloff of 1, up to the maximum distance), its pitch follows the
//! Doppler shift from the listener's and the sound's velocities (the speed of
//! sound is 343 m/s, and `distance factor` metres make a unit), and its
//! direction is the place seen from the listener's orientation. OpenAL Soft
//! only pans: every distance, gain and pitch is worked out here and handed to
//! it. Sounds are always placed by direction, whatever the speakers.
//!
//! The runtime's own mix plays the rest: 2D sounds, music, and 3D sounds when
//! OpenAL Soft can't be had.

use super::{amplitude, eax, Buffer, DS_OK, MIX_RATE};
use crate::cpu::{Cpu, GuestFn};
use crate::host::ddraw;
use recomp_audio3d::{direction, Layout, Playback, Renderer, Stream};
use std::collections::HashMap;
use std::sync::Arc;

const E_NOINTERFACE: u32 = 0x8000_4002;
const E_NOTIMPL: u32 = 0x8000_4001;
const SPEED_OF_SOUND: f32 = 343.0;
/// `DS3DMODE_HEADRELATIVE` and `DS3DMODE_DISABLE`.
const MODE_HEAD_RELATIVE: u32 = 1;
const MODE_DISABLED: u32 = 2;
/// Renders after a sound that ended on its own until its stream is closed, so
/// that the last frames OpenAL Soft still holds are heard.
const TAIL_BLOCKS: u32 = 3;
/// The names of the launcher's rows (`mods/sound.rs`, `mods/speakers.rs`).
const ROW: &str = "sound";
const SPEAKERS: &str = "speakers";

const IID_3D_BUFFER: [u8; 16] = [0x86, 0xfa, 0x9a, 0x27, 0x81, 0x49, 0xce, 0x11, 0xa5, 0x21, 0x00, 0x20, 0xaf, 0x0b, 0xe5, 0x60];
const IID_3D_LISTENER: [u8; 16] = [0x84, 0xfa, 0x9a, 0x27, 0x81, 0x49, 0xce, 0x11, 0xa5, 0x21, 0x00, 0x20, 0xaf, 0x0b, 0xe5, 0x60];
const IID_BUFFER: [u8; 16] = [0x85, 0xfa, 0x9a, 0x27, 0x81, 0x49, 0xce, 0x11, 0xa5, 0x21, 0x00, 0x20, 0xaf, 0x0b, 0xe5, 0x60];
const IID_UNKNOWN: [u8; 16] = [0, 0, 0, 0, 0, 0, 0, 0, 0xc0, 0, 0, 0, 0, 0, 0, 0x46];

/// What `SetPosition`, `SetVelocity`, `SetMinDistance` and the others of a 3D
/// buffer set.
#[derive(Clone, Copy)]
pub(super) struct Params {
    pub position: [f32; 3],
    pub velocity: [f32; 3],
    pub min: f32,
    pub max: f32,
    pub mode: u32,
}

impl Default for Params {
    fn default() -> Params {
        Params { position: [0.0; 3], velocity: [0.0; 3], min: 1.0, max: 1.0e9, mode: 0 }
    }
}

/// The listener, DirectSound3D's defaults until the engine sets them.
#[derive(Clone, Copy)]
pub(super) struct Listener {
    position: [f32; 3],
    velocity: [f32; 3],
    forward: [f32; 3],
    up: [f32; 3],
    distance_factor: f32,
    doppler: f32,
    rolloff: f32,
}

impl Default for Listener {
    fn default() -> Listener {
        Listener { position: [0.0; 3], velocity: [0.0; 3], forward: [0.0, 0.0, 1.0], up: [0.0, 1.0, 0.0], distance_factor: 1.0, doppler: 1.0, rolloff: 1.0 }
    }
}

/// A playing sound's stream in the renderer.
struct Voice {
    stream: Stream,
    /// The buffer's `serial` when the stream started: another one means the
    /// sound was started again or moved, so the stream is made anew.
    serial: u32,
    pitch: f32,
    /// Blocks left before a sound that has ended is closed.
    tail: Option<u32>,
    /// The same sound on its way into the room (EAX), played in step.
    room: Option<Stream>,
}

#[derive(Default)]
pub(super) struct Spatial {
    pub listener: Listener,
    renderer: Option<Renderer>,
    /// OpenAL Soft was asked for and couldn't be had: not asked again.
    failed: bool,
    voices: HashMap<u32, Voice>,
    /// A buffer's samples as floats, by its data, size, channels and bits, for
    /// the plays of a sound and its duplicates. A `Lock` drops them.
    samples: HashMap<(u32, u32, u32, u32), Arc<Vec<f32>>>,
    /// The loudest of each channel of what the renderer made since the last
    /// `audio` step (front left, front right, centre, subwoofer, rear left,
    /// rear right with 5.1).
    pub peak: [f32; 6],
    /// The sum of the squares of every sample of the frames that weren't silent,
    /// and how many such frames, since the last `audio` step: the level the
    /// ear goes by, which the layouts are compared on.
    energy: f64,
    sounding_frames: u64,
    /// The most sounds sent into the room (EAX) at once since the last
    /// `audio-room` step.
    room_voices: usize,
    listener_vtable: u32,
    buffer_vtable: u32,
    listener_object: u32,
    /// The first 3D buffer, and the first EAX property set, asked for are in the log.
    logged_buffer: bool,
    logged_eax: bool,
    /// How many EAX changes are in the log: the engine repeats the same few at
    /// every level load, so only the first ones are written.
    eax_changes: u32,
    /// What a 3D interface of a freed buffer sets.
    scratch: Params,
}

impl Spatial {
    /// A freed buffer's voice is closed.
    pub fn forget_buffer(&mut self, key: u32) {
        if let (Some(voice), Some(renderer)) = (self.voices.remove(&key), self.renderer.as_mut()) {
            renderer.close(voice.stream);
            if let Some(room) = voice.room {
                renderer.close(room);
            }
        }
    }

    pub fn forget_samples(&mut self, data: u32) {
        self.samples.retain(|key, _| key.0 != data);
    }

    /// The loudest of one channel (0 to 5, in 5.1's order), or of all, since
    /// the last call.
    pub fn take_peak(&mut self, channel: Option<usize>) -> f32 {
        let peaks = std::mem::take(&mut self.peak);
        match channel {
            Some(channel) => peaks.get(channel).copied().unwrap_or(0.0),
            None => peaks.into_iter().fold(0.0, f32::max),
        }
    }

    /// The level of what the renderer made since the last call, in dB: the mean
    /// square per frame over the frames with sound, the same for every layout.
    /// None when there was none.
    pub fn take_level(&mut self) -> Option<f64> {
        let (energy, frames) = (std::mem::take(&mut self.energy), std::mem::take(&mut self.sounding_frames));
        (frames > 0).then(|| 10.0 * (energy / frames as f64).log10())
    }

    /// The most sounds that were in the room at once since the last call.
    pub fn take_room_voices(&mut self) -> usize {
        std::mem::take(&mut self.room_voices)
    }

    /// What the `audio` step prints: the loudest of each channel since the last
    /// time, how many sounds are in the renderer, and what renders them.
    pub fn report(&mut self) -> String {
        let [left, right, centre, _, rear_left, rear_right] = std::mem::take(&mut self.peak);
        let (channels, by) = match &self.renderer {
            Some(renderer) => (renderer.layout().channels(), format!("OpenAL Soft, {:?}, {} playing", renderer.layout(), self.voices.len())),
            None if self.failed => (2, "no OpenAL Soft, plain stereo".to_string()),
            None => (2, "no 3D sound yet".to_string()),
        };
        let more = if channels == 6 { format!(", centre {centre:.3}, rear left {rear_left:.3} right {rear_right:.3}") } else { String::new() };
        let frames = self.sounding_frames;
        let level = match self.take_level() {
            Some(level) => format!("{level:.1} dB over {frames} frames"),
            None => "silent".to_string(),
        };
        format!("3D left {left:.3} right {right:.3}{more}, level {level} ({by})")
    }
}

/// What a 3D sound is given against its level in each layout, so that they are
/// about as loud as each other. OpenAL Soft's HRTF is quieter than its plain
/// stereo panning: in the Wartok cave, with the same sounds, the zones'
/// `level` was -42.3 dB with headphones against -33.5 dB in stereo, 8.8 dB
/// less (FAKK 2 measured 2.6 dB on noise below 3 kHz, `HEADPHONES_LEVEL` in its
/// `miles.rs`; the cave's sounds are higher and often above or below the
/// listener, which the HRTF shades and a pan doesn't). The music and 2D sounds
/// stay as they are, so without this the 3D sounds sank under them.
const HEADPHONES_LEVEL: f32 = 2.75;

pub(super) fn layout_level(layout: Layout) -> f32 {
    if layout == Layout::Headphones { HEADPHONES_LEVEL } else { 1.0 }
}

/// How far past its minimum distance (as a fraction of it) a sound has to be
/// before it gets the whole `layout_level`.
const LEVEL_RAMP: f32 = 0.25;

/// `layout_level` for a sound at `distance` from the listener. A sound inside
/// its minimum distance, such as the menu's clicks that the engine places at
/// the listener when EAX is on, has no direction the HRTF could shade, so it
/// has nothing to make up for and keeps its own level (with 2.75 times its
/// 0.5 they went past OpenAL's 1.0 and clipped). The factor grows to its full
/// size over `LEVEL_RAMP` beyond the minimum distance, so no sound jumps in
/// level as it moves.
pub(super) fn layout_level_at(layout: Layout, distance: f32, min: f32) -> f32 {
    let full = layout_level(layout);
    let beyond = if min > 0.0 { (distance / min - 1.0) / LEVEL_RAMP } else { 1.0 };
    1.0 + (full - 1.0) * beyond.clamp(0.0, 1.0)
}

/// Whether the launcher's row leaves 3D sound on (the first value is *Off*
/// there: see `mods/sound.rs`).
pub(super) fn enabled(cpu: &Cpu) -> bool {
    crate::host::mod_choice(cpu, ROW) != Some(0)
}

/// The layout the launcher's *Speakers* row asks for: stereo speakers,
/// headphones (OpenAL Soft's HRTF) or surround 5.1.
fn wanted_layout(cpu: &Cpu) -> Layout {
    layout_for(crate::host::mod_choice(cpu, SPEAKERS), crate::host::mod_choice(cpu, "a3d") == Some(1))
}

/// The layout for a *Speakers* value (0 stereo, 1 headphones, 2 surround 5.1)
/// and whether *A3D* is on, which gives two speakers the HRTF (the table in
/// `docs/sound-plan.md`): A3D put sounds round the head on two speakers too.
fn layout_for(speakers: Option<usize>, a3d: bool) -> Layout {
    match speakers {
        Some(1) => Layout::Headphones,
        Some(2) => Layout::Surround,
        _ if a3d => Layout::Headphones,
        _ => Layout::Stereo,
    }
}

/// The channels of the stream to the sound device: six for 5.1, which the
/// renderer fills; the mix of 2D sounds and music stays in the front pair.
pub(super) fn stream_channels(cpu: &Cpu) -> u32 {
    if enabled(cpu) { wanted_layout(cpu).channels() as u32 } else { 2 }.max(2)
}

fn float(cpu: &Cpu, index: u32) -> f32 {
    f32::from_bits(cpu.arg(index))
}

fn vector(cpu: &Cpu, first: u32) -> [f32; 3] {
    [float(cpu, first), float(cpu, first + 1), float(cpu, first + 2)]
}

fn write_vector(cpu: &mut Cpu, at: u32, value: [f32; 3]) {
    for (index, part) in value.into_iter().enumerate() {
        cpu.w32(at + index as u32 * 4, part.to_bits());
    }
}

fn read_vector(cpu: &Cpu, at: u32) -> [f32; 3] {
    [0, 1, 2].map(|index| f32::from_bits(cpu.r32(at + index * 4)))
}

fn owner(cpu: &Cpu, this: u32) -> u32 {
    cpu.r32(this + 4)
}

/// The 3D settings of the buffer behind a 3D interface; a freed buffer's go to a
/// scratch copy, so a late call changes nothing.
fn params(cpu: &mut Cpu, this: u32) -> &mut Params {
    let buffer = owner(cpu, this);
    let audio = &mut cpu.host.audio;
    match audio.buffers.get_mut(&buffer) {
        Some(entry) => entry.spatial.get_or_insert_with(Params::default),
        None => &mut audio.spatial.scratch,
    }
}

/// Whether the engine may have EAX 1.0's property set: *3D sound* and *EAX* on.
pub(super) fn eax_offered(cpu: &Cpu) -> bool {
    enabled(cpu) && crate::host::mod_choice(cpu, "eax") != Some(0)
}

/// Logs what the engine has set of the EAX listener, once for each change.
pub(super) fn log_eax(cpu: &mut Cpu) {
    const LOGGED: u32 = 8;
    let count = &mut cpu.host.audio.spatial.eax_changes;
    *count += 1;
    if *count > LOGGED {
        if *count == LOGGED + 1 {
            crate::host::patch445::log_line("sound: EAX: the engine keeps changing the room; further changes aren't logged");
        }
        return;
    }
    let eax = cpu.host.audio.eax;
    let room = eax.environment.map_or("no room".to_string(), |environment| format!("environment {environment}"));
    crate::host::patch445::log_line(&format!("sound: EAX: {room}, volume {:.2}, decay {:.2} s, damping {:.2}", eax.volume, eax.decay_time, eax.damping));
}

/// `QueryInterface` of a sound buffer: the 3D buffer of one made for it, the
/// listener of the primary buffer, EAX 1.0's property set of a 3D one (with the
/// *EAX* row on), the buffer itself, nothing else.
pub(super) fn query_buffer(cpu: &mut Cpu) -> u32 {
    let (this, iid, out) = (cpu.arg(0), cpu.arg(1), cpu.arg(2));
    let id: [u8; 16] = cpu.bytes(iid, 16).try_into().unwrap_or([0; 16]);
    let buffer = *cpu.host.audio.buffers.entry(this).or_default();
    let first_3d = id == IID_3D_BUFFER && !std::mem::replace(&mut cpu.host.audio.spatial.logged_buffer, true);
    if first_3d {
        let line = if buffer.spatial.is_some() { "sound: the first 3D buffer was asked for" } else { "sound: a 3D buffer was asked for, but the sound wasn't made with CTRL3D" };
        crate::host::patch445::log_line(line);
    }
    // An interface of the buffer is one more reference to it, as in COM. The EAX
    // property set holds only global state and isn't counted: it is freed with the buffer.
    let found = if id == IID_UNKNOWN || id == IID_BUFFER {
        super::add_ref_buffer(&mut cpu.host.audio, this);
        Some(this)
    } else if id == IID_3D_BUFFER && buffer.spatial.is_some() && enabled(cpu) {
        let vtable = cpu.host.audio.spatial.buffer_vtable;
        // One 3D interface per buffer, however often it is asked for.
        let made = cpu.host.audio.interfaces.get(&this).and_then(|objects| objects.iter().copied().find(|&o| cpu.r32(o) == vtable));
        let object = match made {
            Some(object) => object,
            None => {
                let object = ddraw::object(cpu, vtable);
                cpu.w32(object + 4, this);
                super::keep_interface(&mut cpu.host.audio, this, object);
                object
            }
        };
        super::add_ref_buffer(&mut cpu.host.audio, this);
        Some(object)
    } else if id == eax::IID_PROPERTY_SET && buffer.spatial.is_some() && eax_offered(cpu) {
        if !std::mem::replace(&mut cpu.host.audio.spatial.logged_eax, true) {
            crate::host::patch445::log_line("sound: the game asked for EAX's property set: EAX is on");
        }
        Some(eax_for(cpu, this))
    } else if id == IID_3D_LISTENER && buffer.primary && enabled(cpu) {
        if cpu.host.audio.spatial.listener_object == 0 {
            let vtable = cpu.host.audio.spatial.listener_vtable;
            let object = ddraw::object(cpu, vtable);
            // No buffer behind it: its QueryInterface counts nothing.
            cpu.w32(object + 4, 0);
            cpu.host.audio.spatial.listener_object = object;
            crate::host::patch445::log_line("sound: the game asked for the 3D listener: 3D sound is on");
        }
        Some(cpu.host.audio.spatial.listener_object)
    } else {
        None
    };
    cpu.w32(out, found.unwrap_or(0));
    if found.is_some() { DS_OK } else { E_NOINTERFACE }
}

/// The EAX property set of a buffer (0 for the listener's), one per buffer, freed with it.
fn eax_for(cpu: &mut Cpu, buffer: u32) -> u32 {
    let vtable = cpu.host.audio.eax_vtable;
    let made = cpu.host.audio.interfaces.get(&buffer).and_then(|objects| objects.iter().copied().find(|&o| vtable != 0 && cpu.r32(o) == vtable));
    if let Some(object) = made {
        return object;
    }
    let object = eax::object(cpu);
    if cpu.host.audio.buffers.contains_key(&buffer) {
        super::keep_interface(&mut cpu.host.audio, buffer, object);
    }
    object
}

fn unknown(cpu: &mut Cpu) -> u32 {
    let (this, iid, out) = (cpu.arg(0), cpu.arg(1), cpu.arg(2));
    let id: [u8; 16] = cpu.bytes(iid, 16).try_into().unwrap_or([0; 16]);
    // The buffer behind a 3D buffer interface; the listener's is 0.
    let buffer = owner(cpu, this);
    // A COM object answers for all its interfaces: the property set can be asked of the
    // 3D buffer too.
    if id == eax::IID_PROPERTY_SET && eax_offered(cpu) {
        let object = eax_for(cpu, buffer);
        cpu.w32(out, object);
        return DS_OK;
    }
    let found = id == IID_UNKNOWN || id == IID_3D_BUFFER || id == IID_3D_LISTENER;
    if found {
        super::add_ref_buffer(&mut cpu.host.audio, buffer);
    }
    cpu.w32(out, if found { this } else { 0 });
    if found { DS_OK } else { E_NOINTERFACE }
}

/// The two vtables, once.
pub(super) fn build(cpu: &mut Cpu) {
    let common: [ddraw::Method; 3] = [
        method!(0x00, 3, |cpu| { unknown(cpu) }),
        method!(0x04, 1, |_cpu| { 1 }),
        method!(0x08, 1, |_cpu| { 0 }),
    ];
    let mut listener = common.to_vec();
    listener.extend([
        method!(0x0c, 2, |_cpu| { E_NOTIMPL }),
        method!(0x10, 2, |cpu| { let (at, value) = (cpu.arg(1), cpu.host.audio.spatial.listener.distance_factor); cpu.w32(at, value.to_bits()); DS_OK }),
        method!(0x14, 2, |cpu| { let (at, value) = (cpu.arg(1), cpu.host.audio.spatial.listener.doppler); cpu.w32(at, value.to_bits()); DS_OK }),
        method!(0x18, 3, |cpu| {
            let (front, top, listener) = (cpu.arg(1), cpu.arg(2), cpu.host.audio.spatial.listener);
            write_vector(cpu, front, listener.forward);
            write_vector(cpu, top, listener.up);
            DS_OK
        }),
        method!(0x1c, 2, |cpu| { let (at, value) = (cpu.arg(1), cpu.host.audio.spatial.listener.position); write_vector(cpu, at, value); DS_OK }),
        method!(0x20, 2, |cpu| { let (at, value) = (cpu.arg(1), cpu.host.audio.spatial.listener.rolloff); cpu.w32(at, value.to_bits()); DS_OK }),
        method!(0x24, 2, |cpu| { let (at, value) = (cpu.arg(1), cpu.host.audio.spatial.listener.velocity); write_vector(cpu, at, value); DS_OK }),
        // SetAllParameters: DS3DLISTENER.
        method!(0x28, 3, |cpu| {
            let at = cpu.arg(1);
            let listener = Listener {
                position: read_vector(cpu, at + 4),
                velocity: read_vector(cpu, at + 16),
                forward: read_vector(cpu, at + 28),
                up: read_vector(cpu, at + 40),
                distance_factor: f32::from_bits(cpu.r32(at + 52)),
                rolloff: f32::from_bits(cpu.r32(at + 56)),
                doppler: f32::from_bits(cpu.r32(at + 60)),
            };
            cpu.host.audio.spatial.listener = listener;
            DS_OK
        }),
        method!(0x2c, 3, |cpu| { let value = float(cpu, 1); cpu.host.audio.spatial.listener.distance_factor = value.max(1e-6); DS_OK }),
        method!(0x30, 3, |cpu| { let value = float(cpu, 1); cpu.host.audio.spatial.listener.doppler = value.clamp(0.0, 10.0); DS_OK }),
        method!(0x34, 8, |cpu| {
            let (forward, up) = (vector(cpu, 1), vector(cpu, 4));
            let listener = &mut cpu.host.audio.spatial.listener;
            (listener.forward, listener.up) = (forward, up);
            DS_OK
        }),
        method!(0x38, 5, |cpu| { let value = vector(cpu, 1); cpu.host.audio.spatial.listener.position = value; DS_OK }),
        method!(0x3c, 3, |cpu| { let value = float(cpu, 1); cpu.host.audio.spatial.listener.rolloff = value.clamp(0.0, 10.0); DS_OK }),
        method!(0x40, 5, |cpu| { let value = vector(cpu, 1); cpu.host.audio.spatial.listener.velocity = value; DS_OK }),
        // CommitDeferredSettings: every setting is in force at once here.
        method!(0x44, 1, |_cpu| { DS_OK }),
    ]);
    // A 3D buffer interface shares its buffer's count.
    let mut buffer = common.to_vec();
    buffer[1] = method!(0x04, 1, |cpu| { let this = cpu.arg(0); let buffer = owner(cpu, this); super::add_ref_buffer(&mut cpu.host.audio, buffer) });
    buffer[2] = method!(0x08, 1, |cpu| { let this = cpu.arg(0); let buffer = owner(cpu, this); super::release_buffer(cpu, buffer) });
    buffer.extend([
        method!(0x0c, 2, |_cpu| { E_NOTIMPL }),
        // GetConeAngles: a cone of 360 degrees, which doesn't change anything.
        method!(0x10, 3, |cpu| { let (inside, outside) = (cpu.arg(1), cpu.arg(2)); cpu.w32(inside, 360); cpu.w32(outside, 360); DS_OK }),
        method!(0x14, 2, |cpu| { let at = cpu.arg(1); write_vector(cpu, at, [0.0, 0.0, 1.0]); DS_OK }),
        method!(0x18, 2, |cpu| { let at = cpu.arg(1); cpu.w32(at, 0); DS_OK }),
        method!(0x1c, 2, |cpu| { let (this, at) = (cpu.arg(0), cpu.arg(1)); let value = params(cpu, this).max; cpu.w32(at, value.to_bits()); DS_OK }),
        method!(0x20, 2, |cpu| { let (this, at) = (cpu.arg(0), cpu.arg(1)); let value = params(cpu, this).min; cpu.w32(at, value.to_bits()); DS_OK }),
        method!(0x24, 2, |cpu| { let (this, at) = (cpu.arg(0), cpu.arg(1)); let value = params(cpu, this).mode; cpu.w32(at, value); DS_OK }),
        method!(0x28, 2, |cpu| { let (this, at) = (cpu.arg(0), cpu.arg(1)); let value = params(cpu, this).position; write_vector(cpu, at, value); DS_OK }),
        method!(0x2c, 2, |cpu| { let (this, at) = (cpu.arg(0), cpu.arg(1)); let value = params(cpu, this).velocity; write_vector(cpu, at, value); DS_OK }),
        // SetAllParameters: DS3DBUFFER.
        method!(0x30, 3, |cpu| {
            let (this, at) = (cpu.arg(0), cpu.arg(1));
            let new = Params {
                position: read_vector(cpu, at + 4),
                velocity: read_vector(cpu, at + 16),
                min: f32::from_bits(cpu.r32(at + 52)),
                max: f32::from_bits(cpu.r32(at + 56)),
                mode: cpu.r32(at + 60),
            };
            *params(cpu, this) = new;
            DS_OK
        }),
        method!(0x34, 4, |_cpu| { DS_OK }),
        method!(0x38, 5, |_cpu| { DS_OK }),
        method!(0x3c, 3, |_cpu| { DS_OK }),
        method!(0x40, 3, |cpu| { let (this, value) = (cpu.arg(0), float(cpu, 1)); params(cpu, this).max = value; DS_OK }),
        method!(0x44, 3, |cpu| { let (this, value) = (cpu.arg(0), float(cpu, 1)); params(cpu, this).min = value.max(1e-6); DS_OK }),
        method!(0x48, 3, |cpu| { let (this, value) = (cpu.arg(0), cpu.arg(1)); params(cpu, this).mode = value; DS_OK }),
        method!(0x4c, 5, |cpu| { let (this, value) = (cpu.arg(0), vector(cpu, 1)); params(cpu, this).position = value; DS_OK }),
        method!(0x50, 5, |cpu| { let (this, value) = (cpu.arg(0), vector(cpu, 1)); params(cpu, this).velocity = value; DS_OK }),
    ]);
    cpu.host.audio.spatial.listener_vtable = ddraw::build_vtable(cpu, "IDirectSound3DListener", 18, &listener);
    cpu.host.audio.spatial.buffer_vtable = ddraw::build_vtable(cpu, "IDirectSound3DBuffer", 21, &buffer);
}

/// How much of a sound at `distance` is left: DirectSound3D's inverse distance
/// law, 6 dB per doubling at a rolloff of 1, from the minimum distance, and no
/// quieter beyond the maximum.
pub(super) fn distance_gain(distance: f32, min: f32, max: f32, rolloff: f32) -> f32 {
    let distance = distance.min(max.max(min));
    if distance <= min || rolloff <= 0.0 {
        return 1.0;
    }
    (min / distance).powf(rolloff)
}

fn dot(a: [f32; 3], b: [f32; 3]) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn minus(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

/// The pitch factor of the Doppler shift: the sound's and the listener's
/// speeds along the line between them, against the speed of sound.
pub(super) fn doppler_pitch(to: [f32; 3], source: [f32; 3], listener: &Listener) -> f32 {
    let distance = dot(to, to).sqrt();
    if distance < 1e-6 || listener.doppler <= 0.0 {
        return 1.0;
    }
    let along = |velocity: [f32; 3]| dot(velocity, to) / distance * listener.doppler;
    let speed = SPEED_OF_SOUND / listener.distance_factor;
    let (heard, made) = (along(listener.velocity), along(source));
    // Past the speed of sound the formula runs away: stay clear of it.
    ((speed + heard) / (speed + made).max(speed * 0.1)).clamp(0.5, 2.0)
}

/// How far a 3D buffer is from the listener (a head-relative one's position is
/// already relative to it).
pub(super) fn distance_to(listener: &Listener, sound: &Params) -> f32 {
    let to = if sound.mode == MODE_HEAD_RELATIVE { sound.position } else { minus(sound.position, listener.position) };
    dot(to, to).sqrt()
}

/// Where a 3D buffer is heard: its gain from the distance, its direction in the
/// renderer's axes and its pitch factor.
pub(super) fn placement(listener: &Listener, sound: &Params) -> (f32, [f32; 3], f32) {
    if sound.mode == MODE_HEAD_RELATIVE {
        let distance = dot(sound.position, sound.position).sqrt();
        let gain = distance_gain(distance, sound.min, sound.max, listener.rolloff);
        return (gain, direction(sound.position, [0.0, 0.0, 1.0], [0.0, 1.0, 0.0]), 1.0);
    }
    let to = minus(sound.position, listener.position);
    let distance = dot(to, to).sqrt();
    let gain = distance_gain(distance, sound.min, sound.max, listener.rolloff);
    (gain, direction(to, listener.forward, listener.up), doppler_pitch(to, sound.velocity, listener))
}

fn float_samples(cpu: &Cpu, buffer: &Buffer) -> Vec<f32> {
    let width = (buffer.bits / 8).max(1);
    let samples = (buffer.size / width) as usize;
    (0..samples)
        .map(|index| {
            let at = buffer.data + index as u32 * width;
            if width == 1 { (cpu.r8(at) as f32 - 128.0) / 128.0 } else { cpu.r16(at) as i16 as f32 / 32768.0 }
        })
        .collect()
}

/// Moves a buffer's play position on by `frames` of the mix, at its own rate
/// times `pitch`: the same count the stream keeps. Returns whether the sound
/// has ended.
fn advance(buffer: &mut Buffer, frames: usize, pitch: f32) -> bool {
    let frame_size = (buffer.channels * buffer.bits / 8).max(1) as f64;
    let total = buffer.size as f64 / frame_size;
    let mut position = buffer.position / frame_size + buffer.frequency * pitch as f64 / MIX_RATE * frames as f64;
    if position >= total {
        if buffer.looping && total > 0.0 {
            position %= total;
        } else {
            buffer.playing = false;
            buffer.position = 0.0;
            return true;
        }
    }
    buffer.position = position * frame_size;
    false
}

/// Opens the renderer when the first 3D sound needs it.
fn open(spatial: &mut Spatial, layout: Layout) {
    if spatial.renderer.is_some() || spatial.failed {
        return;
    }
    match Renderer::open(layout) {
        Ok(renderer) => {
            crate::host::patch445::log_line(&format!("sound: 3D sound by OpenAL Soft {}, {:?}", renderer.version(), renderer.layout()));
            spatial.renderer = Some(renderer);
        }
        // The stream to the device has the channels of the layout, so plain
        // stereo goes to its front pair.
        Err(problem) if layout != Layout::Stereo => {
            crate::host::patch445::log_line(&format!("sound: 3D sound: {problem}; trying stereo"));
            open(spatial, Layout::Stereo);
        }
        Err(problem) => {
            spatial.failed = true;
            crate::host::patch445::log_line(&format!("sound: 3D sound: {problem}; the sounds play in plain stereo"));
        }
    }
}

/// Gives every playing 3D sound a stream in the renderer and moves it on by
/// `frames`, closes the streams of those that stopped, and renders the block.
/// Returns the sounds the renderer plays, which the runtime's own mix leaves
/// out, and what it rendered (stereo, `frames` long).
pub(super) fn render(cpu: &mut Cpu, frames: usize) -> (Vec<u32>, Vec<f32>) {
    if !enabled(cpu) {
        return (Vec::new(), Vec::new());
    }
    let mut spatial = std::mem::take(&mut cpu.host.audio.spatial);
    let master = cpu.host.audio.master;
    let mut routed = Vec::new();
    let mut rendered = Vec::new();
    let playing_any = cpu.host.audio.buffers.values().any(|buffer| buffer.playing && buffer.spatial.is_some_and(|sound| sound.mode != MODE_DISABLED));
    if playing_any || !spatial.voices.is_empty() {
        let layout = wanted_layout(cpu);
        open(&mut spatial, layout);
    }
    if spatial.renderer.is_some() {
        let listener = spatial.listener;
        // EAX: the room of what the engine has set, made once for each change.
        let offered = eax_offered(cpu);
        if offered && cpu.host.audio.eax.changed {
            cpu.host.audio.eax.changed = false;
            let room = cpu.host.audio.eax.room();
            if let (Some(room), Some(renderer)) = (room, spatial.renderer.as_mut()) {
                if let Err(problem) = renderer.set_room(Some(&room)) {
                    crate::host::patch445::log_line(&format!("sound: EAX: {problem}"));
                }
            }
        }
        let eax = if offered { cpu.host.audio.eax } else { eax::Eax::default() };
        let keys: Vec<u32> = cpu.host.audio.buffers.keys().copied().collect();
        for key in keys {
            let mut buffer = cpu.host.audio.buffers[&key];
            let Some(sound) = buffer.spatial.filter(|sound| sound.mode != MODE_DISABLED) else { continue };
            let voice_open = spatial.voices.contains_key(&key);
            if !buffer.playing && !voice_open {
                continue;
            }
            // A sound that stopped or was started again loses its stream.
            let stale = spatial.voices.get(&key).is_some_and(|voice| voice.serial != buffer.serial || (!buffer.playing && !buffer.ended && voice.tail.is_none()));
            if stale {
                if let (Some(voice), Some(renderer)) = (spatial.voices.remove(&key), spatial.renderer.as_mut()) {
                    renderer.close(voice.stream);
                    if let Some(room) = voice.room {
                        renderer.close(room);
                    }
                }
            }
            let (gain, place, doppler) = placement(&listener, &sound);
            let layout = spatial.renderer.as_ref().map(|renderer| renderer.layout());
            let distance = distance_to(&listener, &sound);
            let own = amplitude(buffer.volume) * master;
            let level = own * layout.map_or(1.0, |layout| layout_level_at(layout, distance, sound.min)) * gain;
            // What goes into the room (EAX, the shared reference): by the sound's
            // own level, without the headphones level (the room isn't heard
            // through the HRTF), and its distance beyond the minimum in meters.
            let meters = (distance - sound.min).max(0.0) * listener.rolloff * listener.distance_factor;
            let send = eax.send(own, gain, meters);
            let pitch = (buffer.frequency / buffer.native_rate.max(1.0)) as f32 * doppler;
            let frame_size = (buffer.channels * buffer.bits / 8).max(1) as f64;
            let cache_key = (buffer.data, buffer.size, buffer.channels, buffer.bits);
            // The playback of this sound from where it is now, with the gains it has.
            let playback_of = |samples: Arc<Vec<f32>>, gains: [f32; 2]| Playback {
                samples,
                channels: buffer.channels.max(1) as usize,
                position: (buffer.position / frame_size) as usize,
                loops: if buffer.looping { 0 } else { 1 },
                span: (0, (buffer.size as f64 / frame_size) as usize),
                gains,
            };
            if buffer.playing && !spatial.voices.contains_key(&key) {
                let samples = match spatial.samples.get(&cache_key) {
                    Some(samples) => samples.clone(),
                    None => {
                        let samples = Arc::new(float_samples(cpu, &buffer));
                        spatial.samples.insert(cache_key, samples.clone());
                        samples
                    }
                };
                let playback = playback_of(samples, [level; 2]);
                let renderer = spatial.renderer.as_mut().expect("opened above");
                match renderer.placed_stream(playback, buffer.native_rate.max(1.0) as u32, place) {
                    Ok(stream) => {
                        renderer.set_pitch(stream, pitch);
                        spatial.voices.insert(key, Voice { stream, serial: buffer.serial, pitch, tail: None, room: None });
                    }
                    Err(problem) => crate::host::patch445::log_line(&format!("sound: 3D sound: {problem}")),
                }
            } else if let (Some(voice), Some(renderer)) = (spatial.voices.get_mut(&key), spatial.renderer.as_mut()) {
                renderer.set_gains(voice.stream, [level; 2]);
                renderer.set_place(voice.stream, place);
                if (voice.pitch - pitch).abs() > 0.001 {
                    renderer.set_pitch(voice.stream, pitch);
                    if let Some(room) = voice.room {
                        renderer.set_pitch(room, pitch);
                    }
                    voice.pitch = pitch;
                }
                if let Some(room) = voice.room {
                    renderer.set_gains(room, [send; 2]);
                }
            }
            // The sound into the room too, from the same place in the sound: for a
            // new sound, and for one playing when the room appears.
            if send > 0.0 && buffer.playing {
                if let (Some(voice), Some(renderer)) = (spatial.voices.get_mut(&key), spatial.renderer.as_mut()) {
                    if voice.room.is_none() && voice.tail.is_none() {
                        if let Some(samples) = spatial.samples.get(&cache_key).cloned() {
                            match renderer.room_stream(playback_of(samples, [send; 2]), buffer.native_rate.max(1.0) as u32, 1.0) {
                                Ok(room) => {
                                    renderer.set_pitch(room, voice.pitch);
                                    voice.room = Some(room);
                                }
                                Err(problem) => crate::host::patch445::log_line(&format!("sound: EAX: {problem}")),
                            }
                        }
                    }
                }
            }
            if spatial.voices.contains_key(&key) {
                routed.push(key);
                if buffer.playing && advance(&mut buffer, frames, pitch) {
                    buffer.ended = true;
                    if let Some(voice) = spatial.voices.get_mut(&key) {
                        voice.tail = Some(TAIL_BLOCKS);
                    }
                }
                cpu.host.audio.buffers.insert(key, buffer);
            }
        }
        if let Some(renderer) = spatial.renderer.as_mut() {
            // Streams of sounds that ended on their own go after a few blocks;
            // those of released buffers at once.
            let buffers = &cpu.host.audio.buffers;
            spatial.voices.retain(|key, voice| {
                let gone = !buffers.contains_key(key);
                let done = voice.tail.map(|left| left <= 1).unwrap_or(false);
                if let Some(left) = voice.tail.as_mut() {
                    *left = left.saturating_sub(1);
                }
                if gone || done {
                    renderer.close(voice.stream);
                    if let Some(room) = voice.room {
                        renderer.close(room);
                    }
                }
                !(gone || done)
            });
            spatial.room_voices = spatial.room_voices.max(spatial.voices.values().filter(|voice| voice.room.is_some()).count());
            let channels = renderer.layout().channels();
            rendered = vec![0.0; frames * channels];
            renderer.render(&mut rendered);
            for frame in rendered.chunks_exact(channels) {
                for (peak, sample) in spatial.peak.iter_mut().zip(frame) {
                    *peak = peak.max(sample.abs());
                }
                let energy: f64 = frame.iter().map(|sample| (*sample as f64).powi(2)).sum();
                if energy > 1e-8 {
                    spatial.energy += energy;
                    spatial.sounding_frames += 1;
                }
            }
        }
    }
    cpu.host.audio.spatial = spatial;
    (routed, rendered)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_sound_loses_six_decibels_each_time_its_distance_doubles() {
        let gain = |distance| distance_gain(distance, 2.0, 1.0e9, 1.0);
        assert_eq!(gain(1.0), 1.0);
        assert_eq!(gain(2.0), 1.0);
        assert!((gain(4.0) - 0.5).abs() < 1e-6);
        assert!((gain(8.0) - 0.25).abs() < 1e-6);
    }

    #[test]
    fn a_sound_inside_its_minimum_distance_gets_no_headphone_level() {
        // The menu's clicks sit at the listener when EAX is on: level 0.5 times
        // 2.75 clipped at OpenAL's 1.0.
        assert_eq!(layout_level_at(Layout::Headphones, 0.0, 1843.0), 1.0);
        assert_eq!(layout_level_at(Layout::Headphones, 1843.0, 1843.0), 1.0);
        // Beyond the ramp the whole level, whatever the distance.
        assert_eq!(layout_level_at(Layout::Headphones, 1843.0 * 1.25, 1843.0), layout_level(Layout::Headphones));
        assert_eq!(layout_level_at(Layout::Headphones, 1.0e6, 1843.0), layout_level(Layout::Headphones));
        // In between it grows without a jump.
        let half = layout_level_at(Layout::Headphones, 1843.0 * 1.125, 1843.0);
        assert!(half > 1.0 && half < layout_level(Layout::Headphones));
        // Other layouts never had one.
        assert_eq!(layout_level_at(Layout::Stereo, 0.0, 1843.0), 1.0);
        assert_eq!(layout_level_at(Layout::Surround, 1.0e6, 1843.0), 1.0);
    }

    #[test]
    fn the_distance_of_a_head_relative_sound_is_its_position() {
        let listener = Listener { position: [100.0, 0.0, 0.0], ..Listener::default() };
        let mut sound = Params { position: [103.0, 4.0, 0.0], ..Params::default() };
        assert!((distance_to(&listener, &sound) - 5.0).abs() < 1e-6);
        sound.mode = MODE_HEAD_RELATIVE;
        sound.position = [3.0, 4.0, 0.0];
        assert!((distance_to(&listener, &sound) - 5.0).abs() < 1e-6);
    }

    #[test]
    fn a3d_gives_two_speakers_the_hrtf_and_leaves_surround_alone() {
        assert_eq!(layout_for(Some(0), false), Layout::Stereo);
        assert_eq!(layout_for(None, false), Layout::Stereo);
        assert_eq!(layout_for(Some(0), true), Layout::Headphones);
        assert_eq!(layout_for(Some(1), false), Layout::Headphones);
        assert_eq!(layout_for(Some(2), true), Layout::Surround);
    }

    #[test]
    fn only_headphones_get_a_level_against_the_others() {
        assert_eq!(layout_level(Layout::Stereo), 1.0);
        assert_eq!(layout_level(Layout::Surround), 1.0);
        assert!(layout_level(Layout::Headphones) > 1.0);
    }

    #[test]
    fn the_rolloff_factor_scales_the_decibels_and_zero_switches_it_off() {
        assert!((distance_gain(4.0, 2.0, 1.0e9, 2.0) - 0.25).abs() < 1e-6);
        assert_eq!(distance_gain(40.0, 2.0, 1.0e9, 0.0), 1.0);
    }

    #[test]
    fn beyond_the_maximum_distance_a_sound_gets_no_quieter() {
        let at_max = distance_gain(10.0, 1.0, 10.0, 1.0);
        assert!((at_max - 0.1).abs() < 1e-6);
        assert_eq!(distance_gain(1000.0, 1.0, 10.0, 1.0), at_max);
    }

    #[test]
    fn a_sound_coming_nearer_is_higher_and_one_going_away_lower() {
        let listener = Listener { distance_factor: 1.0, ..Listener::default() };
        let to = [0.0, 0.0, 100.0];
        let towards = doppler_pitch(to, [0.0, 0.0, -34.3], &listener);
        let away = doppler_pitch(to, [0.0, 0.0, 34.3], &listener);
        assert!(towards > 1.05, "{towards}");
        assert!(away < 0.95, "{away}");
        assert_eq!(doppler_pitch(to, [0.0; 3], &listener), 1.0);
    }

    #[test]
    fn a_listener_moving_towards_a_sound_hears_it_higher_too() {
        let listener = Listener { velocity: [0.0, 0.0, 34.3], ..Listener::default() };
        assert!(doppler_pitch([0.0, 0.0, 100.0], [0.0; 3], &listener) > 1.05);
    }

    #[test]
    fn the_distance_factor_sets_the_speed_of_sound_in_units() {
        // 0.0023 m a unit: sound goes 149,130 units a second.
        let listener = Listener { distance_factor: 0.0023, ..Listener::default() };
        let pitch = doppler_pitch([0.0, 0.0, 100.0], [0.0, 0.0, -1491.3], &listener);
        assert!((pitch - 1.0 / 0.99).abs() < 1e-3, "{pitch}");
    }

    #[test]
    fn no_doppler_with_the_factor_at_zero() {
        let listener = Listener { doppler: 0.0, ..Listener::default() };
        assert_eq!(doppler_pitch([0.0, 0.0, 100.0], [0.0, 0.0, -300.0], &listener), 1.0);
    }

    #[test]
    fn a_place_on_the_right_is_heard_on_the_right() {
        let listener = Listener::default();
        let sound = Params { position: [5.0, 0.0, 0.0], ..Params::default() };
        let (_, place, _) = placement(&listener, &sound);
        assert_eq!(place, [1.0, 0.0, 0.0]);
        let ahead = Params { position: [0.0, 0.0, 5.0], ..Params::default() };
        assert_eq!(placement(&listener, &ahead).1, [0.0, 0.0, -1.0]);
    }

    #[test]
    fn a_head_relative_sound_ignores_where_the_listener_is() {
        let listener = Listener { position: [100.0, 0.0, 0.0], forward: [1.0, 0.0, 0.0], ..Listener::default() };
        let sound = Params { position: [0.0, 0.0, 2.0], mode: MODE_HEAD_RELATIVE, min: 2.0, ..Params::default() };
        let (gain, place, pitch) = placement(&listener, &sound);
        assert_eq!((gain, place, pitch), (1.0, [0.0, 0.0, -1.0], 1.0));
    }

    #[test]
    fn a_buffer_ends_when_it_plays_past_its_end_and_loops_when_asked() {
        let mut buffer = Buffer { size: 400, channels: 1, bits: 16, frequency: MIX_RATE, playing: true, ..Buffer::default() };
        assert!(!advance(&mut buffer, 100, 1.0));
        assert_eq!(buffer.position, 200.0);
        assert!(advance(&mut buffer, 150, 1.0));
        assert!(!buffer.playing);
        let mut looping = Buffer { looping: true, playing: true, ..Buffer { size: 400, channels: 1, bits: 16, frequency: MIX_RATE, ..Buffer::default() } };
        assert!(!advance(&mut looping, 250, 1.0));
        assert_eq!(looping.position, 100.0);
        assert!(looping.playing);
    }

    #[test]
    fn pitch_speeds_the_position_up() {
        let mut buffer = Buffer { size: 4000, channels: 1, bits: 16, frequency: MIX_RATE, playing: true, ..Buffer::default() };
        advance(&mut buffer, 100, 2.0);
        assert_eq!(buffer.position, 400.0);
    }
}
