//! Sound: DirectSound buffers and CD music, mixed in software and sent to SDL3.
//! Time decides how much to mix, so buffers finish with or without a device.
//! The primary buffer's volume is on everything, as DirectSound's is: Drakan's
//! Master Volume. DirectMusic's stream (dmusic/output.rs) asks for it here.

use crate::cpu::{Cpu, GuestFn};
use crate::host::{ddraw, table};
use crate::sys;
use lewton::inside_ogg::OggStreamReader;
use std::collections::{HashMap, VecDeque};
use std::ffi::{c_char, c_int, c_void, CStr};
use std::time::{Duration, Instant};

const DS_OK: u32 = 0;
const MIX_RATE: f64 = 44_100.0;
const MAX_MIX_SECONDS: f64 = 0.25;
/// How far the mix may be behind when a sound starts, stops or moves, before it
/// is brought up to now first (`catch_up`). Not less: an ended 3D sound is kept
/// for a few rounds (`spatial::TAIL_BLOCKS`), so rounds of a few frames for each
/// of several sounds started together would cut its last part off.
const BEHIND: Duration = Duration::from_millis(10);
/// Frames of silence put ahead of the sound when the device has run dry (46 ms),
/// so that late and uneven rounds don't leave it waiting.
const CUSHION: usize = 2048;
/// With this many frames waiting at the device, new sound is dropped.
const MOST_QUEUED: usize = 4 * CUSHION;
const FORMAT_F32: u32 = 0x8120;
const PLAYBACK_DEVICE: u32 = 0xffff_ffff;
const INIT_AUDIO: u32 = 0x10;
const MUSIC_LEVEL: f32 = 0.7;
const STATUS_PLAYING: u32 = 1;
const STATUS_LOOPING: u32 = 4;
const PLAY_LOOPING: u32 = 1;
const BUFFER_PRIMARY: u32 = 1;
const BUFFER_CTRL_3D: u32 = 0x10;
const MCI_OPEN: u32 = 0x803;
const MCI_PLAY: u32 = 0x806;
const MCI_STOP: u32 = 0x808;
const MCI_STATUS: u32 = 0x814;
const MCI_DEVICE: u32 = 1;
const MM_MCINOTIFY: u32 = 0x3b9;
const MCI_NOTIFY_SUCCESSFUL: u32 = 1;

type Pointer = *mut c_void;

#[derive(Clone, Copy, Default)]
struct Buffer {
    data: u32,
    size: u32,
    channels: u32,
    bits: u32,
    /// The primary buffer, whose volume is on everything.
    primary: bool,
    frequency: f64,
    volume: f64,
    pan: f64,
    playing: bool,
    looping: bool,
    position: f64,
    /// The rate the samples were made for; `frequency` is what `SetFrequency` made of it.
    native_rate: f64,
    /// Made with `DSBCAPS_CTRL3D`: where it is and how far it carries.
    spatial: Option<spatial::Params>,
    /// Counts the starts and moves of a sound, so that its 3D stream follows.
    serial: u32,
    /// A sound that ended on its own, as against one that was stopped.
    ended: bool,
    /// COM references, shared with the buffer's 3D interfaces. At 0 the buffer is freed,
    /// and its samples with it unless a duplicate still plays them.
    references: u32,
}

struct Music {
    reader: OggStreamReader<std::fs::File>,
    samples: VecDeque<f32>,
    channels: usize,
    rate: f64,
    fraction: f64,
    track: u32,
    last_track: u32,
}

pub struct Audio {
    buffers: HashMap<u32, Buffer>,
    /// The interface objects handed out for a buffer (3D, EAX), freed with it.
    interfaces: HashMap<u32, Vec<u32>>,
    /// Buffers freed since the start, for the heap log line.
    freed: u64,
    /// The primary buffer's volume, as a factor.
    master: f32,
    device_vtable: u32,
    buffer_vtable: u32,
    stream: Pointer,
    put_data: Option<unsafe extern "C" fn(Pointer, *const c_void, c_int) -> bool>,
    /// The bytes put and not yet taken by the device.
    queued: Option<unsafe extern "C" fn(Pointer) -> c_int>,
    last_mix: Instant,
    music: Option<Music>,
    /// The loudest sample since the last `audio` script step, for headless checks.
    pub peak: f32,
    pub peak_music: f32,
    /// The CD line's volume in the mixer, from 0 to `MIXER_MAXIMUM`, which
    /// scales the music as it did the CD's output.
    music_volume: u32,
    /// The channels of the stream to the device: 2, or 6 for surround 5.1.
    out_channels: u32,
    /// DirectSound3D's buffers and listener, and OpenAL Soft's rendering of them.
    spatial: spatial::Spatial,
    /// What the engine has set through EAX 1.0's property set, and its vtable.
    eax: eax::Eax,
    eax_vtable: u32,
    /// The script's `sound-record`: the stereo mix (2D sounds, a stereo 3D
    /// render, CD music), as the device would get it, without a device too.
    recording: Option<crate::host::dmusic::output::Recording>,
}

impl Audio {
    /// For the heap log line: the sound buffers and the guest memory of their
    /// samples (a duplicate shares its original's, counted once).
    pub fn held(&self) -> String {
        let mut blocks: HashMap<u32, u32> = HashMap::new();
        for buffer in self.buffers.values().filter(|b| b.data != 0) {
            blocks.insert(buffer.data, buffer.size);
        }
        let bytes: u64 = blocks.values().map(|&size| size as u64).sum();
        format!("{} sound buffers ({} sample blocks, {} MiB; {} freed so far)", self.buffers.len(), blocks.len(), bytes >> 20, self.freed)
    }
}

/// One more reference to a sound buffer (its 3D interfaces share the count).
pub(super) fn add_ref_buffer(audio: &mut Audio, buffer: u32) -> u32 {
    match audio.buffers.get_mut(&buffer) {
        Some(entry) => {
            entry.references += 1;
            entry.references
        }
        None => 1,
    }
}

/// One reference fewer; at none the buffer is freed. Until 2026-12-11 `Release`
/// freed nothing, and each level load left its sounds on the game's heap (13 MiB
/// after a few loads in the user's log).
pub(super) fn release_buffer(cpu: &mut Cpu, buffer: u32) -> u32 {
    let Some(entry) = cpu.host.audio.buffers.get_mut(&buffer) else { return 0 };
    entry.references = entry.references.saturating_sub(1);
    let left = entry.references;
    if left == 0 {
        free_buffer(cpu, buffer);
    }
    left
}

/// Frees a buffer: its voice in the 3D renderer, its samples unless a duplicate
/// shares them, its interface objects and the buffer object.
fn free_buffer(cpu: &mut Cpu, buffer: u32) {
    let audio = &mut cpu.host.audio;
    let Some(removed) = audio.buffers.remove(&buffer) else { return };
    audio.freed += 1;
    audio.spatial.forget_buffer(buffer);
    let shared = audio.buffers.values().any(|other| other.data == removed.data);
    let interfaces = audio.interfaces.remove(&buffer).unwrap_or_default();
    if removed.data != 0 && !shared {
        audio.spatial.forget_samples(removed.data);
        cpu.release(removed.data);
    }
    for object in interfaces {
        cpu.release(object);
    }
    cpu.release(buffer);
}

/// Keeps an interface object made for a buffer, to be freed with it.
pub(super) fn keep_interface(audio: &mut Audio, buffer: u32, object: u32) {
    audio.interfaces.entry(buffer).or_default().push(object);
}

impl Default for Audio {
    fn default() -> Audio {
        Audio {
            buffers: HashMap::new(),
            interfaces: HashMap::new(),
            freed: 0,
            master: 1.0,
            device_vtable: 0,
            buffer_vtable: 0,
            stream: std::ptr::null_mut(),
            put_data: None,
            queued: None,
            last_mix: Instant::now(),
            music: None,
            peak: 0.0,
            peak_music: 0.0,
            // A game that never sets it plays its music as loud as the CD was.
            music_volume: MIXER_MAXIMUM,
            out_channels: 2,
            spatial: Default::default(),
            eax: Default::default(),
            eax_vtable: 0,
            recording: None,
        }
    }
}

macro_rules! method {
    ($offset:expr, $arguments:expr, |_cpu| $body:block) => {
        ($offset, $arguments, (|cpu: &mut Cpu| { let result: u32 = $body; cpu.finish(crate::host::asked::constant(result), $arguments); }) as GuestFn)
    };
    ($offset:expr, $arguments:expr, |$cpu:ident| $body:block) => {
        ($offset, $arguments, (|$cpu: &mut Cpu| { let result: u32 = $body; $cpu.finish(result, $arguments); }) as GuestFn)
    };
}

mod spatial;
mod eax;

