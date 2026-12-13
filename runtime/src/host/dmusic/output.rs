//! The music's own thread and sound stream.
//!
//! The sound effects are mixed when the game looks for messages, which it
//! doesn't while it loads or draws a long frame. The synthesizer runs on a
//! thread of its own, as DirectMusic's does, so music goes on through those
//! and costs the game's thread nothing. Without a sound device it renders by
//! the clock, so that checks can measure and record it.

use super::player::{Play, Player};
use super::segment::Segment;
use crate::sys;
use std::ffi::{c_int, c_void};
use std::io::{Seek, SeekFrom, Write};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};

/// What's sent to the device: twice the synthesizer's rate, as the effects are.
pub const OUTPUT_RATE: u32 = 44_100;
/// Frames of the synthesizer in one block: 10 ms.
const BLOCK: usize = 220;
/// How much is kept queued at the device: 0.1 s.
const QUEUED_BYTES: c_int = (OUTPUT_RATE / 10 * 8) as c_int;
const NAP: Duration = Duration::from_millis(5);
/// With no device, how much time is caught up on after a stall.
const CATCH_UP: Duration = Duration::from_secs(2);
const PLAYBACK_DEVICE: u32 = 0xffff_ffff;
const INIT_AUDIO: u32 = 0x10;
const FORMAT_F32: c_int = 0x8120;
/// The loudest that's sent.
const LIMIT: f32 = 0.98;
/// How much of the way back to full level the limiter goes in a block: about
/// 0.3 s to recover.
const RECOVERY: f32 = 1.0 / 30.0;

/// Turns loud music down instead of clipping it. With Music Volume near its
/// top, Drakan's pieces reach several times full scale, where the original
/// synthesizer's 16 bits clipped. It holds a block back, so that it's down
/// before a peak arrives, and at the default volume it does nothing.
struct Limiter {
    held: Vec<f32>,
    level: f32,
}

impl Limiter {
    fn new(samples: usize) -> Limiter {
        Limiter { held: vec![0.0; samples], level: 1.0 }
    }

    fn most(block: &[f32]) -> f32 {
        let peak = block.iter().fold(0f32, |most, value| most.max(value.abs()));
        if peak > LIMIT { LIMIT / peak } else { 1.0 }
    }

    /// Swaps `block`, interleaved stereo, for the one before it, levelled.
    fn process(&mut self, block: &mut [f32]) {
        let next = Limiter::most(block);
        block.swap_with_slice(&mut self.held);
        let from = self.level;
        // Both ends are safe for this block, so every level between them is.
        let to = (from + (1.0 - from) * RECOVERY).min(Limiter::most(block)).min(next);
        let frames = (block.len() / 2) as f32;
        for (frame, pair) in block.chunks_exact_mut(2).enumerate() {
            let level = from + (to - from) * (frame + 1) as f32 / frames;
            pair.iter_mut().for_each(|value| *value *= level);
        }
        self.level = to;
    }
}

type Pointer = *mut c_void;

/// The game's two volumes of the music, as factors. They act at different
/// places: Music Volume before the limiter, Master Volume after it, as the
/// primary buffer's is on what's already mixed. Before it, the limiter would
/// turn loud music back up as Master Volume went down.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Volume {
    pub music: f32,
    pub master: f32,
}

impl Volume {
    const FULL: Volume = Volume { music: 1.0, master: 1.0 };

    pub fn whole(self) -> f32 {
        self.music * self.master
    }
}

/// What the checks measure, since they last asked.
#[derive(Clone, Copy, Default, Debug)]
pub struct Meter {
    pub frames: u64,
    pub peak: f32,
    pub squares: f64,
    /// Samples sent at full scale, which there should be none of.
    pub clipped: u64,
    /// The most the limiter took off, in decibels.
    pub limited: f32,
    /// Time spent synthesizing.
    pub busy: Duration,
}

impl Meter {
    pub fn rms(&self) -> f64 {
        if self.frames == 0 { 0.0 } else { (self.squares / (self.frames * 2) as f64).sqrt() }
    }
}

