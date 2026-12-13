//! OpenAL Soft, loaded at run time, as the runtimes load SDL3.

use crate::{matrix, Playback, Room, RATE};
use std::collections::HashMap;
use std::ffi::{c_char, c_void, CStr, CString};
use std::sync::OnceLock;

type Pointer = *mut c_void;
/// `ALBUFFERCALLBACKTYPESOFT`: fills a buffer, returns the bytes it filled.
type Pull = unsafe extern "C" fn(Pointer, Pointer, i32) -> i32;
type BufferCallback = unsafe extern "C" fn(u32, i32, i32, Pull, Pointer);

const ALC_FREQUENCY: i32 = 0x1007;
const ALC_FORMAT_CHANNELS_SOFT: i32 = 0x1990;
const ALC_FORMAT_TYPE_SOFT: i32 = 0x1991;
const ALC_HRTF_SOFT: i32 = 0x1992;
const ALC_STEREO_HRTF_SOFT: i32 = 0x19b2;
const ALC_OUTPUT_LIMITER_SOFT: i32 = 0x199a;
const ALC_OUTPUT_MODE_SOFT: i32 = 0x19ac;
const ALC_STEREO_BASIC_SOFT: i32 = 0x19ae;
const ALC_STEREO_SOFT: i32 = 0x1501;
const ALC_QUAD_SOFT: i32 = 0x1503;
const ALC_5POINT1_SOFT: i32 = 0x1504;
const ALC_FLOAT_SOFT: i32 = 0x1406;
const AL_NONE: i32 = 0;
const AL_TRUE: i32 = 1;
const AL_SOURCE_RELATIVE: i32 = 0x202;
const AL_POSITION: i32 = 0x1004;
const AL_LOOPING: i32 = 0x1007;
const AL_PITCH: i32 = 0x1003;
const AL_BUFFER: i32 = 0x1009;
const AL_FORMAT_MONO16: i32 = 0x1101;
const AL_FORMAT_STEREO_FLOAT32: i32 = 0x1_0011;
const AL_DIRECT_CHANNELS_SOFT: i32 = 0x1033;
const AL_REMIX_UNMATCHED_SOFT: i32 = 0x0002;
const AL_VERSION: i32 = 0xb002;
const AL_FORMAT_MONO_FLOAT32: i32 = 0x1_0010;
const AL_DIRECT_FILTER: i32 = 0x2_0005;
const AL_AUXILIARY_SEND_FILTER: i32 = 0x2_0006;
const AL_EFFECTSLOT_EFFECT: i32 = 0x0001;
const AL_EFFECTSLOT_AUXILIARY_SEND_AUTO: i32 = 0x0003;
const AL_EFFECT_TYPE: i32 = 0x8001;
const AL_EFFECT_NULL: i32 = 0x0000;
const AL_EFFECT_EAXREVERB: i32 = 0x8000;
const AL_FILTER_TYPE: i32 = 0x8001;
const AL_FILTER_LOWPASS: i32 = 0x0001;
const AL_LOWPASS_GAIN: i32 = 0x0001;
const AL_LOWPASS_GAINHF: i32 = 0x0002;
// The EAX reverb's parameters, `AL_EAXREVERB_*` in OpenAL Soft's efx.h.
const REVERB_DENSITY: i32 = 0x01;
const REVERB_DIFFUSION: i32 = 0x02;
const REVERB_GAIN: i32 = 0x03;
const REVERB_GAINHF: i32 = 0x04;
const REVERB_GAINLF: i32 = 0x05;
const REVERB_DECAY_TIME: i32 = 0x06;
const REVERB_DECAY_HFRATIO: i32 = 0x07;
const REVERB_DECAY_LFRATIO: i32 = 0x08;
const REVERB_REFLECTIONS_GAIN: i32 = 0x09;
const REVERB_REFLECTIONS_DELAY: i32 = 0x0a;
const REVERB_REFLECTIONS_PAN: i32 = 0x0b;
const REVERB_LATE_GAIN: i32 = 0x0c;
const REVERB_LATE_DELAY: i32 = 0x0d;
const REVERB_LATE_PAN: i32 = 0x0e;
const REVERB_ECHO_TIME: i32 = 0x0f;
const REVERB_ECHO_DEPTH: i32 = 0x10;
const REVERB_MODULATION_TIME: i32 = 0x11;
const REVERB_MODULATION_DEPTH: i32 = 0x12;
const REVERB_AIR_ABSORPTION_GAINHF: i32 = 0x13;
const REVERB_HFREFERENCE: i32 = 0x14;
const REVERB_LFREFERENCE: i32 = 0x15;
const REVERB_ROOM_ROLLOFF: i32 = 0x16;
const REVERB_DECAY_HFLIMIT: i32 = 0x17;