/// The engine's `Settings101` block was just read to `data`: its sound flags
/// (0x50, `SOUND_FLAGS`) say whether it asks for 3D sound buffers, and a block
/// the game saved in an earlier build may lack the bit (the engine dropped it
/// when the buffers were refused). With the launcher's *3D sound* on, the bit is set
/// whatever the block says; with it off the interfaces are refused and the
/// engine does as it always did.
pub(crate) fn settings_read(cpu: &mut Cpu, data: u32, size: u32) {
    const SOUND_FLAGS: u32 = 0x50;
    if size < SOUND_FLAGS + 4 {
        return;
    }
    let saved = cpu.r32(data + SOUND_FLAGS);
    let rows = SoundRows {
        three_d: spatial::enabled(cpu),
        eax: crate::host::mod_choice(cpu, "eax") != Some(0),
    };
    let flags = sound_flags(saved, rows);
    if flags != saved {
        crate::host::patch445::log_line(&format!("sound: the saved settings' sound flags {saved:#x} are {flags:#x} by the launcher's rows (3D sound {}, EAX {})", rows.three_d, rows.eax));
        cpu.w32(data + SOUND_FLAGS, flags);
    }
}

/// What the launcher's sound rows say.
#[derive(Clone, Copy)]
struct SoundRows {
    /// *3D sound*.
    three_d: bool,
    /// *EAX*.
    eax: bool,
}

/// The engine's sound flags (`Settings101` at 0x50) as the launcher's rows
/// have them: 0x1 3D buffers, 0x2 A3D, 0x4 EAX, 0x8 no sound, which is always cleared:
/// there is no row for it (removed 2026-12-11), so a block saved by an earlier build
/// with *Sound driver* on *No sound* can't leave the game silent. A3D is never
/// asked of the engine, whose own A3D creation can't work here: the *A3D* row
/// is the runtime's (`spatial.rs`). With *3D sound* off the engine's 3D bits
/// stay as saved, since the runtime refuses the interfaces then; EAX needs the
/// 3D buffers.
fn sound_flags(saved: u32, rows: SoundRows) -> u32 {
    const BUFFERS_3D: u32 = 0x1;
    const A3D: u32 = 0x2;
    const EAX: u32 = 0x4;
    const NO_SOUND: u32 = 0x8;
    let mut flags = saved & !(A3D | NO_SOUND);
    if rows.three_d {
        flags |= BUFFERS_3D;
        flags = if rows.eax { flags | EAX } else { flags & !EAX };
    }
    flags
}

/// The channels the game's sound goes out in (6 with surround 5.1), which the
/// music's stream has to ask for too: the sound device keeps the format of the
/// stream that opens it first.
pub(crate) fn stream_channels(cpu: &Cpu) -> usize {
    spatial::stream_channels(cpu) as usize
}

fn buffer_mut<'a>(cpu: &'a mut Cpu, at: u32) -> &'a mut Buffer {
    cpu.host.audio.buffers.entry(at).or_default()
}

fn open_stream(audio: &mut Audio, channels: u32) {
    audio.out_channels = channels;
    if std::env::var_os("RECOMP_HEADLESS").is_some() {
        return;
    }
    unsafe {
        let library = sys::open_sdl();
        if library.is_null() {
            return;
        }
        let find = |name: &str| sys::symbol(library, name);
        let init: unsafe extern "C" fn(u32) -> bool = std::mem::transmute(find("SDL_InitSubSystem"));
        if !init(INIT_AUDIO) {
            return;
        }
        let open: unsafe extern "C" fn(u32, *const [c_int; 3], Pointer, Pointer) -> Pointer = std::mem::transmute(find("SDL_OpenAudioDeviceStream"));
        let resume: unsafe extern "C" fn(Pointer) -> bool = std::mem::transmute(find("SDL_ResumeAudioStreamDevice"));
        let offered = offered_format(library);
        let spec = [FORMAT_F32 as c_int, channels as c_int, MIX_RATE as c_int];
        let stream = open(PLAYBACK_DEVICE, &spec, std::ptr::null_mut(), std::ptr::null_mut());
        if stream.is_null() {
            crate::host::patch445::log_line("sound: SDL opened no sound device, so there's no sound");
        } else {
            resume(stream);
            audio.stream = stream;
            audio.put_data = Some(std::mem::transmute(find("SDL_PutAudioStreamData")));
            audio.queued = Some(std::mem::transmute(find("SDL_GetAudioStreamQueued")));
            let (driver, device) = stream_device(library, stream);
            let mixing = if channels == 2 { "stereo".to_string() } else { format!("{channels} channels") };
            crate::host::patch445::log_line(&format!("sound: {}; mixing {mixing}", describe_device(&driver, &device, offered)));
            // The device keeps the format of the stream that opened it first.
            if let Some((running, rate)) = offered_format(library) {
                crate::host::patch445::log_line(&format!("sound: the device runs {running} channels at {rate} Hz"));
                if (running as u32) < channels {
                    crate::host::patch445::log_line(&format!("sound: the device has fewer channels than the {channels} mixed, so the rest is mixed down"));
                }
            }
        }
    }
}

/// The channels and rate SDL offers for the default sound device, before a
/// stream asks for its own.
///
/// # Safety
///
/// `library` is the loaded SDL3.
unsafe fn offered_format(library: Pointer) -> Option<(i32, i32)> {
    let format: unsafe extern "C" fn(u32, *mut [c_int; 3], *mut c_int) -> bool = std::mem::transmute(sys::symbol(library, "SDL_GetAudioDeviceFormat"));
    let (mut spec, mut frames) = ([0; 3], 0);
    format(PLAYBACK_DEVICE, &mut spec, &mut frames).then_some((spec[1], spec[2]))
}

/// SDL's audio driver, such as `pipewire`, and the name of the device a stream plays on.
///
/// # Safety
///
/// `library` is the loaded SDL3 and `stream` one of its audio streams.
unsafe fn stream_device(library: Pointer, stream: Pointer) -> (String, String) {
    let find = |name: &str| sys::symbol(library, name);
    let driver: unsafe extern "C" fn() -> *const c_char = std::mem::transmute(find("SDL_GetCurrentAudioDriver"));
    let device_of: unsafe extern "C" fn(Pointer) -> u32 = std::mem::transmute(find("SDL_GetAudioStreamDevice"));
    let name: unsafe extern "C" fn(u32) -> *const c_char = std::mem::transmute(find("SDL_GetAudioDeviceName"));
    (text(driver()), text(name(device_of(stream))))
}

/// One line for the log: the driver, the device, and what the system offers.
fn describe_device(driver: &str, device: &str, offered: Option<(i32, i32)>) -> String {
    let offered = match offered {
        Some((channels, rate)) => format!("{channels} channels at {rate} Hz"),
        None => "unknown".to_string(),
    };
    format!("SDL audio driver {driver}, device {device:?}, the system offers {offered}")
}

/// A C string from SDL, or nothing.
unsafe fn text(at: *const c_char) -> String {
    if at.is_null() {
        return String::new();
    }
    CStr::from_ptr(at).to_string_lossy().into_owned()
}

/// A stream of float samples to the system's default sound device, which the
/// speaker test plays in as many channels as the layout it tests has.
pub struct Output {
    stream: Pointer,
    put: unsafe extern "C" fn(Pointer, *const c_void, c_int) -> bool,
    queued: unsafe extern "C" fn(Pointer) -> c_int,
    destroy: unsafe extern "C" fn(Pointer),
    /// The stream's channels.
    pub channels: u32,
    /// SDL's audio driver, such as `pipewire`, and the device's name.
    pub driver: String,
    pub device: String,
    /// The channels and rate the system offered, before this stream asked for
    /// its own.
    pub offered: Option<(i32, i32)>,
}