struct Mix {
    player: Player,
    /// What the game's volumes ask for, and where the ramps to them are.
    volume: Volume,
    reached: Volume,
    /// The last frame, for doubling the rate.
    previous: [f32; 2],
    limiter: Limiter,
    meter: Meter,
}

impl Mix {
    fn new() -> Mix {
        Mix { player: Player::new(), volume: Volume::FULL, reached: Volume::FULL, previous: [0.0; 2], limiter: Limiter::new(BLOCK * 4), meter: Meter::default() }
    }

    /// Renders `synth` and turns it into `out`, at twice the rate and at the game's volume.
    fn render(&mut self, synth: &mut [f32], out: &mut [f32]) {
        let started = Instant::now();
        self.player.render(synth);
        let frames = (out.len() / 2) as f32;
        let change = (self.volume.music - self.reached.music) / frames;
        for (pair, made) in out.chunks_exact_mut(4).zip(synth.chunks_exact(2)) {
            for side in 0..2 {
                let values = [(self.previous[side] + made[side]) * 0.5 * (self.reached.music + change), made[side] * (self.reached.music + change * 2.0)];
                for (index, value) in values.into_iter().enumerate() {
                    pair[index * 2 + side] = value;
                }
                self.previous[side] = made[side];
            }
            self.reached.music += change * 2.0;
        }
        self.limiter.process(out);
        let (from, to) = (self.reached.master, self.volume.master);
        for (frame, pair) in out.chunks_exact_mut(2).enumerate() {
            let level = from + (to - from) * (frame + 1) as f32 / frames;
            pair.iter_mut().for_each(|value| *value *= level);
        }
        self.reached = self.volume;
        for value in out.iter_mut() {
            let size = value.abs();
            self.meter.peak = self.meter.peak.max(size);
            self.meter.squares += (*value * *value) as f64;
            self.meter.clipped += u64::from(size >= 1.0);
            *value = value.clamp(-1.0, 1.0);
        }
        self.meter.limited = self.meter.limited.min(20.0 * self.limiter.level.max(1e-6).log10());
        self.meter.frames += out.len() as u64 / 2;
        self.meter.busy += started.elapsed();
    }
}

/// A 16-bit WAV file whose header is kept true, so that it's whole when a
/// script's `quit` ends the program. Stereo at `OUTPUT_RATE`; the sound mix
/// (`audio.rs`, script step `sound-record`) uses it too.
pub(crate) struct Recording {
    file: std::fs::File,
    bytes: u32,
}

impl Recording {
    pub(crate) fn create(path: &std::path::Path) -> std::io::Result<Recording> {
        let mut recording = Recording { file: std::fs::File::create(path)?, bytes: 0 };
        recording.file.write_all(&wav_header(0))?;
        Ok(recording)
    }

    pub(crate) fn add(&mut self, samples: &[f32]) -> std::io::Result<()> {
        let bytes: Vec<u8> = samples.iter().flat_map(|&value| ((value * 32767.0) as i16).to_le_bytes()).collect();
        self.file.seek(SeekFrom::End(0))?;
        self.file.write_all(&bytes)?;
        self.bytes = self.bytes.saturating_add(bytes.len() as u32);
        self.file.seek(SeekFrom::Start(0))?;
        self.file.write_all(&wav_header(self.bytes))
    }
}

fn wav_header(bytes: u32) -> Vec<u8> {
    let mut header = b"RIFF".to_vec();
    header.extend(bytes.saturating_add(36).to_le_bytes());
    header.extend(b"WAVEfmt ");
    header.extend(16u32.to_le_bytes());
    header.extend([1, 0, 2, 0]);
    header.extend(OUTPUT_RATE.to_le_bytes());
    header.extend((OUTPUT_RATE * 4).to_le_bytes());
    header.extend([4, 0, 16, 0]);
    header.extend(b"data");
    header.extend(bytes.to_le_bytes());
    header
}

struct Device {
    stream: Pointer,
    queued: unsafe extern "C" fn(Pointer) -> c_int,
    put: unsafe extern "C" fn(Pointer, *const c_void, c_int) -> bool,
    /// The channels of the stream: 2, or more when the game's own sound goes
    /// out in surround. The music stays in the front pair; it has to ask for
    /// the same channels, since the sound device keeps the format of the stream
    /// that opens it first and converts the others to it.
    channels: usize,
}