/// The speakers a renderer draws for.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Layout {
    /// Left, right.
    Stereo,
    /// Left and right of headphones, with OpenAL Soft's own HRTF, which places
    /// sounds around the listener.
    Headphones,
    /// Front left, front right, rear left, rear right.
    Quad,
    /// Left and right with the rear speakers' sound encoded in them
    /// (`matrix`).
    Matrix,
    /// Front left, front right, centre, subwoofer, surround left, surround
    /// right (5.1, in the order of Windows' and SDL's channels).
    Surround,
}

impl Layout {
    /// The channels of what's rendered.
    pub fn channels(self) -> usize {
        match self {
            Layout::Surround => 6,
            Layout::Quad => 4,
            Layout::Stereo | Layout::Headphones | Layout::Matrix => 2,
        }
    }

    /// The loopback format's channels, the output mode asked for, so that a
    /// player's `alsoft` configuration can't change it, and whether HRTF is.
    fn format(self) -> (i32, i32, i32) {
        match self {
            Layout::Stereo => (ALC_STEREO_SOFT, ALC_STEREO_BASIC_SOFT, 0),
            Layout::Headphones => (ALC_STEREO_SOFT, ALC_STEREO_HRTF_SOFT, 1),
            Layout::Quad | Layout::Matrix => (ALC_QUAD_SOFT, ALC_QUAD_SOFT, 0),
            Layout::Surround => (ALC_5POINT1_SOFT, ALC_5POINT1_SOFT, 0),
        }
    }
}

#[cfg(unix)]
mod library {
    use super::Pointer;
    use std::ffi::{c_char, c_int, CString};

    const RTLD_NOW: c_int = 2;
    /// Beside the program first, then wherever the system finds it, which in an
    /// AppImage is its own copy.
    #[cfg(target_os = "macos")]
    pub const NAMES: [&str; 2] = ["@executable_path/libopenal.1.dylib", "libopenal.1.dylib"];
    #[cfg(not(target_os = "macos"))]
    pub const NAMES: [&str; 2] = ["./libopenal.so.1", "libopenal.so.1"];

    extern "C" {
        fn dlopen(name: *const c_char, flags: c_int) -> Pointer;
        fn dlsym(library: Pointer, name: *const c_char) -> Pointer;
    }

    pub fn open(name: &str) -> Pointer {
        let name = CString::new(name).unwrap();
        unsafe { dlopen(name.as_ptr(), RTLD_NOW) }
    }

    pub fn symbol(library: Pointer, name: &str) -> Pointer {
        let name = CString::new(name).unwrap();
        unsafe { dlsym(library, name.as_ptr()) }
    }
}

#[cfg(windows)]
mod library {
    use super::Pointer;
    use std::ffi::{c_char, CString};

    /// The copy beside the program comes first in Windows' search.
    pub const NAMES: [&str; 1] = ["OpenAL32.dll"];

    extern "system" {
        fn LoadLibraryA(name: *const c_char) -> Pointer;
        fn GetProcAddress(module: Pointer, name: *const c_char) -> Pointer;
    }

    pub fn open(name: &str) -> Pointer {
        let name = CString::new(name).unwrap();
        unsafe { LoadLibraryA(name.as_ptr()) }
    }