impl Output {
    /// Opens a stream of `channels` (2, 4 or 6); the system fits it to the
    /// device's own speakers.
    pub fn open(channels: u32) -> Result<Output, String> {
        // SAFETY: each type is the one SDL3's headers give the name.
        unsafe {
            let library = sys::open_sdl();
            if library.is_null() {
                return Err("SDL3 couldn't be loaded".to_string());
            }
            let find = |name: &str| sys::symbol(library, name);
            let error: unsafe extern "C" fn() -> *const c_char = std::mem::transmute(find("SDL_GetError"));
            let problem = |what: &str| format!("{what}: {}", text(error()));
            let init: unsafe extern "C" fn(u32) -> bool = std::mem::transmute(find("SDL_InitSubSystem"));
            if !init(INIT_AUDIO) {
                return Err(problem("SDL's sound didn't start"));
            }
            let offered = offered_format(library);
            let open: unsafe extern "C" fn(u32, *const [c_int; 3], Pointer, Pointer) -> Pointer = std::mem::transmute(find("SDL_OpenAudioDeviceStream"));
            let resume: unsafe extern "C" fn(Pointer) -> bool = std::mem::transmute(find("SDL_ResumeAudioStreamDevice"));
            let spec = [FORMAT_F32 as c_int, channels as c_int, MIX_RATE as c_int];
            let mut stream = open(PLAYBACK_DEVICE, &spec, std::ptr::null_mut(), std::ptr::null_mut());
            let mut refused = String::new();
            if stream.is_null() {
                // Some devices (a headset's, in the system's own rate) refuse the
                // rate asked for: try the rate the system offers.
                refused = problem("no sound device opened");
                if let Some((_, rate)) = offered.filter(|&(_, rate)| rate > 0 && rate != MIX_RATE as i32) {
                    let again = [FORMAT_F32 as c_int, channels as c_int, rate];
                    stream = open(PLAYBACK_DEVICE, &again, std::ptr::null_mut(), std::ptr::null_mut());
                    crate::host::patch445::log_line(&format!(
                        "speaker test: {channels} channels at {} Hz refused ({refused}); trying the system's {rate} Hz: {}",
                        MIX_RATE as u32,
                        if stream.is_null() { problem("refused too") } else { "opened".to_string() }
                    ));
                }
            }
            if stream.is_null() {
                // Next: the device's own format with ours as the stream's input
                // (SDL converts), then another audio driver. Every try is in the log.
                let null_spec: *const [c_int; 3] = std::ptr::null();
                stream = open(PLAYBACK_DEVICE, null_spec, std::ptr::null_mut(), std::ptr::null_mut());
                if stream.is_null() {
                    crate::host::patch445::log_line(&format!("speaker test: the device's own format refused too: {}", problem("no sound device opened")));
                } else {
                    let set_format: unsafe extern "C" fn(Pointer, *const [c_int; 3], *const [c_int; 3]) -> bool = std::mem::transmute(find("SDL_SetAudioStreamFormat"));
                    let fitted = set_format(stream, &spec, null_spec);
                    crate::host::patch445::log_line(&format!("speaker test: opened in the device's own format; {channels} channels at {} Hz as input: {}", MIX_RATE as u32, if fitted { "ok".to_string() } else { problem("refused") }));
                    if !fitted {
                        let destroy: unsafe extern "C" fn(Pointer) = std::mem::transmute(find("SDL_DestroyAudioStream"));
                        destroy(stream);
                        stream = std::ptr::null_mut();
                    }
                }
            }
            if stream.is_null() {
                let set_hint: unsafe extern "C" fn(*const c_char, *const c_char) -> bool = std::mem::transmute(find("SDL_SetHint"));
                let quit: unsafe extern "C" fn(u32) = std::mem::transmute(find("SDL_QuitSubSystem"));
                quit(INIT_AUDIO);
                set_hint(c"SDL_AUDIO_DRIVER".as_ptr(), c"directsound".as_ptr());
                let started = init(INIT_AUDIO);
                if started {
                    let again = [FORMAT_F32 as c_int, channels as c_int, MIX_RATE as c_int];
                    stream = open(PLAYBACK_DEVICE, &again, std::ptr::null_mut(), std::ptr::null_mut());
                }
                crate::host::patch445::log_line(&format!("speaker test: the directsound driver: {}", if stream.is_null() { problem("refused too") } else { "opened".to_string() }));
            }
            if stream.is_null() {
                let offers = offered.map_or("it didn't say what it offers".to_string(), |(channels, rate)| format!("the system offers {channels} channels at {rate} Hz"));
                return Err(format!("{refused} (asked for {channels} channels at {} Hz; {offers})", MIX_RATE as u32));
            }
            resume(stream);
            let (driver, device) = stream_device(library, stream);
            Ok(Output {
                stream,
                put: std::mem::transmute(find("SDL_PutAudioStreamData")),
                queued: std::mem::transmute(find("SDL_GetAudioStreamQueued")),
                destroy: std::mem::transmute(find("SDL_DestroyAudioStream")),
                channels,
                driver,
                device,
                offered,
            })
        }
    }

    pub fn put(&self, samples: &[f32]) {
        unsafe { (self.put)(self.stream, samples.as_ptr() as *const c_void, std::mem::size_of_val(samples) as c_int) };
    }

    /// Bytes put and not yet taken by the device.
    pub fn queued_bytes(&self) -> usize {
        unsafe { (self.queued)(self.stream) }.max(0) as usize
    }

    /// One line for the log.
    pub fn describe(&self) -> String {
        describe_device(&self.driver, &self.device, self.offered)
    }
}

impl Drop for Output {
    fn drop(&mut self) {
        unsafe { (self.destroy)(self.stream) };
    }
}

fn create_buffer(cpu: &mut Cpu) -> u32 {
    let (description, out) = (cpu.arg(1), cpu.arg(2));
    let flags = cpu.r32(description + 4);
    let size = cpu.r32(description + 8);
    let format = cpu.r32(description + 16);
    let vtable = cpu.host.audio.buffer_vtable;
    let at = ddraw::object(cpu, vtable);
    let (channels, rate, bits) = if format != 0 {
        (cpu.r16(format + 2) as u32, cpu.r32(format + 4), cpu.r16(format + 14) as u32)
    } else {
        (2, 22_050, 16)
    };
    let data = if flags & BUFFER_PRIMARY != 0 { 0 } else { cpu.allocate(size.max(1)) };
    if data != 0 {
        cpu.fill(data, size, 0);
    }
    let primary = flags & BUFFER_PRIMARY != 0;
    let spatial = (!primary && flags & BUFFER_CTRL_3D != 0).then(spatial::Params::default);
    *buffer_mut(cpu, at) = Buffer { data, size, channels, bits, frequency: rate as f64, native_rate: rate as f64, primary, spatial, references: 1, ..Buffer::default() };
    cpu.w32(out, at);
    DS_OK
}

/// `DuplicateSoundBuffer`: a second object over the same samples, with its own
/// position, volume, pan, frequency and play state. The engine starts a sound
/// that is still playing this way (up to three at once), so each start can be heard.
fn duplicate_buffer(cpu: &mut Cpu) -> u32 {
    const DSERR_INVALIDPARAM: u32 = 0x8007_0057;
    let (source, out) = (cpu.arg(1), cpu.arg(2));
    let Some(original) = cpu.host.audio.buffers.get(&source).copied() else {
        return DSERR_INVALIDPARAM;
    };
    let vtable = cpu.host.audio.buffer_vtable;
    let at = ddraw::object(cpu, vtable);
    *buffer_mut(cpu, at) = Buffer { playing: false, looping: false, position: 0.0, ended: false, references: 1, ..original };
    cpu.w32(out, at);
    DS_OK
}

fn lock(cpu: &mut Cpu) -> u32 {
    let (this, offset, wanted, first, first_size, second, second_size) =
        (cpu.arg(0), cpu.arg(1), cpu.arg(2), cpu.arg(3), cpu.arg(4), cpu.arg(5), cpu.arg(6));
    let buffer = *buffer_mut(cpu, this);
    // The samples may change: a 3D stream made from them before is out of date.
    cpu.host.audio.spatial.forget_samples(buffer.data);
    let wanted = wanted.min(buffer.size);
    let offset = offset % buffer.size.max(1);
    let run = wanted.min(buffer.size - offset);
    cpu.w32(first, buffer.data + offset);
    cpu.w32(first_size, run);
    if second != 0 {
        cpu.w32(second, if wanted > run { buffer.data } else { 0 });
    }
    if second_size != 0 {
        cpu.w32(second_size, wanted - run);
    }
    DS_OK
}