// SDL's audio streams may be used from any thread, and only the music's does.
unsafe impl Send for Device {}

impl Device {
    fn open(channels: usize) -> Option<Device> {
        if std::env::var_os("RECOMP_HEADLESS").is_some() {
            return None;
        }
        // SAFETY: the functions are SDL3's, with its declarations' types, and
        // each is checked to be there first.
        unsafe {
            let library = sys::open_sdl();
            if library.is_null() {
                return None;
            }
            let names =
                ["SDL_InitSubSystem", "SDL_OpenAudioDeviceStream", "SDL_ResumeAudioStreamDevice", "SDL_GetAudioStreamQueued", "SDL_PutAudioStreamData"];
            let found = names.map(|name| sys::symbol(library, name));
            if found.iter().any(|function| function.is_null()) {
                return None;
            }
            let init: unsafe extern "C" fn(u32) -> bool = std::mem::transmute(found[0]);
            if !init(INIT_AUDIO) {
                return None;
            }
            let open: unsafe extern "C" fn(u32, *const [c_int; 3], Pointer, Pointer) -> Pointer = std::mem::transmute(found[1]);
            let resume: unsafe extern "C" fn(Pointer) -> bool = std::mem::transmute(found[2]);
            let spec = [FORMAT_F32, channels as c_int, OUTPUT_RATE as c_int];
            let stream = open(PLAYBACK_DEVICE, &spec, std::ptr::null_mut(), std::ptr::null_mut());
            if stream.is_null() || !resume(stream) {
                return None;
            }
            Some(Device { stream, queued: std::mem::transmute(found[3]), put: std::mem::transmute(found[4]), channels })
        }
    }

    /// Whether it's time for another block, or `None` once the stream has failed.
    fn hungry(&self) -> Option<bool> {
        // SAFETY: the stream was opened by `open` and is never destroyed.
        let queued = unsafe { (self.queued)(self.stream) };
        // The limit counts the bytes of stereo frames: more channels, fewer frames.
        let stereo = (queued as i64 * 2 / self.channels as i64) as c_int;
        (queued >= 0).then_some(stereo < QUEUED_BYTES)
    }

    /// Sends stereo `samples`, as the front pair of the stream's channels.
    fn send(&self, samples: &[f32]) -> bool {
        let wide;
        let samples = if self.channels == 2 {
            samples
        } else {
            let mut spread = vec![0f32; samples.len() / 2 * self.channels];
            for (frame, pair) in spread.chunks_exact_mut(self.channels).zip(samples.chunks_exact(2)) {
                frame[..2].copy_from_slice(pair);
            }
            wide = spread;
            &wide
        };
        // SAFETY: SDL copies that many bytes before it returns.
        unsafe { (self.put)(self.stream, samples.as_ptr() as *const c_void, std::mem::size_of_val(samples) as c_int) }
    }
}

struct Shared {
    mix: Mutex<Mix>,
    recording: Mutex<Option<Recording>>,
}

/// A lock that a panic on the other thread doesn't take the game down with.
fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

pub struct Output {
    shared: Arc<Shared>,
}

impl Output {
    /// Opens the device and starts the thread, which lasts as long as the program.
    pub fn start(channels: usize) -> Output {
        let shared = Arc::new(Shared { mix: Mutex::new(Mix::new()), recording: Mutex::new(None) });
        let device = Device::open(channels);
        println!("music: {}", if device.is_some() { "playing on the sound device" } else { "no sound device, rendering by the clock" });
        let for_thread = Arc::downgrade(&shared);
        let spawned = std::thread::Builder::new().name("music".to_string()).spawn(move || run(for_thread, device));
        if let Err(error) = spawned {
            println!("music: no thread to play it on: {error}");
        }
        Output { shared }
    }

    pub fn play(&self, play: Play, volume: Volume) {
        let mut mix = lock(&self.shared.mix);
        // The game sets a fade's first volume just after it starts the piece.
        mix.volume = volume;
        mix.player.play(play);
    }