    pub fn symbol(library: Pointer, name: &str) -> Pointer {
        let name = CString::new(name).unwrap();
        unsafe { GetProcAddress(library, name.as_ptr()) }
    }
}

macro_rules! functions {
    ($($field:ident = $name:literal: fn($($argument:ty),*) $(-> $result:ty)?;)*) => {
        struct Functions {
            $($field: unsafe extern "C" fn($($argument),*) $(-> $result)?,)*
        }

        impl Functions {
            fn find(handle: Pointer) -> Result<Functions, String> {
                Ok(Functions {
                    $($field: {
                        let at = library::symbol(handle, $name);
                        if at.is_null() {
                            return Err(format!("the OpenAL library has no {}", $name));
                        }
                        // SAFETY: the type is the one OpenAL's headers give this name.
                        unsafe { std::mem::transmute::<Pointer, unsafe extern "C" fn($($argument),*) $(-> $result)?>(at) }
                    },)*
                })
            }
        }
    };
}

functions! {
    get_proc_address = "alcGetProcAddress": fn(Pointer, *const c_char) -> Pointer;
    get_integers = "alcGetIntegerv": fn(Pointer, i32, i32, *mut i32);
    create_context = "alcCreateContext": fn(Pointer, *const i32) -> Pointer;
    make_current = "alcMakeContextCurrent": fn(Pointer) -> u8;
    destroy_context = "alcDestroyContext": fn(Pointer);
    close_device = "alcCloseDevice": fn(Pointer) -> u8;
    get_string = "alGetString": fn(i32) -> *const c_char;
    get_error = "alGetError": fn() -> i32;
    distance_model = "alDistanceModel": fn(i32);
    gen_sources = "alGenSources": fn(i32, *mut u32);
    delete_sources = "alDeleteSources": fn(i32, *const u32);
    gen_buffers = "alGenBuffers": fn(i32, *mut u32);
    delete_buffers = "alDeleteBuffers": fn(i32, *const u32);
    buffer_data = "alBufferData": fn(u32, i32, *const c_void, i32, i32);
    source_i = "alSourcei": fn(u32, i32, i32);
    source_3f = "alSource3f": fn(u32, i32, f32, f32, f32);
    source_f = "alSourcef": fn(u32, i32, f32);
    source_play = "alSourcePlay": fn(u32);
    source_stop = "alSourceStop": fn(u32);
    source_3i = "alSource3i": fn(u32, i32, i32, i32, i32);
    gen_effects = "alGenEffects": fn(i32, *mut u32);
    effect_i = "alEffecti": fn(u32, i32, i32);
    effect_f = "alEffectf": fn(u32, i32, f32);
    effect_fv = "alEffectfv": fn(u32, i32, *const f32);
    gen_filters = "alGenFilters": fn(i32, *mut u32);
    filter_i = "alFilteri": fn(u32, i32, i32);
    filter_f = "alFilterf": fn(u32, i32, f32);
    gen_slots = "alGenAuxiliaryEffectSlots": fn(i32, *mut u32);
    slot_i = "alAuxiliaryEffectSloti": fn(u32, i32, i32);
}

struct OpenAl {
    functions: Functions,
    open_loopback: unsafe extern "C" fn(*const c_char) -> Pointer,
    render: unsafe extern "C" fn(Pointer, Pointer, i32),
    buffer_callback: BufferCallback,
}