fn build_tables(cpu: &mut Cpu) {
    if cpu.host.audio.device_vtable != 0 {
        return;
    }
    // QueryInterface of the device: no other interfaces. The buffers have 3D
    // ones (`spatial`), unless the launcher's row is off, and then the game mixes
    // in plain stereo.
    const E_NOINTERFACE: u32 = 0x8000_4002;
    let common: [ddraw::Method; 3] = [
        method!(0x00, 3, |cpu| { let out = cpu.arg(2); cpu.w32(out, 0); E_NOINTERFACE }),
        method!(0x04, 1, |_cpu| { 1 }),
        method!(0x08, 1, |_cpu| { 0 }),
    ];
    let mut device = common.to_vec();
    device.extend([
        method!(0x0c, 4, |cpu| { create_buffer(cpu) }),
        // GetCaps: secondary buffers in 8 and 16 bits, mono and stereo, up to 44.1 kHz.
        method!(0x10, 2, |cpu| {
            let at = cpu.arg(1);
            let size = cpu.r32(at).clamp(8, 96);
            cpu.fill(at + 4, size - 4, 0);
            cpu.w32(at + 4, 0x1 | 0x2 | 0x4 | 0x10 | 0x20 | 0x40 | 0x100 | 0x200 | 0x400 | 0x800);
            cpu.w32(at + 8, 4000);
            cpu.w32(at + 12, 44_100);
            cpu.w32(at + 16, 1);
            cpu.w32(at + 20, 64);
            cpu.w32(at + 24, 64);
            DS_OK
        }),
        method!(0x14, 3, |cpu| { duplicate_buffer(cpu) }),
        method!(0x1c, 1, |_cpu| { DS_OK }),
        method!(0x20, 2, |cpu| { let at = cpu.arg(1); cpu.w32(at, 0); DS_OK }),
        method!(0x24, 2, |_cpu| { DS_OK }),
        method!(0x28, 2, |_cpu| { DS_OK }),
        method!(0x18, 3, |_cpu| { DS_OK }),
    ]);
    let mut buffer = common.to_vec();
    buffer[0] = method!(0x00, 3, |cpu| { spatial::query_buffer(cpu) });
    buffer[1] = method!(0x04, 1, |cpu| { let this = cpu.arg(0); add_ref_buffer(&mut cpu.host.audio, this) });
    buffer[2] = method!(0x08, 1, |cpu| { let this = cpu.arg(0); release_buffer(cpu, this) });
    buffer.extend([
        // GetCaps: DSBCAPS with the buffer's size.
        method!(0x0c, 2, |cpu| {
            let (this, at) = (cpu.arg(0), cpu.arg(1));
            let buffer = *buffer_mut(cpu, this);
            cpu.fill(at + 4, 16, 0);
            cpu.w32(at + 8, buffer.size);
            // The engine's EAX probe wants a 3D buffer in hardware (DSBCAPS_LOCHARDWARE
            // 0x4, CTRL3D 0x10) before it asks for the property set.
            if buffer.spatial.is_some() && spatial::eax_offered(cpu) {
                cpu.w32(at + 4, 0x4 | 0x10);
            }
            DS_OK
        }),
        // GetFormat: the WAVEFORMATEX the buffer was made with.
        method!(0x14, 4, |cpu| {
            let (this, at, room, written) = (cpu.arg(0), cpu.arg(1), cpu.arg(2), cpu.arg(3));
            let buffer = *buffer_mut(cpu, this);
            if at != 0 && room >= 16 {
                let channels = buffer.channels.max(1);
                let align = channels * buffer.bits.max(8) / 8;
                cpu.w16(at, 1);
                cpu.w16(at + 2, channels as u16);
                cpu.w32(at + 4, buffer.frequency as u32);
                cpu.w32(at + 8, buffer.frequency as u32 * align);
                cpu.w16(at + 12, align as u16);
                cpu.w16(at + 14, buffer.bits.max(8) as u16);
            }
            if written != 0 { cpu.w32(written, 16); }
            DS_OK
        }),
        // SetFormat: only the primary buffer takes one, and the mix stays at 44.1 kHz.
        method!(0x38, 2, |_cpu| { DS_OK }),
        method!(0x10, 3, |cpu| {
            let (this, play, write) = (cpu.arg(0), cpu.arg(1), cpu.arg(2));
            let at = reported_position(buffer_mut(cpu, this));
            if play != 0 { cpu.w32(play, at); }
            if write != 0 { cpu.w32(write, at); }
            DS_OK
        }),
        method!(0x18, 2, |cpu| { let (this, at) = (cpu.arg(0), cpu.arg(1)); let value = buffer_mut(cpu, this).volume as i32 as u32; cpu.w32(at, value); DS_OK }),
        method!(0x1c, 2, |cpu| { let (this, at) = (cpu.arg(0), cpu.arg(1)); let value = buffer_mut(cpu, this).pan as i32 as u32; cpu.w32(at, value); DS_OK }),
        method!(0x20, 2, |cpu| { let (this, at) = (cpu.arg(0), cpu.arg(1)); let value = buffer_mut(cpu, this).frequency as u32; cpu.w32(at, value); DS_OK }),
        method!(0x24, 2, |cpu| {
            let (this, at) = (cpu.arg(0), cpu.arg(1));
            let buffer = *buffer_mut(cpu, this);
            let status = if buffer.playing { STATUS_PLAYING | if buffer.looping { STATUS_LOOPING } else { 0 } } else { 0 };
            cpu.w32(at, status);
            DS_OK
        }),
        method!(0x2c, 8, |cpu| { lock(cpu) }),
        method!(0x30, 4, |cpu| {
            let (this, flags) = (cpu.arg(0), cpu.arg(3));
            play(cpu, this, flags);
            DS_OK
        }),
        method!(0x34, 2, |cpu| {
            let (this, at) = (cpu.arg(0), cpu.arg(1));
            move_to(cpu, this, at);
            DS_OK
        }),
        method!(0x3c, 2, |cpu| { let (this, value) = (cpu.arg(0), cpu.arg(1) as i32); set_volume(cpu, this, value); DS_OK }),
        method!(0x40, 2, |cpu| { let (this, value) = (cpu.arg(0), cpu.arg(1) as i32); buffer_mut(cpu, this).pan = value as f64; DS_OK }),
        method!(0x44, 2, |cpu| { let (this, value) = (cpu.arg(0), cpu.arg(1)); set_frequency(buffer_mut(cpu, this), value); DS_OK }),
        method!(0x48, 1, |cpu| { let this = cpu.arg(0); stop(cpu, this); DS_OK }),
        method!(0x4c, 5, |_cpu| { DS_OK }),
        method!(0x50, 1, |_cpu| { DS_OK }),
    ]);
    cpu.host.audio.device_vtable = ddraw::build_vtable(cpu, "IDirectSound", 11, &device);
    cpu.host.audio.buffer_vtable = ddraw::build_vtable(cpu, "IDirectSoundBuffer", 21, &buffer);
    spatial::build(cpu);
    let channels = spatial::stream_channels(cpu);
    open_stream(&mut cpu.host.audio, channels);
}

/// Whether the mix, made up to `last`, is so far behind that a sound's start
/// would fall into the time still to be made.
fn behind(last: Instant, now: Instant) -> bool {
    now.duration_since(last) >= BEHIND
}

/// Brings the mix up to now before a sound starts, stops or moves. The game can
/// be busy for a second right before (loading), and `pump` then makes up to a
/// quarter second of sound for that time. Left for after `Play`, it was made
/// with the sound that had only just started, which lost its beginning.
fn catch_up(cpu: &mut Cpu) {
    if behind(cpu.host.audio.last_mix, Instant::now()) {
        pump(cpu);
    }
}

/// The buffer's `Play`.
fn play(cpu: &mut Cpu, this: u32, flags: u32) {
    catch_up(cpu);
    let buffer = buffer_mut(cpu, this);
    if !buffer.playing {
        buffer.serial += 1;
        buffer.ended = false;
    }
    buffer.playing = true;
    buffer.looping = flags & PLAY_LOOPING != 0;
}

/// The buffer's `Stop`: what it played until now is heard, and its position is
/// where it stopped.
fn stop(cpu: &mut Cpu, this: u32) {
    catch_up(cpu);
    buffer_mut(cpu, this).playing = false;
}

/// The buffer's `SetCurrentPosition`, in bytes.
fn move_to(cpu: &mut Cpu, this: u32, at: u32) {
    catch_up(cpu);
    let buffer = buffer_mut(cpu, this);
    buffer.position = at as f64;
    buffer.serial += 1;
}

/// The play position the game is told: a whole frame inside the buffer, as
/// DirectSound gives it. The mixer stops between two frames when the rates
/// differ. Drakan only reads how far a sound has played from it (`Drakan.exe`
/// 0x430620); Discworld Noir wrote its speech there, which became noise.
fn reported_position(buffer: &Buffer) -> u32 {
    let frame_size = (buffer.channels * buffer.bits / 8).max(1);
    let at = buffer.position as u32 / frame_size * frame_size;
    if at < buffer.size { at } else { 0 }
}

/// `SetFrequency`: 0 is `DSBFREQUENCY_ORIGINAL`, back to the rate the buffer
/// was made with (DSOAL's `Buffer::SetFrequency`); it was ignored before, so a
/// sound kept the last pitch the game gave it.
fn set_frequency(buffer: &mut Buffer, value: u32) {
    buffer.frequency = if value == 0 { buffer.native_rate } else { value as f64 };
}

/// A DirectSound volume, in hundredths of a decibel, as a factor (the shared rule).
fn amplitude(volume: f64) -> f32 {
    recomp_host::sound::amplitude(volume)
}

fn set_volume(cpu: &mut Cpu, at: u32, value: i32) {
    let buffer = buffer_mut(cpu, at);
    buffer.volume = value as f64;
    if buffer.primary {
        cpu.host.audio.master = amplitude(value as f64);
    }
    super::dmusic::volume_changed(cpu);
}