    pub fn stop(&self) {
        lock(&self.shared.mix).player.stop();
    }

    pub fn stop_all(&self) {
        lock(&self.shared.mix).player.stop_all();
    }

    pub fn set_volume(&self, volume: Volume) {
        lock(&self.shared.mix).volume = volume;
    }

    pub fn playing(&self) -> Option<Arc<Segment>> {
        lock(&self.shared.mix).player.playing().cloned()
    }

    /// What was rendered since the last time this was asked, and the loops so far.
    pub fn take_meter(&self) -> (Meter, u32, f32) {
        let mut mix = lock(&self.shared.mix);
        (std::mem::take(&mut mix.meter), mix.player.loops, mix.volume.whole())
    }

    pub fn loops(&self) -> u32 {
        lock(&self.shared.mix).player.loops
    }

    pub fn record(&self, path: &std::path::Path) -> std::io::Result<()> {
        *lock(&self.shared.recording) = Some(Recording::create(path)?);
        Ok(())
    }
}

fn run(shared: std::sync::Weak<Shared>, mut device: Option<Device>) {
    let mut synth = [0f32; BLOCK * 2];
    let mut out = [0f32; BLOCK * 4];
    let block_time = Duration::from_secs_f64(BLOCK as f64 / super::synth::RATE);
    let mut due = Instant::now();
    while let Some(shared) = shared.upgrade() {
        loop {
            let wanted = match device.as_ref().map(Device::hungry) {
                Some(Some(hungry)) => hungry,
                Some(None) => {
                    println!("music: the sound stream failed, rendering by the clock");
                    device = None;
                    due = Instant::now();
                    false
                }
                None => {
                    let now = Instant::now();
                    if now > due + CATCH_UP {
                        due = now;
                    }
                    now >= due
                }
            };
            if !wanted {
                break;
            }
            lock(&shared.mix).render(&mut synth, &mut out);
            due += block_time;
            if device.as_ref().is_some_and(|device| !device.send(&out)) {
                println!("music: the sound stream took no data, rendering by the clock");
                device = None;
                due = Instant::now();
            }
            let mut recording = lock(&shared.recording);
            if let Some(Err(error)) = recording.as_mut().map(|recording| recording.add(&out)) {
                println!("music: recording stopped: {error}");
                *recording = None;
            }
        }
        drop(shared);
        std::thread::sleep(NAP);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_volume_change_is_a_ramp_and_is_measured() {
        let mut mix = Mix::new();
        mix.volume.music = 0.5;
        let (mut synth, mut out) = ([0f32; BLOCK * 2], [0f32; BLOCK * 4]);
        mix.render(&mut synth, &mut out);
        assert_eq!(mix.reached.music, 0.5);
        assert_eq!((mix.meter.frames, mix.meter.peak, mix.meter.clipped), (BLOCK as u64 * 2, 0.0, 0));
        assert!(out.iter().all(|&value| value == 0.0));
    }

    #[test]
    fn the_limiter_is_down_before_a_peak_and_never_clips() {
        let mut limiter = Limiter::new(BLOCK * 4);
        let mut first = vec![0.5f32; BLOCK * 4];
        limiter.process(&mut first);
        assert!(first.iter().all(|&value| value == 0.0), "a block is held back");
        // Quiet music passes untouched, a block late.
        let mut quiet = vec![0.25f32; BLOCK * 4];
        limiter.process(&mut quiet);
        assert!(quiet.iter().all(|&value| value == 0.5));
        for number in 0..200 {
            let mut block: Vec<f32> = (0..BLOCK * 4).map(|index| if (index + number * 17) % 301 == 0 { number as f32 / 20.0 } else { 0.3 }).collect();
            limiter.process(&mut block);
            assert!(block.iter().all(|value| value.abs() <= LIMIT + 1e-5), "block {number}");
        }
        for _ in 0..600 {
            limiter.process(&mut vec![0.1f32; BLOCK * 4]);
        }
        assert!(limiter.level > 0.999, "it didn't recover");
    }

    #[test]
    fn master_volume_turns_down_music_that_is_being_limited() {
        let loudest = |master: f32| {
            let mut mix = Mix::new();
            mix.volume.master = master;
            mix.reached.master = master;
            // The block that the limiter holds back, several times full scale.
            mix.limiter.held.fill(4.0);
            let (mut synth, mut out) = ([0f32; BLOCK * 2], [0f32; BLOCK * 4]);
            mix.render(&mut synth, &mut out);
            assert!(mix.limiter.level < 0.5, "it wasn't limited");
            mix.meter.peak
        };
        let full = loudest(1.0);
        assert!(full > 0.9);
        assert!((loudest(0.5) - full / 2.0).abs() < 1e-4);
    }

    #[test]
    fn music_goes_out_in_the_front_pair_of_a_surround_stream() {
        use std::sync::Mutex as Sink;
        static SENT: Sink<Vec<f32>> = Sink::new(Vec::new());
        unsafe extern "C" fn queued(_stream: Pointer) -> c_int {
            0
        }
        unsafe extern "C" fn put(_stream: Pointer, data: *const c_void, bytes: c_int) -> bool {
            // SAFETY: the sender passes `bytes` of f32 samples.
            let samples = unsafe { std::slice::from_raw_parts(data as *const f32, bytes as usize / 4) };
            *SENT.lock().unwrap() = samples.to_vec();
            true
        }
        let device = Device { stream: std::ptr::null_mut(), queued, put, channels: 6 };
        assert!(device.send(&[0.5, -0.5, 0.25, 0.0]));
        assert_eq!(*SENT.lock().unwrap(), [0.5, -0.5, 0.0, 0.0, 0.0, 0.0, 0.25, 0.0, 0.0, 0.0, 0.0, 0.0]);
        // An empty queue is hungry; a full one is counted in stereo frames, so
        // that six channels keep the same time queued.
        assert_eq!(device.hungry(), Some(true));
    }

    #[test]
    fn a_device_s_queue_is_kept_full_without_the_game() {
        use std::sync::atomic::{AtomicI32, Ordering};
        unsafe extern "C" fn queued(stream: Pointer) -> c_int {
            // SAFETY: the test's stream is a leaked AtomicI32.
            unsafe { &*(stream as *const AtomicI32) }.load(Ordering::SeqCst)
        }
        unsafe extern "C" fn put(stream: Pointer, _data: *const c_void, bytes: c_int) -> bool {
            // SAFETY: as above.
            unsafe { &*(stream as *const AtomicI32) }.fetch_add(bytes, Ordering::SeqCst);
            true
        }
        let queue: &'static AtomicI32 = Box::leak(Box::new(AtomicI32::new(0)));
        let device = Device { stream: queue as *const AtomicI32 as Pointer, queued, put, channels: 2 };
        let shared = Arc::new(Shared { mix: Mutex::new(Mix::new()), recording: Mutex::new(None) });
        let weak = Arc::downgrade(&shared);
        let thread = std::thread::spawn(move || run(weak, Some(device)));
        let block = (BLOCK * 4 * 4) as c_int;
        let full = || {
            for _ in 0..1000 {
                if queue.load(Ordering::SeqCst) >= QUEUED_BYTES {
                    return true;
                }
                std::thread::sleep(NAP);
            }
            false
        };
        assert!(full(), "never filled");
        std::thread::sleep(NAP * 4);
        assert!(queue.load(Ordering::SeqCst) < QUEUED_BYTES + block, "more than asked for");
        // The device plays all of it.
        queue.store(0, Ordering::SeqCst);
        assert!(full(), "not filled again");
        drop(shared);
        thread.join().unwrap();
    }

    #[test]
    fn a_wav_header_says_its_length() {
        let header = wav_header(1000);
        assert_eq!(header.len(), 44);
        assert_eq!(&header[..4], b"RIFF");
        assert_eq!(u32::from_le_bytes(header[4..8].try_into().unwrap()), 1036);
        assert_eq!(u32::from_le_bytes(header[24..28].try_into().unwrap()), OUTPUT_RATE);
        assert_eq!(u32::from_le_bytes(header[40..44].try_into().unwrap()), 1000);
    }
}