/// The library, loaded once and kept.
fn openal() -> Result<&'static OpenAl, String> {
    static LOADED: OnceLock<Result<OpenAl, String>> = OnceLock::new();
    LOADED
        .get_or_init(|| {
            let handle = library::NAMES.iter().map(|name| library::open(name)).find(|handle| !handle.is_null());
            let Some(handle) = handle else {
                return Err(format!("{} couldn't be loaded", library::NAMES[library::NAMES.len() - 1]));
            };
            let functions = Functions::find(handle)?;
            // The loopback functions are OpenAL Soft's own: another OpenAL
            // library, such as an old Windows driver's, doesn't have them.
            let extension = |name: &str| {
                let text = CString::new(name).unwrap();
                let at = unsafe { (functions.get_proc_address)(std::ptr::null_mut(), text.as_ptr()) };
                if at.is_null() { Err(format!("the OpenAL library isn't OpenAL Soft: no {name}")) } else { Ok(at) }
            };
            let open_loopback = extension("alcLoopbackOpenDeviceSOFT")?;
            let render = extension("alcRenderSamplesSOFT")?;
            let buffer_callback = extension("alBufferCallbackSOFT")?;
            // SAFETY: the types are the ones OpenAL Soft's alext.h gives these names.
            unsafe {
                Ok(OpenAl {
                    open_loopback: std::mem::transmute::<Pointer, unsafe extern "C" fn(*const c_char) -> Pointer>(open_loopback),
                    render: std::mem::transmute::<Pointer, unsafe extern "C" fn(Pointer, Pointer, i32)>(render),
                    buffer_callback: std::mem::transmute::<Pointer, BufferCallback>(buffer_callback),
                    functions,
                })
            }
        })
        .as_ref()
        .map_err(String::clone)
}

/// A looping or single sound in a renderer.
#[derive(Clone, Copy)]
pub struct Sound {
    source: u32,
    buffer: u32,
}

/// A playback streamed into a renderer, resampled to the mix's rate.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Stream {
    source: u32,
}

/// Where a stream goes.
enum Way {
    /// Its left and right to the front left and right, as they are.
    Channels,
    /// As one channel, from a place round the listener.
    Placed([f32; 3]),
    /// As one channel into the room alone, with this level of its high
    /// frequencies.
    Room(f32),
}

/// What a stream owns. OpenAL holds the playback's address until the buffer is
/// deleted.
struct Feed {
    buffer: u32,
    playback: *mut Playback,
    /// The high frequencies' level into the room, for a stream that goes there.
    send_hf: Option<f32>,
}

/// The one room of a renderer: an effect slot with an EAX reverb, and the
/// filters of the streams that go into it.
#[derive(Clone, Copy)]
struct Reverb {
    slot: u32,
    effect: u32,
    /// Silences a stream's own way to the output.
    mute: u32,
    /// Set up for one stream at a time: a source takes a copy.
    send: u32,
}

/// OpenAL asks for a stream's next bytes while rendering, on the thread that
/// renders. After the sound's end the stream gets silence, until it's closed:
/// given fewer bytes than asked for, OpenAL Soft held the last sample on
/// instead (1.25.2).
unsafe extern "C" fn pull(playback: Pointer, data: Pointer, bytes: i32) -> i32 {
    const FRAME: usize = 2 * std::mem::size_of::<f32>();
    // SAFETY: `playback` is the stream's, which nothing else uses while
    // rendering; `data` holds `bytes` of the buffer's float frames.
    let (playback, out) = unsafe { (&mut *(playback as *mut Playback), std::slice::from_raw_parts_mut(data as *mut f32, bytes.max(0) as usize / FRAME * 2)) };
    let written = playback.fill(out);
    out[written * 2..].fill(0.0);
    (out.len() / 2 * FRAME) as i32
}

/// `pull` for a stream into the room, which is one channel.
unsafe extern "C" fn pull_mono(playback: Pointer, data: Pointer, bytes: i32) -> i32 {
    const FRAME: usize = std::mem::size_of::<f32>();
    // SAFETY: as in `pull`.
    let (playback, out) = unsafe { (&mut *(playback as *mut Playback), std::slice::from_raw_parts_mut(data as *mut f32, bytes.max(0) as usize / FRAME)) };
    let written = playback.fill_mono(out);
    out[written..].fill(0.0);
    (out.len() * FRAME) as i32
}