impl Audio {
    /// The 3D sounds' loudest left and right since the last call, and what
    /// plays them, for the `audio` step.
    pub(crate) fn report_3d(&mut self) -> String {
        self.spatial.report()
    }

    /// The loudest 3D sound since the last call, of one channel or all, for the
    /// `audio-3d` step.
    /// The script's `sound-record:NAME`: records the stereo mix from now on.
    pub(crate) fn record(&mut self, path: &std::path::Path) -> std::io::Result<()> {
        self.recording = Some(crate::host::dmusic::output::Recording::create(path)?);
        Ok(())
    }

    /// The 2D sounds playing now (those the runtime mixes itself), one line
    /// each: rate (and the rate it was made for), format, length, loop, volume.
    pub(crate) fn report_playing(&self) -> Vec<String> {
        let mut lines: Vec<(u32, String)> = self
            .buffers
            .iter()
            .filter(|(_, buffer)| buffer.playing && buffer.data != 0)
            .map(|(&at, buffer)| {
                let frames = buffer.size / (buffer.channels * buffer.bits / 8).max(1);
                let placed = if buffer.spatial.is_some() { ", 3D buffer" } else { "" };
                (at, format!(
                    "sound {at:#x}: {:.0} Hz (made for {:.0}), {} bit, {} channel(s), {frames} frames, {}, volume {:.0}, pan {:.0}{placed}",
                    buffer.frequency, buffer.native_rate, buffer.bits, buffer.channels,
                    if buffer.looping { "looping" } else { "once" }, buffer.volume, buffer.pan,
                ))
            })
            .collect();
        lines.sort();
        lines.into_iter().map(|(_, line)| line).collect()
    }

    pub(crate) fn take_peak_3d(&mut self, channel: Option<usize>) -> f32 {
        self.spatial.take_peak(channel)
    }

    /// The 3D sounds' level in dB since the last call (none for silence), for the
    /// `audio-level` step.
    pub(crate) fn take_level_3d(&mut self) -> Option<f64> {
        self.spatial.take_level()
    }

    /// The most sounds in the EAX room at once since the last call, for the
    /// `audio-room` step.
    pub(crate) fn take_room_voices(&mut self) -> usize {
        self.spatial.take_room_voices()
    }

    /// A buffer's own volume and the primary buffer's, which is on top of it.
    pub(crate) fn volumes_of(&self, buffer: u32) -> (f32, f32) {
        (self.buffers.get(&buffer).map_or(1.0, |buffer| amplitude(buffer.volume)), self.master)
    }
}

fn sample_at(cpu: &Cpu, buffer: &Buffer, frame: u32, channel: u32) -> f32 {
    let channel = channel.min(buffer.channels.max(1) - 1);
    let width = buffer.bits / 8;
    let at = buffer.data + (frame * buffer.channels + channel) * width;
    if at + width > buffer.data + buffer.size {
        return 0.0;
    }
    if width == 1 {
        (cpu.r8(at) as f32 - 128.0) / 128.0
    } else {
        cpu.r16(at) as i16 as f32 / 32768.0
    }
}

/// The sound between two frames, `frame` counted in fractions (the shared rule:
/// taking the nearest frame mirrored Drakan's 11025 Hz cave rumble into a
/// whine at 11 kHz).
fn sample_between(cpu: &Cpu, buffer: &Buffer, frame: f64, frames: f64, channel: u32) -> f32 {
    recomp_host::sound::between(|at| sample_at(cpu, buffer, at, channel), frame, frames, buffer.looping)
}

/// Adds one playing buffer to the mix, and moves its position on.
fn mix_buffer(cpu: &Cpu, buffer: &mut Buffer, mix: &mut [f32], peak: &mut f32) {
    let gain = amplitude(buffer.volume);
    // Panning quietens one side only.
    let (left, right) = recomp_host::sound::pan_gains(buffer.pan);
    let (left_gain, right_gain) = (gain * left, gain * right);
    let frame_size = (buffer.channels * buffer.bits / 8).max(1) as f64;
    let step = buffer.frequency / MIX_RATE;
    let frames = buffer.size as f64 / frame_size;
    let mut frame = buffer.position / frame_size;
    for output in mix.chunks_exact_mut(2) {
        if frame >= frames {
            if !buffer.looping {
                buffer.playing = false;
                frame = 0.0;
                break;
            }
            frame -= frames;
        }
        let (left, right) = (sample_between(cpu, buffer, frame, frames, 0), sample_between(cpu, buffer, frame, frames, 1));
        output[0] += left * left_gain;
        output[1] += right * right_gain;
        *peak = peak.max(left.abs());
        frame += step;
    }
    buffer.position = frame * frame_size;
}

fn mix_music(music: &mut Music, volume: u32, mix: &mut [f32], peak: &mut f32) -> bool {
    let step = music.rate / MIX_RATE;
    let level = MUSIC_LEVEL * music_gain(volume);
    for output in mix.chunks_exact_mut(2) {
        while music.samples.len() < music.channels * 2 {
            match music.reader.read_dec_packet_itl() {
                Ok(Some(packet)) => music.samples.extend(packet.iter().map(|&s| s as f32 / 32768.0)),
                _ => return false,
            }
        }
        let left = music.samples[0];
        let right = music.samples[music.channels - 1];
        output[0] += left * level;
        output[1] += right * level;
        *peak = peak.max((left * level / MUSIC_LEVEL).abs());
        music.fraction += step;
        while music.fraction >= 1.0 {
            music.fraction -= 1.0;
            for _ in 0..music.channels {
                music.samples.pop_front();
            }
        }
    }
    true
}

/// The whole frames due since sound was made up to `last`, and the time they
/// reach. The rest of a frame is left for the next round: rounds come hundreds
/// of times a second, and dropping it each time made too little sound, which the
/// device filled with gaps. After a long stall only the last part is made.
fn frames_due(last: Instant, now: Instant) -> (usize, Instant) {
    let seconds = now.duration_since(last).as_secs_f64();
    if seconds > MAX_MIX_SECONDS {
        return ((MAX_MIX_SECONDS * MIX_RATE) as usize, now);
    }
    let frames = (seconds * MIX_RATE) as usize;
    (frames, last + Duration::from_secs_f64(frames as f64 / MIX_RATE))
}

/// What goes to a device that has `queued` frames waiting, when `frames` are
/// new: the frames of silence put ahead, and how many of the oldest new ones
/// are left out. A dry device has already played silence where a long stall's
/// sound belonged, so only the end of it follows: all of it would stay behind
/// as delay.
fn feed(queued: usize, frames: usize) -> (usize, usize) {
    if queued == 0 {
        (CUSHION, frames.saturating_sub(CUSHION))
    } else if queued >= MOST_QUEUED {
        (0, frames)
    } else {
        (0, 0)
    }
}

/// The stereo mix of the runtime as the front pair of `channels`, the rest
/// silent, with what the renderer made in those channels added: the 3D sounds
/// of 5.1 reach the centre and the rear speakers, the music and the 2D sounds
/// stay in front. `around` is empty, or `channels` to a frame.
fn spread(mix: &[f32], around: &[f32], channels: usize) -> Vec<f32> {
    let mut out = vec![0f32; mix.len() / 2 * channels];
    for (at, frame) in mix.chunks_exact(2).enumerate() {
        out[at * channels..at * channels + 2].copy_from_slice(frame);
    }
    for (sample, extra) in out.iter_mut().zip(around) {
        *sample += extra;
    }
    out
}