/// One listener at the origin, facing -z with +x to the right (OpenAL's
/// right-handed axes), drawn for a speaker layout. Distances change nothing:
/// the caller sets how loud a sound is. OpenAL's current context belongs to the
/// whole process, so a renderer stays on its thread.
pub struct Renderer {
    al: &'static OpenAl,
    device: Pointer,
    context: Pointer,
    layout: Layout,
    /// By source.
    streams: HashMap<u32, Feed>,
    /// Closed streams, each with the renders to wait before it can be freed.
    closed: Vec<(Feed, u8)>,
    /// Made when first asked for.
    reverb: Option<Reverb>,
    /// What `Layout::Matrix` renders before encoding it.
    quad: Vec<f32>,
}

const RENDERS_AFTER_CLOSE: u8 = 2;

impl Renderer {
    pub fn open(layout: Layout) -> Result<Renderer, String> {
        let al = openal()?;
        let device = unsafe { (al.open_loopback)(std::ptr::null()) };
        if device.is_null() {
            return Err("OpenAL Soft opened no loopback device".to_string());
        }
        let (channels, mode, hrtf) = layout.format();
        let attributes = [
            ALC_FORMAT_CHANNELS_SOFT, channels,
            ALC_FORMAT_TYPE_SOFT, ALC_FLOAT_SOFT,
            ALC_FREQUENCY, RATE as i32,
            ALC_HRTF_SOFT, hrtf,
            ALC_OUTPUT_MODE_SOFT, mode,
            // The runtime's mixer clips the sum: no limiter before it.
            ALC_OUTPUT_LIMITER_SOFT, 0,
            0,
        ];
        let context = unsafe { (al.functions.create_context)(device, attributes.as_ptr()) };
        if context.is_null() {
            unsafe { (al.functions.close_device)(device) };
            return Err(format!("OpenAL Soft can't render {layout:?}"));
        }
        let renderer = Renderer { al, device, context, layout, streams: HashMap::new(), closed: Vec::new(), reverb: None, quad: Vec::new() };
        renderer.current();
        unsafe { (al.functions.distance_model)(AL_NONE) };
        if layout == Layout::Headphones {
            // OpenAL Soft falls back to plain stereo when it can't.
            let mut on = 0;
            unsafe { (al.functions.get_integers)(device, ALC_HRTF_SOFT, 1, &mut on) };
            if on != 1 {
                return Err("OpenAL Soft's HRTF didn't start".to_string());
            }
        }
        Ok(renderer)
    }

    fn current(&self) {
        unsafe { (self.al.functions.make_current)(self.context) };
    }

    pub fn layout(&self) -> Layout {
        self.layout
    }

    /// OpenAL's version text, such as "1.1 ALSOFT 1.25.2".
    pub fn version(&self) -> String {
        self.current();
        let text = unsafe { (self.al.functions.get_string)(AL_VERSION) };
        if text.is_null() {
            return "unknown".to_string();
        }
        unsafe { CStr::from_ptr(text) }.to_string_lossy().into_owned()
    }

    /// Starts a mono 16-bit sound, placed in front of the listener.
    pub fn play(&mut self, samples: &[i16], rate: u32, looping: bool) -> Result<Sound, String> {
        self.current();
        let al = &self.al.functions;
        let (mut source, mut buffer) = (0, 0);
        unsafe {
            (al.get_error)();
            (al.gen_buffers)(1, &mut buffer);
            (al.buffer_data)(buffer, AL_FORMAT_MONO16, samples.as_ptr() as *const c_void, std::mem::size_of_val(samples) as i32, rate as i32);
            (al.gen_sources)(1, &mut source);
            (al.source_i)(source, AL_BUFFER, buffer as i32);
            (al.source_i)(source, AL_SOURCE_RELATIVE, AL_TRUE);
            (al.source_i)(source, AL_LOOPING, looping as i32);
            (al.source_3f)(source, AL_POSITION, 0.0, 0.0, -1.0);
            (al.source_play)(source);
            let error = (al.get_error)();
            if error != 0 {
                return Err(format!("OpenAL error {error:#x} starting a sound"));
            }
        }
        Ok(Sound { source, buffer })
    }

    pub fn place(&mut self, sound: Sound, [x, y, z]: [f32; 3]) {
        self.current();
        unsafe { (self.al.functions.source_3f)(sound.source, AL_POSITION, x, y, z) };
    }

    pub fn stop(&mut self, sound: Sound) {
        self.current();
        let al = &self.al.functions;
        unsafe {
            (al.source_stop)(sound.source);
            (al.delete_sources)(1, &sound.source);
            (al.delete_buffers)(1, &sound.buffer);
        }
    }

    /// Starts streaming a playback, whose frames are at `rate`. OpenAL takes
    /// them a few ahead of what's heard, so the caller keeps its own count of
    /// where the sound is. To stop it, or to play it from elsewhere, `close` it
    /// and start another: a paused source would lose what it had taken.
    pub fn stream(&mut self, playback: Playback, rate: u32) -> Result<Stream, String> {
        self.start(playback, rate, Way::Channels)
    }

    /// `stream` from a place round the listener (+x right, +y up, -z ahead),
    /// as one channel: the mean of left and right, with the playback's levels.
    /// Only the direction counts.
    pub fn placed_stream(&mut self, playback: Playback, rate: u32, place: [f32; 3]) -> Result<Stream, String> {
        self.start(playback, rate, Way::Placed(place))
    }

    /// Plays a stream faster or slower from now on: 1.0 is its own rate, 2.0 an
    /// octave up. For a sound whose frequency is set while it plays, and for
    /// Doppler shifts; the caller's own count of where the sound is follows
    /// the same factor.
    pub fn set_pitch(&mut self, stream: Stream, pitch: f32) {
        if self.streams.contains_key(&stream.source) {
            self.current();
            unsafe { (self.al.functions.source_f)(stream.source, AL_PITCH, pitch.clamp(0.01, 16.0)) };
        }
    }

    /// Moves a `placed_stream`.
    pub fn set_place(&mut self, stream: Stream, [x, y, z]: [f32; 3]) {
        if self.streams.contains_key(&stream.source) {
            self.current();
            unsafe { (self.al.functions.source_3f)(stream.source, AL_POSITION, x, y, z) };
        }
    }

    /// Starts streaming a playback into the room alone: nothing of it goes to
    /// the output but the room's reverb. It goes in as one channel, the mean of
    /// left and right, with the playback's levels, and its high frequencies
    /// at `hf` (0 to 1) of that.
    pub fn room_stream(&mut self, playback: Playback, rate: u32, hf: f32) -> Result<Stream, String> {
        self.reverb()?;
        self.start(playback, rate, Way::Room(hf.clamp(0.0, 1.0)))
    }

    fn start(&mut self, playback: Playback, rate: u32, way: Way) -> Result<Stream, String> {
        self.current();
        let al = &self.al.functions;
        let playback = Box::into_raw(Box::new(playback));
        let (mut source, mut buffer) = (0, 0);
        let error = unsafe {
            (al.get_error)();
            (al.gen_buffers)(1, &mut buffer);
            match way {
                Way::Channels => (self.al.buffer_callback)(buffer, AL_FORMAT_STEREO_FLOAT32, rate as i32, pull, playback as Pointer),
                Way::Placed(_) | Way::Room(_) => (self.al.buffer_callback)(buffer, AL_FORMAT_MONO_FLOAT32, rate as i32, pull_mono, playback as Pointer),
            }
            (al.gen_sources)(1, &mut source);
            (al.source_i)(source, AL_BUFFER, buffer as i32);
            (al.source_i)(source, AL_SOURCE_RELATIVE, AL_TRUE);
            match (&way, self.reverb) {
                (Way::Room(hf), Some(reverb)) => {
                    (al.source_i)(source, AL_DIRECT_FILTER, reverb.mute as i32);
                    send(al, reverb, source, *hf);
                }
                (Way::Placed([x, y, z]), _) => (al.source_3f)(source, AL_POSITION, *x, *y, *z),
                _ => (al.source_i)(source, AL_DIRECT_CHANNELS_SOFT, AL_REMIX_UNMATCHED_SOFT),
            }
            (al.source_play)(source);
            (al.get_error)()
        };
        let send_hf = match way {
            Way::Room(hf) => Some(hf),
            Way::Channels | Way::Placed(_) => None,
        };
        self.streams.insert(source, Feed { buffer, playback, send_hf });
        let stream = Stream { source };
        if error != 0 {
            self.close(stream);
            return Err(format!("OpenAL error {error:#x} starting a stream at {rate} Hz"));
        }
        Ok(stream)
    }