/// Mixes what time has passed, and sends it to the device if there is one.
pub fn pump(cpu: &mut Cpu) {
    let now = Instant::now();
    let (frames, reached) = frames_due(cpu.host.audio.last_mix, now);
    if frames == 0 {
        return;
    }
    cpu.host.audio.last_mix = reached;
    let mut mix = vec![0f32; frames * 2];
    let mut peak = 0f32;
    // The sounds with a 3D buffer are the renderer's, which moves them on.
    let (routed, rendered) = spatial::render(cpu, frames);
    let keys: Vec<u32> = cpu.host.audio.buffers.iter().filter(|(k, b)| b.playing && b.data != 0 && !routed.contains(k)).map(|(k, _)| *k).collect();
    for key in keys {
        let mut buffer = cpu.host.audio.buffers[&key];
        mix_buffer(cpu, &mut buffer, &mut mix, &mut peak);
        cpu.host.audio.buffers.insert(key, buffer);
    }
    cpu.host.audio.peak = cpu.host.audio.peak.max(peak);
    let master = cpu.host.audio.master;
    if master != 1.0 {
        mix.iter_mut().for_each(|sample| *sample *= master);
    }
    // The 3D sounds have the master volume in their gain already. A stereo
    // render joins the mix; one of more channels goes to the device beside it.
    let around = if rendered.len() == frames * 2 {
        for (sample, spatial) in mix.iter_mut().zip(&rendered) {
            *sample += spatial;
        }
        Vec::new()
    } else {
        rendered
    };
    let mut music_peak = 0f32;
    if let Some(mut music) = cpu.host.audio.music.take() {
        if mix_music(&mut music, cpu.host.audio.music_volume, &mut mix, &mut music_peak) {
            cpu.host.audio.music = Some(music);
        } else if music.track + 1 < music.last_track {
            let (next, last) = (music.track + 1, music.last_track);
            start_track(cpu, next, last);
        } else {
            cpu.host.messages.push_back((MM_MCINOTIFY, MCI_NOTIFY_SUCCESSFUL, MCI_DEVICE));
        }
    }
    cpu.host.audio.peak_music = cpu.host.audio.peak_music.max(music_peak);
    if let Some(recording) = cpu.host.audio.recording.as_mut() {
        let clamped: Vec<f32> = mix.iter().map(|sample| sample.clamp(-1.0, 1.0)).collect();
        if let Err(error) = recording.add(&clamped) {
            println!("sound: recording stopped: {error}");
            cpu.host.audio.recording = None;
        }
    }
    if let (Some(put), Some(queued)) = (cpu.host.audio.put_data, cpu.host.audio.queued) {
        let channels = cpu.host.audio.out_channels as usize;
        let mut out = if channels == 2 { mix } else { spread(&mix, &around, channels) };
        for sample in &mut out {
            *sample = sample.clamp(-1.0, 1.0);
        }
        let stream = cpu.host.audio.stream;
        let send = |samples: &[f32]| unsafe { put(stream, samples.as_ptr() as *const c_void, (samples.len() * 4) as c_int) };
        // A frame is a sample of four bytes in each channel.
        let (silence, left_out) = feed(unsafe { queued(stream) }.max(0) as usize / (4 * channels), frames);
        if silence > 0 {
            send(&vec![0f32; silence * channels]);
        }
        if left_out < frames {
            send(&out[left_out * channels..]);
        }
    }
}

/// The prefix for CD tracks now, from the game's `recompMusic`: the first whose
/// condition holds, or else the one without a condition. Incubation's cutscenes
/// use `music/Track`, whose files hold their speech and sound, and the rest of
/// the game `music/Arack`, as GOG's own CD shim does.
fn music_prefix(cpu: &Cpu) -> Option<&'static str> {
    let music = cpu.host.music;
    let matching = music.iter().find(|(_, address, value)| *address != 0 && cpu.r32(*address) == *value);
    matching.or_else(|| music.iter().find(|(_, address, _)| *address == 0)).map(|(prefix, _, _)| *prefix)
}

/// The prefix's folder and the start of its file names.
fn music_place(cpu: &Cpu, prefix: &str) -> (std::path::PathBuf, String) {
    let (folder, start) = prefix.rsplit_once('/').unwrap_or(("", prefix));
    (cpu.host.folder.join(folder), start.to_lowercase())
}

/// The highest track number any prefix has a file for: the "disc's" track count.
fn track_count(cpu: &Cpu) -> u32 {
    let mut highest = 0;
    for (prefix, _, _) in cpu.host.music {
        let (folder, start) = music_place(cpu, prefix);
        for entry in std::fs::read_dir(&folder).into_iter().flatten().flatten() {
            let name = entry.file_name().to_string_lossy().to_lowercase();
            let number = name.strip_prefix(&start).and_then(|rest| rest.strip_suffix(".ogg")).and_then(|digits| digits.parse::<u32>().ok());
            highest = highest.max(number.unwrap_or(0));
        }
    }
    highest
}

/// CD track N is `<prefix>NN.ogg` in the game's folder.
fn start_track(cpu: &mut Cpu, track: u32, last_track: u32) {
    let file = music_prefix(cpu).and_then(|prefix| {
        let (folder, start) = music_place(cpu, prefix);
        let name = format!("{start}{track:02}.ogg");
        if std::env::var_os("RECOMP_TRACE").is_some() {
            println!("  CD track {track} from {prefix}");
        }
        let entries = std::fs::read_dir(&folder).ok()?;
        entries.flatten().find(|e| e.file_name().to_string_lossy().eq_ignore_ascii_case(&name)).map(|e| e.path())
    });
    cpu.host.audio.music = file.and_then(|path| {
        let reader = OggStreamReader::new(std::fs::File::open(path).ok()?).ok()?;
        let (channels, rate) = (reader.ident_hdr.audio_channels as usize, reader.ident_hdr.audio_sample_rate as f64);
        Some(Music { reader, samples: VecDeque::new(), channels, rate, fraction: 0.0, track, last_track })
    });
    if cpu.host.audio.music.is_none() {
        cpu.host.messages.push_back((MM_MCINOTIFY, MCI_NOTIFY_SUCCESSFUL, MCI_DEVICE));
    }
}

fn send_command(cpu: &mut Cpu) -> u32 {
    const STATUS_ITEM_MODE: u32 = 4;
    const STATUS_NUMBER_OF_TRACKS: u32 = 3;
    const STATUS_ITEM_FLAG: u32 = 0x100;
    const MODE_STOP: u32 = 526;
    let (command, flags, parameters) = (cpu.arg(1), cpu.arg(2), cpu.arg(3));
    match command {
        MCI_OPEN => cpu.w32(parameters + 4, MCI_DEVICE),
        MCI_PLAY => {
            let (first, last) = (cpu.r32(parameters + 4), cpu.r32(parameters + 8));
            if std::env::var_os("RECOMP_TRACE").is_some() {
                println!("  CD play {first} to {last}");
            }
            start_track(cpu, first, last.max(first + 1));
        }
        MCI_STOP => cpu.host.audio.music = None,
        MCI_STATUS if flags & STATUS_ITEM_FLAG != 0 => {
            let item = cpu.r32(parameters + 8);
            let value = match item {
                STATUS_NUMBER_OF_TRACKS => track_count(cpu),
                STATUS_ITEM_MODE => MODE_STOP,
                _ => 0,
            };
            cpu.w32(parameters + 4, value);
        }
        _ => {}
    }
    0
}

pub fn find_dsound(name: &str) -> Option<GuestFn> {
    table! { name;
        "DirectSoundCreate" 3 |cpu| { direct_sound_create(cpu) }
        "#1" 3 |cpu| { direct_sound_create(cpu) }
        // DirectSoundEnumerateA: one device, the primary one, with no GUID.
        "#2" 2 |cpu| {
            let (callback, context) = (cpu.arg(0), cpu.arg(1));
            let description = cpu.allocate(64);
            cpu.write_string(description, "Primary Sound Driver");
            let module = cpu.allocate(4);
            cpu.write_string(module, "");
            super::call_guest(cpu, callback, &[0, description, module, context]);
            DS_OK
        }
    }
}

fn direct_sound_create(cpu: &mut Cpu) -> u32 {
    build_tables(cpu);
    let vtable = cpu.host.audio.device_vtable;
    let at = ddraw::object(cpu, vtable);
    let out = cpu.arg(1);
    cpu.w32(out, at);
    DS_OK
}

/// The mixer's volume, as Windows' volume control applied it: in proportion.
pub(crate) fn music_gain(volume: u32) -> f32 {
    volume.min(MIXER_MAXIMUM) as f32 / MIXER_MAXIMUM as f32
}

const MIXER_MAXIMUM: u32 = 0xffff;
const MIXER_HANDLE: u32 = 0x4d58;
const MIXERR_INVALLINE: u32 = 1024;
const MIXERR_INVALCONTROL: u32 = 1025;
const MMSYSERR_INVALPARAM: u32 = 11;
const COMPONENTTYPE_SRC_COMPACTDISC: u32 = 0x1005;
const CONTROLTYPE_VOLUME: u32 = 0x5003_0001;
const GETLINEINFOF_COMPONENTTYPE: u32 = 3;
const GETLINECONTROLSF_ONEBYTYPE: u32 = 2;
const CD_LINE: u32 = 0x0001_0000;
const CD_VOLUME: u32 = 1;

/// One mixer with a CD audio line, whose volume control sets how loud the
/// music plays. Games such as Incubation set their music volume there, since
/// CD audio went from the drive to the sound card by cable, not through the
/// program. Other lines don't exist, and the game falls back or gives up.
fn mixer_line_info(cpu: &mut Cpu) -> u32 {
    let (line, flags) = (cpu.arg(1), cpu.arg(2));
    if flags & 0xf != GETLINEINFOF_COMPONENTTYPE || cpu.r32(line + 24) != COMPONENTTYPE_SRC_COMPACTDISC {
        return MIXERR_INVALLINE;
    }
    cpu.w32(line + 12, CD_LINE);
    cpu.w32(line + 28, 2); // Channels.
    cpu.w32(line + 32, 0); // Connections.
    cpu.w32(line + 36, 1); // Controls.
    0
}