    /// The high frequencies' level of a `room_stream` from now on.
    pub fn set_room_hf(&mut self, stream: Stream, hf: f32) {
        let hf = hf.clamp(0.0, 1.0);
        let Some(reverb) = self.reverb else { return };
        let Some(feed) = self.streams.get_mut(&stream.source) else { return };
        if feed.send_hf.is_none_or(|old| old == hf) {
            return;
        }
        feed.send_hf = Some(hf);
        self.current();
        unsafe { send(&self.al.functions, reverb, stream.source, hf) };
    }

    /// Makes the room, once.
    fn reverb(&mut self) -> Result<Reverb, String> {
        if let Some(reverb) = self.reverb {
            return Ok(reverb);
        }
        self.current();
        let al = &self.al.functions;
        let mut reverb = Reverb { slot: 0, effect: 0, mute: 0, send: 0 };
        let error = unsafe {
            (al.get_error)();
            (al.gen_slots)(1, &mut reverb.slot);
            (al.gen_effects)(1, &mut reverb.effect);
            (al.gen_filters)(1, &mut reverb.mute);
            (al.gen_filters)(1, &mut reverb.send);
            (al.filter_i)(reverb.mute, AL_FILTER_TYPE, AL_FILTER_LOWPASS);
            (al.filter_f)(reverb.mute, AL_LOWPASS_GAIN, 0.0);
            (al.filter_i)(reverb.send, AL_FILTER_TYPE, AL_FILTER_LOWPASS);
            // The levels into the room are the caller's, whatever the room is.
            (al.slot_i)(reverb.slot, AL_EFFECTSLOT_AUXILIARY_SEND_AUTO, 0);
            (al.get_error)()
        };
        if error != 0 {
            return Err(format!("OpenAL error {error:#x} making the reverb"));
        }
        self.reverb = Some(reverb);
        Ok(reverb)
    }

    /// The room's reverb, or none. What still rings from before dies away in
    /// the new room.
    pub fn set_room(&mut self, room: Option<&Room>) -> Result<(), String> {
        if room.is_none() && self.reverb.is_none() {
            return Ok(());
        }
        let reverb = self.reverb()?;
        self.current();
        let al = &self.al.functions;
        let error = unsafe {
            (al.get_error)();
            match room {
                None => (al.effect_i)(reverb.effect, AL_EFFECT_TYPE, AL_EFFECT_NULL),
                Some(room) => {
                    (al.effect_i)(reverb.effect, AL_EFFECT_TYPE, AL_EFFECT_EAXREVERB);
                    for (parameter, value) in [
                        (REVERB_DENSITY, room.density),
                        (REVERB_DIFFUSION, room.diffusion),
                        (REVERB_GAIN, room.gain),
                        (REVERB_GAINHF, room.gain_hf),
                        (REVERB_GAINLF, room.gain_lf),
                        (REVERB_DECAY_TIME, room.decay_time),
                        (REVERB_DECAY_HFRATIO, room.decay_hf_ratio),
                        (REVERB_DECAY_LFRATIO, room.decay_lf_ratio),
                        (REVERB_REFLECTIONS_GAIN, room.reflections_gain),
                        (REVERB_REFLECTIONS_DELAY, room.reflections_delay),
                        (REVERB_LATE_GAIN, room.late_gain),
                        (REVERB_LATE_DELAY, room.late_delay),
                        (REVERB_ECHO_TIME, room.echo_time),
                        (REVERB_ECHO_DEPTH, room.echo_depth),
                        (REVERB_MODULATION_TIME, room.modulation_time),
                        (REVERB_MODULATION_DEPTH, room.modulation_depth),
                        (REVERB_AIR_ABSORPTION_GAINHF, room.air_absorption_gain_hf),
                        (REVERB_HFREFERENCE, room.hf_reference),
                        (REVERB_LFREFERENCE, room.lf_reference),
                        (REVERB_ROOM_ROLLOFF, room.room_rolloff),
                    ] {
                        (al.effect_f)(reverb.effect, parameter, value);
                    }
                    (al.effect_fv)(reverb.effect, REVERB_REFLECTIONS_PAN, room.reflections_pan.as_ptr());
                    (al.effect_fv)(reverb.effect, REVERB_LATE_PAN, room.late_pan.as_ptr());
                    (al.effect_i)(reverb.effect, REVERB_DECAY_HFLIMIT, room.decay_hf_limit as i32);
                }
            }
            // The slot takes a copy of the effect.
            (al.slot_i)(reverb.slot, AL_EFFECTSLOT_EFFECT, reverb.effect as i32);
            (al.get_error)()
        };
        if error != 0 {
            return Err(format!("OpenAL error {error:#x} setting a room's reverb"));
        }
        Ok(())
    }