fn mixer_line_controls(cpu: &mut Cpu) -> u32 {
    const CONTROL_SIZE: u32 = 0x94;
    let (controls, flags) = (cpu.arg(1), cpu.arg(2));
    let wanted = cpu.r32(controls + 8);
    if flags & 0xf != GETLINECONTROLSF_ONEBYTYPE || cpu.r32(controls + 4) != CD_LINE || wanted != CONTROLTYPE_VOLUME {
        return MIXERR_INVALCONTROL;
    }
    if cpu.r32(controls + 16) < CONTROL_SIZE {
        return MMSYSERR_INVALPARAM;
    }
    let control = cpu.r32(controls + 20);
    for offset in (0..CONTROL_SIZE).step_by(4) {
        cpu.w32(control + offset, 0);
    }
    cpu.w32(control, CONTROL_SIZE);
    cpu.w32(control + 4, CD_VOLUME);
    cpu.w32(control + 8, CONTROLTYPE_VOLUME);
    for (offset, text) in [(20u32, &b"CD Volume"[..]), (36, &b"CD Audio Volume"[..])] {
        for (index, byte) in text.iter().enumerate() {
            cpu.w8(control + offset + index as u32, *byte);
        }
    }
    cpu.w32(control + 104, MIXER_MAXIMUM); // Bounds: 0 to the maximum.
    cpu.w32(control + 124, MIXER_MAXIMUM); // Steps.
    0
}

/// Reads or writes the CD volume, the same for every channel asked for.
fn mixer_control_details(cpu: &mut Cpu, set: bool) -> u32 {
    let details = cpu.arg(1);
    if cpu.r32(details + 4) != CD_VOLUME {
        return MIXERR_INVALCONTROL;
    }
    let (channels, values) = (cpu.r32(details + 8).max(1), cpu.r32(details + 20));
    if set {
        let volume = cpu.r32(values).min(MIXER_MAXIMUM);
        cpu.host.audio.music_volume = volume;
        println!("  music volume {volume}");
    } else {
        let volume = cpu.host.audio.music_volume;
        for channel in 0..channels {
            cpu.w32(values + channel * 4, volume);
        }
    }
    0
}

pub fn find_mci(name: &str) -> Option<GuestFn> {
    table! { name;
        "mciSendCommandA" 4 |cpu| { send_command(cpu) }
        "mixerGetNumDevs" 0 |_cpu| { 1 }
        "mixerOpen" 5 |cpu| {
            let (out, device) = (cpu.arg(0), cpu.arg(1));
            if device != 0 { MMSYSERR_INVALPARAM } else { cpu.w32(out, MIXER_HANDLE); 0 }
        }
        "mixerClose" 1 |_cpu| { 0 }
        "mixerGetLineInfoA" 3 |cpu| { mixer_line_info(cpu) }
        "mixerGetLineControlsA" 3 |cpu| { mixer_line_controls(cpu) }
        "mixerGetControlDetailsA" 3 |cpu| { mixer_control_details(cpu, false) }
        "mixerSetControlDetails" 3 |cpu| { mixer_control_details(cpu, true) }
    }
}

#[cfg(test)]
mod tests {
    use super::{duplicate_buffer, feed, frames_due, music_gain, sound_flags, spread, Audio, Buffer, SoundRows, CUSHION, MAX_MIX_SECONDS, MIX_RATE, MOST_QUEUED};
    use crate::cpu::test_cpu;
    use std::time::{Duration, Instant};

    #[test]
    fn the_launchers_rows_set_the_engines_sound_flags() {
        let rows = |three_d, eax| SoundRows { three_d, eax };
        // A block saved with only EAX (the user's, 0x4): 3D buffers come on.
        assert_eq!(sound_flags(0x4, rows(true, true)), 0x5);
        // The preset's 7 loses A3D, which the engine can't have here.
        assert_eq!(sound_flags(0x7, rows(true, true)), 0x5);
        assert_eq!(sound_flags(0x7, rows(true, false)), 0x1);
        // The engine's own no-sound bit is always cleared: no row sets it any more.
        assert_eq!(sound_flags(0xd, rows(true, true)) & 0x8, 0);
        assert_eq!(sound_flags(0x8, rows(false, false)) & 0x8, 0);
        // 3D off: the 3D bits stay as saved.
        assert_eq!(sound_flags(0x5, rows(false, false)), 0x5);
    }

    #[test]
    fn the_mix_stays_in_the_front_pair_of_six_channels_and_the_renderer_fills_the_rest() {
        // Two frames of the runtime's stereo mix, and of a 5.1 render with a
        // sound in the centre and one behind on the right.
        let mix = [0.5, -0.5, 0.25, 0.0];
        let around = [0.0, 0.0, 0.1, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.3];
        assert_eq!(spread(&mix, &around, 6), [0.5, -0.5, 0.1, 0.0, 0.0, 0.0, 0.25, 0.0, 0.0, 0.0, 0.0, 0.3]);
        // Without a render, the rear and the centre are silent.
        assert_eq!(spread(&mix, &[], 6), [0.5, -0.5, 0.0, 0.0, 0.0, 0.0, 0.25, 0.0, 0.0, 0.0, 0.0, 0.0]);
    }

    #[test]
    fn frequent_rounds_make_all_the_sound_that_is_due() {
        let start = Instant::now();
        let (mut last, mut made) = (start, 0);
        // Ten seconds of rounds 1.23 ms apart.
        for round in 1..=8130u64 {
            let (frames, reached) = frames_due(last, start + Duration::from_micros(round * 1230));
            made += frames;
            last = reached;
        }
        let due = (8130.0 * 0.00123 * MIX_RATE) as usize;
        assert!(made <= due && due - made <= 1, "{made} of {due}");
    }

    #[test]
    fn a_long_stall_makes_only_its_last_part() {
        let start = Instant::now();
        let now = start + Duration::from_secs(3);
        assert_eq!(frames_due(start, now), ((MAX_MIX_SECONDS * MIX_RATE) as usize, now));
    }

    /// A second of 22,050 Hz stereo (88,200 bytes), and how long the last round is ago.
    fn a_second_of_sound(cpu: &mut crate::cpu::Cpu, playing: bool, stall: Duration) -> u32 {
        let (buffer, data) = (cpu.allocate(8), cpu.allocate(88_200));
        let made = Buffer { data, size: 88_200, channels: 2, bits: 16, frequency: 22_050.0, native_rate: 22_050.0, playing, looping: true, references: 1, ..Buffer::default() };
        cpu.host.audio.buffers.insert(buffer, made);
        cpu.host.audio.last_mix = Instant::now().checked_sub(stall).unwrap();
        buffer
    }

    #[test]
    fn a_sound_played_after_a_stall_keeps_its_beginning() {
        let mut cpu = crate::cpu::test_cpu();
        let buffer = a_second_of_sound(&mut cpu, false, Duration::from_secs(1));
        super::play(&mut cpu, buffer, super::PLAY_LOOPING);
        super::pump(&mut cpu);
        let position = cpu.host.audio.buffers[&buffer].position;
        // Made with the stall's quarter second, it was 22,050 bytes on at once.
        assert!(position < 4_410.0, "the sound ran {position} bytes ahead at once");
    }

    #[test]
    fn a_sound_stopped_after_a_stall_has_played_up_to_the_stop() {
        let mut cpu = crate::cpu::test_cpu();
        let buffer = a_second_of_sound(&mut cpu, true, Duration::from_millis(100));
        super::stop(&mut cpu, buffer);
        let sound = cpu.host.audio.buffers[&buffer];
        assert!(!sound.playing);
        // The hundred milliseconds before the stop are 8,820 bytes.
        assert!(sound.position > 8_000.0 && sound.position < 14_000.0, "{}", sound.position);
    }

    #[test]
    fn a_sound_moved_after_a_stall_goes_on_from_its_new_place() {
        let mut cpu = crate::cpu::test_cpu();
        let buffer = a_second_of_sound(&mut cpu, true, Duration::from_secs(1));
        super::move_to(&mut cpu, buffer, 44_100);
        super::pump(&mut cpu);
        let position = cpu.host.audio.buffers[&buffer].position;
        assert!((44_100.0..48_510.0).contains(&position), "{position}");
    }

    #[test]
    fn a_sound_started_right_after_a_round_makes_no_tiny_round() {
        let last = Instant::now();
        assert!(!super::behind(last, last));
        assert!(!super::behind(last, last + Duration::from_millis(9)));
        assert!(super::behind(last, last + Duration::from_millis(10)));
        assert!(super::behind(last, last + Duration::from_secs(1)));
    }

    #[test]
    fn the_play_position_is_a_whole_frame_inside_the_buffer() {
        let at = |position, channels, bits| super::reported_position(&Buffer { size: 66_150, channels, bits, position, ..Buffer::default() });
        // 22,050 Hz sound mixed at 44,100 Hz stops half a frame on, every other round.
        assert_eq!(at(18_327.0, 1, 16), 18_326);
        assert_eq!(at(18_326.0, 1, 16), 18_326);
        assert_eq!(at(52_630.0, 2, 16), 52_628);
        assert_eq!(at(101.5, 1, 8), 101);
        // The end is the start again.
        assert_eq!(at(66_150.0, 1, 16), 0);
        assert_eq!(super::reported_position(&Buffer::default()), 0);
    }

    #[test]
    fn a_dry_device_gets_a_reserve_and_a_full_one_no_more() {
        assert_eq!(feed(0, 44), (CUSHION, 0));
        assert_eq!(feed(1000, 44), (0, 0));
        assert_eq!(feed(MOST_QUEUED, 44), (0, 44));
        // After a stall, only the end of what is new follows the reserve.
        assert_eq!(feed(0, 11_025), (CUSHION, 11_025 - CUSHION));
    }

    #[test]
    fn master_volume_is_on_every_buffer() {
        let mut audio = Audio::default();
        audio.buffers.insert(8, Buffer { volume: -2000.0, ..Buffer::default() });
        assert!((audio.volumes_of(8).0 - 0.1).abs() < 1e-6);
        audio.master = super::amplitude(-600.0);
        assert!((audio.volumes_of(8).1 - 0.501).abs() < 1e-3);
        audio.master = super::amplitude(recomp_host::sound::SILENT);
        assert_eq!(audio.volumes_of(8).1, 0.0);
    }

    #[test]
    fn a_duplicate_shares_the_samples_and_plays_on_its_own() {
        let mut cpu = test_cpu();
        let source = 0x9000;
        let playing = Buffer { data: 0x20000, size: 4410, channels: 1, bits: 16, frequency: 22_050.0, volume: -300.0, pan: 400.0, playing: true, looping: true, position: 800.0, ..Buffer::default() };
        cpu.host.audio.buffers.insert(source, playing);
        // DuplicateSoundBuffer(this, source, &out), as the engine starts a sound that is still playing.
        cpu.esp = 0x8000;
        for (index, value) in [0x8888, source, 0x7000].into_iter().enumerate() {
            cpu.w32(0x8004 + index as u32 * 4, value);
        }
        assert_eq!(duplicate_buffer(&mut cpu), 0);
        let copy = cpu.r32(0x7000);
        assert_ne!(copy, 0);
        assert_ne!(copy, source);
        let (copy_buffer, original) = (cpu.host.audio.buffers[&copy], cpu.host.audio.buffers[&source]);
        assert_eq!((copy_buffer.data, copy_buffer.size, copy_buffer.frequency), (0x20000, 4410, 22_050.0));
        assert_eq!((copy_buffer.channels, copy_buffer.bits), (1, 16));
        // It starts silent at the beginning, and starting it leaves the first one alone.
        assert!(!copy_buffer.playing && copy_buffer.position == 0.0);
        assert!(original.playing && original.position == 800.0);
    }

    #[test]
    fn set_frequency_zero_goes_back_to_the_rate_the_sound_was_made_for() {
        let mut buffer = Buffer { frequency: 22_050.0, native_rate: 22_050.0, ..Buffer::default() };
        super::set_frequency(&mut buffer, 30_000);
        assert_eq!(buffer.frequency, 30_000.0);
        super::set_frequency(&mut buffer, 0);
        assert_eq!(buffer.frequency, 22_050.0);
    }

    #[test]
    fn a_low_rate_sound_has_no_mirror_tone_near_its_rate() {
        // A 200 Hz hum made for 11025 Hz, as Drakan's cave ambience: held samples
        // put a copy at 10825 Hz only 35 dB down, a whine the user heard. The
        // shared measurement every runtime's mixer test uses.
        use recomp_host::sound::measure;
        let mut cpu = test_cpu();
        let tone = measure::tone(200.0, 11_025.0);
        let frames = tone.len() as u32;
        let data = cpu.allocate(frames * 2);
        for (frame, value) in tone.iter().enumerate() {
            cpu.w16(data + frame as u32 * 2, *value as u16);
        }
        let mut buffer = Buffer { data, size: frames * 2, channels: 1, bits: 16, frequency: 11_025.0, native_rate: 11_025.0, playing: true, looping: true, ..Buffer::default() };
        let mut mix = vec![0f32; 44_100 * 2];
        let mut peak = 0f32;
        super::mix_buffer(&cpu, &mut buffer, &mut mix, &mut peak);
        let left: Vec<f32> = mix.iter().step_by(2).copied().collect();
        let below = measure::mirror_below(&left, 200.0, 11_025.0, MIX_RATE);
        assert!(below < -55.0, "the mirror tone is only {below:.1} dB below the hum");
        // In between frames the sound is the straight line between them.
        let mut ramp = Buffer { data, size: 4, channels: 1, bits: 16, frequency: 22_050.0, playing: true, ..Buffer::default() };
        cpu.w16(data, 0);
        cpu.w16(data + 2, 16384);
        let mut short = vec![0f32; 4];
        super::mix_buffer(&cpu, &mut ramp, &mut short, &mut peak);
        assert_eq!(short, [0.0, 0.0, 0.25, 0.25]);
    }

    /// A buffer on the game's heap with its samples, as `CreateSoundBuffer` makes one.
    fn made(cpu: &mut crate::cpu::Cpu, data: u32) -> u32 {
        let object = cpu.allocate(8);
        cpu.host.audio.buffers.insert(object, Buffer { data, size: 100, references: 1, ..Buffer::default() });
        object
    }

    #[test]
    fn a_buffer_and_its_samples_are_freed_at_its_last_release() {
        let mut cpu = test_cpu();
        let data = cpu.allocate(100);
        let buffer = made(&mut cpu, data);
        assert_eq!(super::add_ref_buffer(&mut cpu.host.audio, buffer), 2);
        assert_eq!(super::release_buffer(&mut cpu, buffer), 1);
        assert!(cpu.host.audio.buffers.contains_key(&buffer));
        assert_eq!(super::release_buffer(&mut cpu, buffer), 0);
        assert!(cpu.host.audio.buffers.is_empty());
        assert!(cpu.host.quarantine.contains(&data) && cpu.host.quarantine.contains(&buffer));
        // A late call finds nothing and frees nothing twice.
        assert_eq!(super::release_buffer(&mut cpu, buffer), 0);
        assert_eq!(cpu.host.audio.freed, 1);
    }

    #[test]
    fn a_duplicate_keeps_the_samples_it_shares() {
        let mut cpu = test_cpu();
        let data = cpu.allocate(100);
        let (first, copy) = (made(&mut cpu, data), made(&mut cpu, data));
        super::release_buffer(&mut cpu, first);
        assert!(!cpu.host.quarantine.contains(&data), "the duplicate still plays them");
        super::release_buffer(&mut cpu, copy);
        assert!(cpu.host.quarantine.contains(&data));
    }

    #[test]
    fn a_buffers_interfaces_are_freed_with_it() {
        let mut cpu = test_cpu();
        let data = cpu.allocate(100);
        let buffer = made(&mut cpu, data);
        let three_d = cpu.allocate(8);
        super::keep_interface(&mut cpu.host.audio, buffer, three_d);
        // QueryInterface for it took a reference; its Release gives it back.
        super::add_ref_buffer(&mut cpu.host.audio, buffer);
        super::release_buffer(&mut cpu, buffer);
        assert!(!cpu.host.quarantine.contains(&three_d));
        super::release_buffer(&mut cpu, buffer);
        assert!(cpu.host.quarantine.contains(&three_d));
        assert!(cpu.host.audio.interfaces.is_empty());
    }

    #[test]
    fn duplicating_a_buffer_that_does_not_exist_is_refused() {
        let mut cpu = test_cpu();
        cpu.esp = 0x8000;
        for (index, value) in [0x8888, 0x1234, 0x7000].into_iter().enumerate() {
            cpu.w32(0x8004 + index as u32 * 4, value);
        }
        assert_eq!(duplicate_buffer(&mut cpu), 0x8007_0057);
    }

    #[test]
    fn mixer_volume_scales_music_in_proportion() {
        assert_eq!(music_gain(0), 0.0);
        assert_eq!(music_gain(0xffff), 1.0);
        assert_eq!(music_gain(0x1_0000), 1.0);
        assert!((music_gain(25000) - 0.381).abs() < 0.001);
    }
}