    /// A stream's left and right levels from the next frames it takes.
    pub fn set_gains(&mut self, stream: Stream, gains: [f32; 2]) {
        if let Some(feed) = self.streams.get(&stream.source) {
            // SAFETY: the playback lives while its feed does, and OpenAL uses it
            // only inside `render`, which also borrows the renderer.
            unsafe { (*feed.playback).gains = gains };
        }
    }

    pub fn close(&mut self, stream: Stream) {
        let Some(feed) = self.streams.remove(&stream.source) else { return };
        self.current();
        let al = &self.al.functions;
        unsafe {
            // A stopped voice still fades out during the next render, and asks
            // for frames then: it gets none, and its buffer and playback stay
            // until that's over.
            (*feed.playback).samples = Default::default();
            (al.source_stop)(stream.source);
            (al.delete_sources)(1, &stream.source);
        }
        self.closed.push((feed, RENDERS_AFTER_CLOSE));
    }

    /// Fills `out`, interleaved in the layout's channels, with the next frames.
    pub fn render(&mut self, out: &mut [f32]) {
        self.current();
        let frames = (out.len() / self.layout.channels()) as i32;
        if frames == 0 {
            return;
        }
        if self.layout == Layout::Matrix {
            self.quad.resize(frames as usize * 4, 0.0);
            unsafe { (self.al.render)(self.device, self.quad.as_mut_ptr() as Pointer, frames) };
            matrix::encode(&self.quad, out);
        } else {
            unsafe { (self.al.render)(self.device, out.as_mut_ptr() as Pointer, frames) };
        }
        let al = &self.al.functions;
        self.closed.retain_mut(|(feed, renders)| {
            *renders -= 1;
            if *renders > 0 {
                return true;
            }
            // SAFETY: no voice reads the closed stream any more.
            unsafe {
                (al.delete_buffers)(1, &feed.buffer);
                drop(Box::from_raw(feed.playback));
            }
            false
        });
    }
}

/// Sends a source into the room, its high frequencies at `hf`.
///
/// # Safety
///
/// The renderer's context is current.
unsafe fn send(al: &Functions, reverb: Reverb, source: u32, hf: f32) {
    unsafe {
        (al.filter_f)(reverb.send, AL_LOWPASS_GAIN, 1.0);
        (al.filter_f)(reverb.send, AL_LOWPASS_GAINHF, hf);
        (al.source_3i)(source, AL_AUXILIARY_SEND_FILTER, reverb.slot as i32, 0, reverb.send as i32);
    }
}

impl Drop for Renderer {
    fn drop(&mut self) {
        unsafe {
            (self.al.functions.make_current)(std::ptr::null_mut());
            (self.al.functions.destroy_context)(self.context);
            (self.al.functions.close_device)(self.device);
            // Nothing renders any more.
            for feed in self.streams.values().chain(self.closed.iter().map(|(feed, _)| feed)) {
                drop(Box::from_raw(feed.playback));
            }
        }
    }
}
