//! DirectMusic as Drakan uses it: the Performance, Loader, DirectMusic, Port,
//! Segment and Collection objects of DirectX 6.1, with a player and a DLS
//! synthesizer of the runtime's own behind them.
//!
//! Method order, argument counts, GUIDs and structures are the SDK's, checked
//! against mingw-w64's `dmusici.h` and `dmusicc.h`. A wrong count corrupts
//! the game's stack, so a test holds each table against that list. What the
//! game doesn't use answers E_NOTIMPL and is logged.
//!
//! The game's volumes arrive through DirectSound: the music's is that of the
//! buffer it hands the port, Master Volume the primary buffer's.

mod dls;
pub(crate) mod output;
mod player;
mod reverb;
mod riff;
mod segment;
mod synth;

use crate::cpu::{Cpu, GuestFn};
use std::collections::{BTreeSet, HashMap};
use std::sync::Arc;

const S_OK: u32 = 0;
const S_FALSE: u32 = 1;
const E_NOTIMPL: u32 = 0x8000_4001;
const E_NOINTERFACE: u32 = 0x8000_4002;
const E_POINTER: u32 = 0x8000_4003;
const E_INVALIDARG: u32 = 0x8007_0057;
const CLASS_NOT_AVAILABLE: u32 = 0x8004_0111;
/// DMUS_E_INVALIDFILE.
const E_INVALID_FILE: u32 = 0x8878_1200;

type Guid = [u8; 16];

const fn guid(first: u32, second: u16, third: u16, rest: [u8; 8]) -> Guid {
    let (a, b, c, r) = (first.to_le_bytes(), second.to_le_bytes(), third.to_le_bytes(), rest);
    [a[0], a[1], a[2], a[3], b[0], b[1], c[0], c[1], r[0], r[1], r[2], r[3], r[4], r[5], r[6], r[7]]
}

/// The last eight bytes many of DirectMusic's GUIDs share.
const FAMILY: [u8; 8] = [0x87, 0x04, 0x00, 0x60, 0x08, 0x93, 0xb1, 0xbd];

const CLSID_PERFORMANCE: Guid = guid(0xd2ac_2881, 0xb39b, 0x11d1, FAMILY);
const CLSID_LOADER: Guid = guid(0xd2ac_2892, 0xb39b, 0x11d1, FAMILY);
const CLSID_SEGMENT: Guid = guid(0xd2ac_2882, 0xb39b, 0x11d1, FAMILY);
const CLSID_COLLECTION: Guid = guid(0x480f_f4b0, 0x28b2, 0x11d1, [0xbe, 0xf7, 0x00, 0xc0, 0x4f, 0xbf, 0x8f, 0xef]);
const CLSID_SYNTH: Guid = guid(0x58c2_b4d0, 0x46e7, 0x11d1, [0x89, 0xac, 0x00, 0xa0, 0xc9, 0x05, 0x41, 0x29]);

const IID_UNKNOWN: Guid = guid(0, 0, 0, [0xc0, 0, 0, 0, 0, 0, 0, 0x46]);
const IID_PERFORMANCE: Guid = guid(0x07d4_3d03, 0x6523, 0x11d2, [0x87, 0x1d, 0x00, 0x60, 0x08, 0x93, 0xb1, 0xbd]);
const IID_LOADER: Guid = guid(0x2ffa_aca2, 0x5dca, 0x11d2, [0xaf, 0xa6, 0x00, 0xaa, 0x00, 0x24, 0xd8, 0xb6]);
const IID_MUSIC: Guid = guid(0x6536_115a, 0x7b2d, 0x11d2, [0xba, 0x18, 0x00, 0x00, 0xf8, 0x75, 0xac, 0x12]);
const IID_PORT: Guid = guid(0x08f2_d8c9, 0x37c2, 0x11d2, [0xb9, 0xf9, 0x00, 0x00, 0xf8, 0x75, 0xac, 0x12]);
const IID_SEGMENT: Guid = guid(0xf960_29a2, 0x4282, 0x11d2, [0x87, 0x17, 0x00, 0x60, 0x08, 0x93, 0xb1, 0xbd]);
const IID_STATE: Guid = guid(0xa3af_dcc7, 0xd3ee, 0x11d1, [0xbc, 0x8d, 0x00, 0xa0, 0xc9, 0x22, 0xe6, 0xeb]);
const IID_COLLECTION: Guid = guid(0xd2ac_287c, 0xb39b, 0x11d1, FAMILY);

const PARAM_DOWNLOAD: Guid = guid(0xd2ac_28a7, 0xb39b, 0x11d1, FAMILY);
const PARAM_UNLOAD: Guid = guid(0xd2ac_28a8, 0xb39b, 0x11d1, FAMILY);
const PARAM_CONNECT_COLLECTION: Guid = guid(0x1db1_ae6b, 0xe92e, 0x11d1, [0xa8, 0xc5, 0x00, 0xc0, 0x4f, 0xa3, 0x72, 0x6e]);

// DMUS_OBJECTDESC.
const DESC_SIZE: u32 = 0x350;
const DESC_CLASS: u32 = 0x18;
const DESC_LENGTH: u32 = 0x340;
const DESC_DATA: u32 = 0x348;
const VALID_CLASS: u32 = 0x2;
const VALID_MEMORY: u32 = 0x400;
/// More than any music file is.
const LARGEST_OBJECT: u32 = 64 << 20;

// DMUS_PORTCAPS.
const CAPS_SIZE: u32 = 0x134;
const CAPS_DLS: u32 = 0x1;
const CAPS_SOFTWARE_SYNTH: u32 = 0x4;
const CAPS_DIRECTSOUND: u32 = 0x80;
const CAPS_SYSTEM_MEMORY: u32 = 0x7fff_ffff;
const OUTPUT_CLASS: u32 = 1;
const EFFECT_REVERB: u32 = 1;

// PlaySegment's flags that name another kind of segment.
const SEGF_SECONDARY: u32 = 0x80;
const SEGF_CONTROL: u32 = 0x200;

/// A peak below this is silence to the checks: about -66 dB.
const SILENT: f32 = 0.0005;

#[derive(Clone)]
struct SegmentObject {
    data: Arc<segment::Segment>,
    repeats: u32,
    length: i32,
    start: i32,
    loop_start: i32,
    loop_end: i32,
    connected: Option<Arc<dls::Collection>>,
    downloaded: Option<Arc<dls::Collection>>,
}

enum Kind {
    Performance { ports: Vec<u32> },
    Loader,
    Music,
    Port,
    Segment(SegmentObject),
    Collection(Arc<dls::Collection>),
    State(Arc<segment::Segment>),
}

impl Kind {
    fn interface(&self) -> Guid {
        match self {
            Kind::Performance { .. } => IID_PERFORMANCE,
            Kind::Loader => IID_LOADER,
            Kind::Music => IID_MUSIC,
            Kind::Port => IID_PORT,
            Kind::Segment(_) => IID_SEGMENT,
            Kind::Collection(_) => IID_COLLECTION,
            Kind::State(_) => IID_STATE,
        }
    }
}

struct Object {
    references: u32,
    kind: Kind,
}

#[derive(Default)]
pub struct Music {
    /// Each interface's table in guest memory, in `INTERFACES`' order.
    vtables: Vec<u32>,
    objects: HashMap<u32, Object>,
    /// The DirectSound buffer the game gave the port, whose volume is the music's.
    buffer: u32,
    output: Option<output::Output>,
    /// What has been logged as not supported, so that it's logged once.
    reported: BTreeSet<String>,
}

type Method = (u32, &'static str, u32, GuestFn);

macro_rules! method {
    ($offset:expr, $name:literal, $arguments:expr, |$cpu:ident| $body:block) => {
        ($offset, $name, $arguments, (|$cpu: &mut Cpu| {
            let body = |$cpu: &mut Cpu| -> u32 { $body };
            let result = body($cpu);
            $cpu.finish(result, $arguments);
        }) as GuestFn)
    };
}

macro_rules! unsupported {
    ($offset:expr, $name:literal, $arguments:expr) => {
        method!($offset, $name, $arguments, |cpu| {
            report(cpu, concat!($name, " isn't supported").to_string());
            E_NOTIMPL
        })
    };
}

/// Logs what isn't supported, once.
fn report(cpu: &mut Cpu, text: String) {
    if !cpu.host.dmusic.reported.contains(&text) {
        println!("DirectMusic: {text}");
        cpu.host.dmusic.reported.insert(text);
    }
}

fn read_guid(cpu: &Cpu, at: u32) -> Guid {
    if at == 0 { [0; 16] } else { cpu.bytes(at, 16).try_into().unwrap() }
}

fn write_guid(cpu: &mut Cpu, at: u32, value: &Guid) {
    cpu.bytes_mut(at, 16).copy_from_slice(value);
}

/// A guid as it's written in headers.
fn guid_text(value: &Guid) -> String {
    let first = u32::from_le_bytes([value[0], value[1], value[2], value[3]]);
    let second = u16::from_le_bytes([value[4], value[5]]);
    let third = u16::from_le_bytes([value[6], value[7]]);
    let rest: String = value[8..].iter().map(|byte| format!("{byte:02x}")).collect();
    format!("{first:08x}-{second:04x}-{third:04x}-{rest}")
}

fn unknown_methods() -> Vec<Method> {
    vec![
        method!(0x00, "QueryInterface", 3, |cpu| { query_interface(cpu) }),
        method!(0x04, "AddRef", 1, |cpu| { let this = cpu.arg(0); add_reference(cpu, this) }),
        method!(0x08, "Release", 1, |cpu| { let this = cpu.arg(0); release(cpu, this) }),
    ]
}

fn performance_methods() -> Vec<Method> {
    vec![
        method!(0x0c, "Performance::Init", 4, |cpu| { init(cpu) }),
        method!(0x10, "Performance::PlaySegment", 6, |cpu| { play_segment(cpu) }),
        method!(0x14, "Performance::Stop", 5, |cpu| { stop(cpu) }),
        unsupported!(0x18, "Performance::GetSegmentState", 3),
        unsupported!(0x1c, "Performance::SetPrepareTime", 2),
        unsupported!(0x20, "Performance::GetPrepareTime", 2),
        unsupported!(0x24, "Performance::SetBumperLength", 2),
        unsupported!(0x28, "Performance::GetBumperLength", 2),
        unsupported!(0x2c, "Performance::SendPMsg", 2),
        unsupported!(0x30, "Performance::MusicToReferenceTime", 3),
        unsupported!(0x34, "Performance::ReferenceToMusicTime", 4),
        method!(0x38, "Performance::IsPlaying", 3, |cpu| { is_playing(cpu) }),
        unsupported!(0x3c, "Performance::GetTime", 3),
        unsupported!(0x40, "Performance::AllocPMsg", 3),
        unsupported!(0x44, "Performance::FreePMsg", 2),
        unsupported!(0x48, "Performance::GetGraph", 2),
        unsupported!(0x4c, "Performance::SetGraph", 2),
        unsupported!(0x50, "Performance::SetNotificationHandle", 4),
        unsupported!(0x54, "Performance::GetNotificationPMsg", 2),
        unsupported!(0x58, "Performance::AddNotificationType", 2),
        unsupported!(0x5c, "Performance::RemoveNotificationType", 2),
        method!(0x60, "Performance::AddPort", 2, |cpu| { add_port(cpu) }),
        unsupported!(0x64, "Performance::RemovePort", 2),
        method!(0x68, "Performance::AssignPChannelBlock", 4, |cpu| {
            let (block, group) = (cpu.arg(1), cpu.arg(3));
            // Block 0 on group 1 is the 16 channels the player has.
            if block == 0 && group == 1 {
                S_OK
            } else {
                report(cpu, format!("channel block {block} on group {group} isn't supported"));
                E_INVALIDARG
            }
        }),
        unsupported!(0x6c, "Performance::AssignPChannel", 5),
        unsupported!(0x70, "Performance::PChannelInfo", 5),
        unsupported!(0x74, "Performance::DownloadInstrument", 9),
        unsupported!(0x78, "Performance::Invalidate", 3),
        unsupported!(0x7c, "Performance::GetParam", 7),
        unsupported!(0x80, "Performance::SetParam", 6),
        unsupported!(0x84, "Performance::GetGlobalParam", 4),
        unsupported!(0x88, "Performance::SetGlobalParam", 4),
        unsupported!(0x8c, "Performance::GetLatencyTime", 2),
        unsupported!(0x90, "Performance::GetQueueTime", 2),
        unsupported!(0x94, "Performance::AdjustTime", 3),
        method!(0x98, "Performance::CloseDown", 1, |cpu| { let this = cpu.arg(0); close_down(cpu, this) }),
        unsupported!(0x9c, "Performance::GetResolvedTime", 5),
        unsupported!(0xa0, "Performance::MIDIToMusic", 6),
        unsupported!(0xa4, "Performance::MusicToMIDI", 6),
        unsupported!(0xa8, "Performance::TimeToRhythm", 7),
        unsupported!(0xac, "Performance::RhythmToTime", 7),
    ]
}

fn loader_methods() -> Vec<Method> {
    vec![
        method!(0x0c, "Loader::GetObject", 4, |cpu| { get_object(cpu) }),
        unsupported!(0x10, "Loader::SetObject", 2),
        unsupported!(0x14, "Loader::SetSearchDirectory", 4),
        unsupported!(0x18, "Loader::ScanDirectory", 4),
        unsupported!(0x1c, "Loader::CacheObject", 2),
        unsupported!(0x20, "Loader::ReleaseObject", 2),
        // Nothing is cached: an object lives as long as its references.
        method!(0x24, "Loader::ClearCache", 2, |_cpu| { S_OK }),
        method!(0x28, "Loader::EnableCache", 3, |_cpu| { S_OK }),
        unsupported!(0x2c, "Loader::EnumObject", 4),
    ]
}

fn music_methods() -> Vec<Method> {
    vec![
        method!(0x0c, "DirectMusic::EnumPort", 3, |cpu| {
            let (index, at) = (cpu.arg(1), cpu.arg(2));
            if index == 0 { write_caps(cpu, at) } else { S_FALSE }
        }),
        unsupported!(0x10, "DirectMusic::CreateMusicBuffer", 4),
        method!(0x14, "DirectMusic::CreatePort", 5, |cpu| { create_port(cpu) }),
        unsupported!(0x18, "DirectMusic::EnumMasterClock", 3),
        unsupported!(0x1c, "DirectMusic::GetMasterClock", 3),
        unsupported!(0x20, "DirectMusic::SetMasterClock", 2),
        method!(0x24, "DirectMusic::Activate", 2, |_cpu| { S_OK }),
        method!(0x28, "DirectMusic::GetDefaultPort", 2, |cpu| {
            let at = cpu.arg(1);
            if at == 0 { return E_POINTER; }
            write_guid(cpu, at, &CLSID_SYNTH);
            S_OK
        }),
        method!(0x2c, "DirectMusic::SetDirectSound", 3, |_cpu| { S_OK }),
    ]
}

fn port_methods() -> Vec<Method> {
    vec![
        unsupported!(0x0c, "Port::PlayBuffer", 2),
        unsupported!(0x10, "Port::SetReadNotificationHandle", 2),
        unsupported!(0x14, "Port::Read", 2),
        unsupported!(0x18, "Port::DownloadInstrument", 5),
        unsupported!(0x1c, "Port::UnloadInstrument", 2),
        unsupported!(0x20, "Port::GetLatencyClock", 2),
        unsupported!(0x24, "Port::GetRunningStats", 2),
        unsupported!(0x28, "Port::Compact", 1),
        method!(0x2c, "Port::GetCaps", 2, |cpu| { let at = cpu.arg(1); write_caps(cpu, at) }),
        unsupported!(0x30, "Port::DeviceIoControl", 8),
        unsupported!(0x34, "Port::SetNumChannelGroups", 2),
        unsupported!(0x38, "Port::GetNumChannelGroups", 2),
        method!(0x3c, "Port::Activate", 2, |_cpu| { S_OK }),
        unsupported!(0x40, "Port::SetChannelPriority", 4),
        unsupported!(0x44, "Port::GetChannelPriority", 4),
        method!(0x48, "Port::SetDirectSound", 3, |cpu| {
            cpu.host.dmusic.buffer = cpu.arg(2);
            volume_changed(cpu);
            S_OK
        }),
        method!(0x4c, "Port::GetFormat", 4, |cpu| { get_format(cpu) }),
    ]
}

fn segment_methods() -> Vec<Method> {
    vec![
        method!(0x0c, "Segment::GetLength", 2, |cpu| { with_segment(cpu, |cpu, segment| { let at = cpu.arg(1); store(cpu, at, segment.length as u32) }) }),
        unsupported!(0x10, "Segment::SetLength", 2),
        method!(0x14, "Segment::GetRepeats", 2, |cpu| { with_segment(cpu, |cpu, segment| { let at = cpu.arg(1); store(cpu, at, segment.repeats) }) }),
        method!(0x18, "Segment::SetRepeats", 2, |cpu| { with_segment(cpu, |cpu, segment| { segment.repeats = cpu.arg(1); S_OK }) }),
        unsupported!(0x1c, "Segment::GetDefaultResolution", 2),
        unsupported!(0x20, "Segment::SetDefaultResolution", 2),
        unsupported!(0x24, "Segment::GetTrack", 5),
        unsupported!(0x28, "Segment::GetTrackGroup", 3),
        unsupported!(0x2c, "Segment::InsertTrack", 3),
        unsupported!(0x30, "Segment::RemoveTrack", 2),
        unsupported!(0x34, "Segment::InitPlay", 4),
        unsupported!(0x38, "Segment::GetGraph", 2),
        unsupported!(0x3c, "Segment::SetGraph", 2),
        unsupported!(0x40, "Segment::AddNotificationType", 2),
        unsupported!(0x44, "Segment::RemoveNotificationType", 2),
        unsupported!(0x48, "Segment::GetParam", 7),
        method!(0x4c, "Segment::SetParam", 6, |cpu| { set_param(cpu) }),
        unsupported!(0x50, "Segment::Clone", 4),
        unsupported!(0x54, "Segment::SetStartPoint", 2),
        unsupported!(0x58, "Segment::GetStartPoint", 2),
        unsupported!(0x5c, "Segment::SetLoopPoints", 3),
        unsupported!(0x60, "Segment::GetLoopPoints", 3),
        unsupported!(0x64, "Segment::SetPChannelsUsed", 3),
    ]
}

fn collection_methods() -> Vec<Method> {
    vec![unsupported!(0x0c, "Collection::GetInstrument", 3), unsupported!(0x10, "Collection::EnumInstrument", 5)]
}

fn state_methods() -> Vec<Method> {
    vec![
        unsupported!(0x0c, "SegmentState::GetRepeats", 2),
        unsupported!(0x10, "SegmentState::GetSegment", 2),
        unsupported!(0x14, "SegmentState::GetStartTime", 2),
        unsupported!(0x18, "SegmentState::GetSeek", 2),
        unsupported!(0x1c, "SegmentState::GetStartPoint", 2),
    ]
}

/// Every interface's name and its methods after IUnknown's.
const INTERFACES: [(&str, fn() -> Vec<Method>); 7] = [
    ("IDirectMusicPerformance", performance_methods),
    ("IDirectMusicLoader", loader_methods),
    ("IDirectMusic", music_methods),
    ("IDirectMusicPort", port_methods),
    ("IDirectMusicSegment", segment_methods),
    ("IDirectMusicCollection", collection_methods),
    ("IDirectMusicSegmentState", state_methods),
];

fn vtable_of(cpu: &mut Cpu, kind: &Kind) -> u32 {
    if cpu.host.dmusic.vtables.is_empty() {
        for (interface, methods) in INTERFACES {
            let mut all = unknown_methods();
            all.extend(methods());
            let table = cpu.allocate(all.len() as u32 * 4);
            for (offset, name, _, function) in all {
                // The trace prints this, so a run's calls can be read by name.
                let address = cpu.thunk(&format!("{interface} {name}"), Some(function));
                cpu.w32(table + offset, address);
            }
            cpu.host.dmusic.vtables.push(table);
        }
    }
    let index = match kind {
        Kind::Performance { .. } => 0,
        Kind::Loader => 1,
        Kind::Music => 2,
        Kind::Port => 3,
        Kind::Segment(_) => 4,
        Kind::Collection(_) => 5,
        Kind::State(_) => 6,
    };
    cpu.host.dmusic.vtables[index]
}

fn new_object(cpu: &mut Cpu, kind: Kind) -> u32 {
    let vtable = vtable_of(cpu, &kind);
    let at = super::ddraw::object(cpu, vtable);
    cpu.host.dmusic.objects.insert(at, Object { references: 1, kind });
    at
}

/// CoCreateInstance for the DirectMusic classes: the new object, or `None`
/// for another class.
pub fn create(cpu: &mut Cpu, class: u32) -> Option<u32> {
    let kind = match read_guid(cpu, class) {
        CLSID_PERFORMANCE => Kind::Performance { ports: Vec::new() },
        CLSID_LOADER => Kind::Loader,
        _ => return None,
    };
    Some(new_object(cpu, kind))
}

fn query_interface(cpu: &mut Cpu) -> u32 {
    let (this, wanted, out) = (cpu.arg(0), cpu.arg(1), cpu.arg(2));
    if out == 0 {
        return E_POINTER;
    }
    let wanted = read_guid(cpu, wanted);
    let known = cpu.host.dmusic.objects.get(&this).is_some_and(|object| wanted == IID_UNKNOWN || wanted == object.kind.interface());
    if known {
        add_reference(cpu, this);
        cpu.w32(out, this);
        return S_OK;
    }
    cpu.w32(out, 0);
    // Not `this`: another interface's calls would land in the wrong methods.
    report(cpu, format!("no interface {}", guid_text(&wanted)));
    E_NOINTERFACE
}

fn add_reference(cpu: &mut Cpu, this: u32) -> u32 {
    cpu.host.dmusic.objects.get_mut(&this).map_or(0, |object| {
        object.references += 1;
        object.references
    })
}

fn release(cpu: &mut Cpu, this: u32) -> u32 {
    let Some(object) = cpu.host.dmusic.objects.get_mut(&this) else { return 0 };
    object.references = object.references.saturating_sub(1);
    if object.references > 0 {
        return object.references;
    }
    if matches!(object.kind, Kind::Performance { .. }) {
        close_down(cpu, this);
    }
    cpu.host.dmusic.objects.remove(&this);
    0
}

fn store(cpu: &mut Cpu, at: u32, value: u32) -> u32 {
    if at == 0 {
        return E_POINTER;
    }
    cpu.w32(at, value);
    S_OK
}

/// Runs `work` on the segment `this` is, and keeps what it changed.
fn with_segment(cpu: &mut Cpu, work: impl FnOnce(&mut Cpu, &mut SegmentObject) -> u32) -> u32 {
    let this = cpu.arg(0);
    let Some(Kind::Segment(segment)) = cpu.host.dmusic.objects.get(&this).map(|object| &object.kind) else { return E_POINTER };
    let mut segment = segment.clone();
    let result = work(cpu, &mut segment);
    if let Some(object) = cpu.host.dmusic.objects.get_mut(&this) {
        object.kind = Kind::Segment(segment);
    }
    result
}

fn init(cpu: &mut Cpu) -> u32 {
    // The second argument is DirectSound, whose volumes are read through the port's buffer.
    let at = cpu.arg(1);
    if at != 0 && cpu.r32(at) == 0 {
        let music = new_object(cpu, Kind::Music);
        cpu.w32(at, music);
    }
    S_OK
}

fn add_port(cpu: &mut Cpu) -> u32 {
    let (this, port) = (cpu.arg(0), cpu.arg(1));
    let objects = &mut cpu.host.dmusic.objects;
    if !objects.get(&port).is_some_and(|object| matches!(object.kind, Kind::Port)) {
        return E_INVALIDARG;
    }
    let Some(Kind::Performance { ports }) = objects.get_mut(&this).map(|object| &mut object.kind) else { return E_POINTER };
    ports.push(port);
    add_reference(cpu, port);
    S_OK
}

fn close_down(cpu: &mut Cpu, this: u32) -> u32 {
    let Some(Kind::Performance { ports }) = cpu.host.dmusic.objects.get_mut(&this).map(|object| &mut object.kind) else { return S_OK };
    let ports = std::mem::take(ports);
    if let Some(output) = &cpu.host.dmusic.output {
        if output.playing().is_some() {
            println!("music: closed down");
        }
        output.stop_all();
    }
    for port in ports {
        release(cpu, port);
    }
    S_OK
}

fn create_port(cpu: &mut Cpu) -> u32 {
    let (class, params, out) = (cpu.arg(1), cpu.arg(2), cpu.arg(3));
    if out == 0 {
        return E_POINTER;
    }
    cpu.w32(out, 0);
    let class = read_guid(cpu, class);
    if class != CLSID_SYNTH && class != [0; 16] {
        report(cpu, format!("no port {}", guid_text(&class)));
        return CLASS_NOT_AVAILABLE;
    }
    // DMUS_PORTPARAMS: size, valid fields, voices, channel groups, audio
    // channels, rate, effects. It returns what the port got.
    if params != 0 && cpu.r32(params) >= 0x1c {
        let asked = cpu.r32(params + 4);
        if asked != 0 {
            report(cpu, format!("port parameters {asked:#x} asked for, the default port's given"));
        }
        for (index, value) in [0x2f, synth::VOICES as u32, 1, 2, synth::RATE as u32, EFFECT_REVERB].into_iter().enumerate() {
            cpu.w32(params + 4 + index as u32 * 4, value);
        }
    }
    let port = new_object(cpu, Kind::Port);
    cpu.w32(out, port);
    S_OK
}

fn write_caps(cpu: &mut Cpu, at: u32) -> u32 {
    if at == 0 {
        return E_POINTER;
    }
    if cpu.r32(at) < CAPS_SIZE {
        return E_INVALIDARG;
    }
    cpu.fill(at + 4, CAPS_SIZE - 4, 0);
    cpu.w32(at + 0x04, CAPS_DLS | CAPS_SOFTWARE_SYNTH | CAPS_DIRECTSOUND);
    write_guid(cpu, at + 0x08, &CLSID_SYNTH);
    cpu.w32(at + 0x18, OUTPUT_CLASS);
    cpu.w32(at + 0x20, CAPS_SYSTEM_MEMORY);
    cpu.w32(at + 0x24, 1);
    cpu.w32(at + 0x28, synth::VOICES as u32);
    cpu.w32(at + 0x2c, 2);
    cpu.w32(at + 0x30, EFFECT_REVERB);
    cpu.write_wide(at + 0x34, "Software Synthesizer");
    S_OK
}

/// The format the game makes the port's DirectSound buffer with.
fn get_format(cpu: &mut Cpu) -> u32 {
    let (format, format_size, buffer_size) = (cpu.arg(1), cpu.arg(2), cpu.arg(3));
    let rate = synth::RATE as u32;
    if format_size != 0 {
        if format != 0 && cpu.r32(format_size) >= 18 {
            cpu.w16(format, 1);
            cpu.w16(format + 2, 2);
            cpu.w32(format + 4, rate);
            cpu.w32(format + 8, rate * 4);
            cpu.w16(format + 12, 4);
            cpu.w16(format + 14, 16);
            cpu.w16(format + 16, 0);
        }
        cpu.w32(format_size, 18);
    }
    if buffer_size != 0 {
        cpu.w32(buffer_size, rate * 4);
    }
    S_OK
}

/// GetObject(description, interface, out): a segment or collection from memory.
fn get_object(cpu: &mut Cpu) -> u32 {
    let (desc, wanted, out) = (cpu.arg(1), cpu.arg(2), cpu.arg(3));
    if out != 0 {
        cpu.w32(out, 0);
    }
    if desc == 0 || out == 0 {
        return E_POINTER;
    }
    let valid = cpu.r32(desc + 4);
    if cpu.r32(desc) < DESC_SIZE || valid & VALID_MEMORY == 0 || valid & VALID_CLASS == 0 {
        report(cpu, format!("GetObject by {valid:#x}: only a class in memory is supported"));
        return E_INVALIDARG;
    }
    let class = read_guid(cpu, desc + DESC_CLASS);
    let interface = match class {
        CLSID_SEGMENT => IID_SEGMENT,
        CLSID_COLLECTION => IID_COLLECTION,
        _ => {
            report(cpu, format!("GetObject of class {} isn't supported", guid_text(&class)));
            return CLASS_NOT_AVAILABLE;
        }
    };
    let wanted = read_guid(cpu, wanted);
    if wanted != interface && wanted != IID_UNKNOWN {
        report(cpu, format!("GetObject for interface {} isn't supported", guid_text(&wanted)));
        return E_NOINTERFACE;
    }
    let (at, size) = (cpu.r32(desc + DESC_DATA), cpu.r64(desc + DESC_LENGTH));
    if at == 0 || size == 0 || size > LARGEST_OBJECT as u64 || at as u64 + size > u32::MAX as u64 {
        report(cpu, format!("GetObject with {size} bytes at {at:#x}"));
        return E_INVALIDARG;
    }
    let bytes = cpu.bytes(at, size as u32).to_vec();
    let parsed = if interface == IID_SEGMENT {
        segment::parse(&bytes).map(|data| {
            let (name, unsupported) = (data.name.clone(), data.unsupported.clone());
            let segment = SegmentObject {
                repeats: data.repeats,
                length: data.length,
                start: data.start,
                loop_start: data.loop_start,
                loop_end: data.loop_end,
                connected: None,
                downloaded: None,
                data: Arc::new(data),
            };
            (format!("segment {name}"), unsupported, Kind::Segment(segment))
        })
    } else {
        dls::parse(&bytes).map(|data| {
            let unsupported = data.unsupported.clone();
            (format!("collection of {} instruments", data.instruments.len()), unsupported, Kind::Collection(Arc::new(data)))
        })
    };
    match parsed {
        Ok((what, unsupported, kind)) => {
            println!("music: loaded {what}");
            for text in unsupported {
                report(cpu, format!("{what}: {text}"));
            }
            let object = new_object(cpu, kind);
            cpu.w32(out, object);
            S_OK
        }
        Err(error) => {
            println!("music: can't load {size} bytes of music: {error}");
            E_INVALID_FILE
        }
    }
}

fn set_param(cpu: &mut Cpu) -> u32 {
    let (what, param) = (cpu.arg(1), cpu.arg(5));
    let what = read_guid(cpu, what);
    with_segment(cpu, |cpu, segment| match what {
        PARAM_CONNECT_COLLECTION => match cpu.host.dmusic.objects.get(&param).map(|object| &object.kind) {
            Some(Kind::Collection(collection)) => {
                segment.connected = Some(collection.clone());
                S_OK
            }
            _ => E_INVALIDARG,
        },
        // The band names its collection by id, and DirectMusic's loader finds it among what's loaded.
        PARAM_DOWNLOAD => {
            segment.downloaded = cpu.host.dmusic.objects.values().find_map(|object| match &object.kind {
                Kind::Collection(collection) if collection.guid.is_some_and(|id| segment.data.collections.contains(&id)) => Some(collection.clone()),
                _ => None,
            });
            S_OK
        }
        PARAM_UNLOAD => {
            segment.downloaded = None;
            S_OK
        }
        other => {
            report(cpu, format!("segment parameter {} isn't supported", guid_text(&other)));
            E_NOTIMPL
        }
    })
}

/// The segment behind a Segment or SegmentState pointer.
fn segment_data(cpu: &Cpu, at: u32) -> Option<Arc<segment::Segment>> {
    match cpu.host.dmusic.objects.get(&at).map(|object| &object.kind)? {
        Kind::Segment(segment) => Some(segment.data.clone()),
        Kind::State(segment) => Some(segment.clone()),
        _ => None,
    }
}

fn play_segment(cpu: &mut Cpu) -> u32 {
    let (at, flags, state) = (cpu.arg(1), cpu.arg(2), cpu.arg(5));
    let start_time = cpu.arg(3) as u64 | (cpu.arg(4) as u64) << 32;
    let Some(Kind::Segment(segment)) = cpu.host.dmusic.objects.get(&at).map(|object| &object.kind) else { return E_POINTER };
    let segment = segment.clone();
    if flags & (SEGF_SECONDARY | SEGF_CONTROL) != 0 {
        report(cpu, format!("secondary segments ({flags:#x}) aren't supported"));
        return E_NOTIMPL;
    }
    if flags != 0 || start_time != 0 {
        report(cpu, format!("a start at {start_time} with flags {flags:#x} begins at once"));
    }
    let play = player::Play {
        segment: segment.data.clone(),
        collection: segment.connected.or(segment.downloaded),
        repeats: segment.repeats,
        length: segment.length,
        start: segment.start,
        loop_start: segment.loop_start,
        loop_end: segment.loop_end,
    };
    let name = &play.segment.name;
    if play.collection.is_none() {
        report(cpu, format!("{name} has no instrument collection"));
    }
    let silent: Vec<String> = play.silent_notes().into_iter().collect();
    if !silent.is_empty() {
        report(cpu, format!("{name}: {}", silent.join("; ")));
    }
    println!("music: playing {name}, repeats {}, loop {} to {}", play.repeats, play.loop_start, play.loop_end);
    let volume = volume(cpu);
    let channels = super::audio::stream_channels(cpu);
    cpu.host.dmusic.output.get_or_insert_with(|| output::Output::start(channels)).play(play, volume);
    if state != 0 {
        let object = new_object(cpu, Kind::State(segment.data));
        cpu.w32(state, object);
    }
    S_OK
}

fn stop(cpu: &mut Cpu) -> u32 {
    let (segment, state, time, flags) = (cpu.arg(1), cpu.arg(2), cpu.arg(3), cpu.arg(4));
    if time != 0 || flags != 0 {
        report(cpu, format!("a stop at {time} with flags {flags:#x} happens at once"));
    }
    let which = segment_data(cpu, if state != 0 { state } else { segment });
    let Some(output) = &cpu.host.dmusic.output else { return S_OK };
    let playing = output.playing();
    let everything = segment == 0 && state == 0;
    if let Some(playing) = &playing {
        if everything || which.is_some_and(|which| Arc::ptr_eq(&which, playing)) {
            println!("music: stopped {}", playing.name);
            if !everything {
                output.stop();
            }
        }
    }
    if everything {
        output.stop_all();
    }
    S_OK
}

fn is_playing(cpu: &mut Cpu) -> u32 {
    let (segment, state) = (cpu.arg(1), cpu.arg(2));
    if segment == 0 && state == 0 {
        return E_POINTER;
    }
    let which = segment_data(cpu, if state != 0 { state } else { segment });
    let playing = cpu.host.dmusic.output.as_ref().and_then(output::Output::playing);
    match (which, playing) {
        (Some(which), Some(playing)) if Arc::ptr_eq(&which, &playing) => S_OK,
        _ => S_FALSE,
    }
}

/// The music's volumes: its buffer's, and Master Volume's.
fn volume(cpu: &Cpu) -> output::Volume {
    let (music, master) = cpu.host.audio.volumes_of(cpu.host.dmusic.buffer);
    output::Volume { music, master }
}

/// A DirectSound volume changed, which may be one of the music's.
pub(crate) fn volume_changed(cpu: &Cpu) {
    if let Some(output) = &cpu.host.dmusic.output {
        output.set_volume(volume(cpu));
    }
}

/// The piece playing, spaces as `_` as the script writes it, for `until-music:`.
/// Takes nothing from the meter, so it can be asked again and again.
pub(crate) fn playing_name(cpu: &Cpu) -> Option<String> {
    cpu.host.dmusic.output.as_ref().and_then(output::Output::playing).map(|segment| segment.name.replace(' ', "_"))
}

/// The script's music steps. Each prints what was rendered since the last
/// `music` step, and one that expects something ends the run when it isn't so.
///
/// - `music` only measures.
/// - `music:any`, `music:NAME` (spaces as `_`): that plays, and was heard.
/// - `music:none`: nothing plays and nothing was heard.
/// - `music-gain:LOW,HIGH`: the game's volumes ask for that many decibels.
/// - `music-loops:LEAST`: the piece went back to its loop that often.
/// - `music-record:NAME`: records what's sent to the device to NAME.wav.
pub(crate) fn script_step(cpu: &mut Cpu, step: &str, value: &str) {
    if step == "music-record" {
        let path = std::path::Path::new(&cpu.host.script.output).join(format!("{value}.wav"));
        let channels = super::audio::stream_channels(cpu);
        let output = cpu.host.dmusic.output.get_or_insert_with(|| output::Output::start(channels));
        match output.record(&path) {
            Ok(()) => println!("music: recording to {value}.wav"),
            Err(error) => println!("expect failed: can't record music to {value}.wav: {error}"),
        }
        volume_changed(cpu);
        return;
    }
    if step == "music-gain" {
        let decibels = 20.0 * f64::from(volume(cpu).whole()).max(1e-5).log10();
        let mut limits = value.split(',').map(|part| part.parse::<f64>().unwrap_or(f64::NAN));
        let (low, high) = (limits.next().unwrap_or(f64::NAN), limits.next().unwrap_or(f64::NAN));
        if !(low..=high).contains(&decibels) {
            fail(&format!("music gain is {decibels:.1} dB, not {low} to {high}"));
        }
        println!("expect music gain {decibels:.1} dB: ok");
        return;
    }
    if step == "music-loops" {
        let found = cpu.host.dmusic.output.as_ref().map_or(0, output::Output::loops);
        if value.parse::<u32>().map_or(true, |least| found < least) {
            fail(&format!("music went back to its loop {found} times, {value} expected"));
        }
        println!("expect music loops {found}: ok");
        return;
    }
    let (meter, loops, level) = cpu.host.dmusic.output.as_ref().map(output::Output::take_meter).unwrap_or_default();
    let playing = cpu.host.dmusic.output.as_ref().and_then(output::Output::playing).map(|segment| segment.name.replace(' ', "_"));
    let seconds = meter.frames as f64 / output::OUTPUT_RATE as f64;
    let shown = format!(
        "{} for {seconds:.1} s: peak {:.4}, rms {:.4}, {} clipped, limited {:.1} dB, gain {level:.4}, {loops} loops, {:.2}% of a processor",
        playing.as_deref().unwrap_or("none"),
        meter.peak,
        meter.rms(),
        meter.clipped,
        meter.limited,
        meter.busy.as_secs_f64() / seconds.max(1e-9) * 100.0,
    );
    if value.is_empty() {
        println!("music {shown}");
        return;
    }
    if let Err(why) = judge(value, playing.as_deref(), &meter) {
        fail(&format!("music {why} ({shown})"));
    }
    println!("expect music {shown}: ok");
}

fn fail(what: &str) -> ! {
    println!("expect failed: {what}");
    std::process::exit(3);
}

fn judge(wanted: &str, playing: Option<&str>, meter: &output::Meter) -> Result<(), String> {
    match (wanted, playing) {
        ("none", None) if meter.peak < SILENT => Ok(()),
        ("none", _) => Err("is there where none should be".to_string()),
        (_, None) => Err(format!("isn't playing, {wanted} expected")),
        (_, Some(name)) if wanted != "any" && wanted != name => Err(format!("is another piece than {wanted}")),
        _ if meter.frames == 0 || meter.peak < SILENT => Err("was rendered silent".to_string()),
        _ if meter.clipped > 0 => Err("clipped".to_string()),
        _ => Ok(()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cpu::test_cpu;

    /// Stack words of each method after IUnknown's, `this` included, as the
    /// SDK's headers declare them (a REFERENCE_TIME or __int64 is two).
    const DECLARED: [&[u32]; 7] = [
        &[4, 6, 5, 3, 2, 2, 2, 2, 2, 3, 4, 3, 3, 3, 2, 2, 2, 4, 2, 2, 2, 2, 2, 4, 5, 5, 9, 3, 7, 6, 4, 4, 2, 2, 3, 1, 5, 6, 6, 7, 7],
        &[4, 2, 4, 4, 2, 2, 2, 3, 4],
        &[3, 4, 5, 3, 3, 2, 2, 2, 3],
        &[2, 2, 2, 5, 2, 2, 2, 1, 2, 8, 2, 2, 2, 4, 4, 3, 4],
        &[2, 2, 2, 2, 2, 2, 5, 3, 3, 2, 4, 2, 2, 2, 2, 7, 6, 4, 2, 2, 3, 3, 3],
        &[3, 5],
        &[2, 2, 2, 2, 2],
    ];

    #[test]
    fn every_method_takes_what_its_declaration_says_off_the_stack() {
        let mut cpu = test_cpu();
        for ((interface, methods), declared) in INTERFACES.into_iter().zip(DECLARED) {
            let mut all = unknown_methods();
            all.extend(methods());
            let expected: Vec<u32> = [3, 1, 1].iter().chain(declared).copied().collect();
            assert_eq!(all.len(), expected.len(), "{interface}'s table");
            for (slot, ((offset, name, arguments, function), wanted)) in all.into_iter().zip(expected).enumerate() {
                assert_eq!((offset, arguments), (slot as u32 * 4, wanted), "{interface} {name}");
                // Called with nulls, it must still pop exactly that and not crash.
                cpu.esp = 0x8000;
                cpu.fill(0x8000, 64, 0);
                function(&mut cpu);
                assert_eq!(cpu.esp, 0x8004 + wanted * 4, "{interface} {name}'s stack");
            }
        }
    }

    /// Calls a method as the game would, and returns its result.
    fn call(cpu: &mut Cpu, methods: fn() -> Vec<Method>, offset: u32, arguments: &[u32]) -> u32 {
        let (_, _, count, function) = methods().into_iter().find(|method| method.0 == offset).unwrap();
        assert_eq!(count as usize, arguments.len());
        cpu.esp = 0x8000;
        for (index, &value) in arguments.iter().enumerate() {
            cpu.w32(0x8004 + index as u32 * 4, value);
        }
        function(cpu);
        cpu.eax
    }

    fn load(cpu: &mut Cpu, loader: u32, class: Guid, interface: Guid, bytes: &[u8]) -> (u32, u32) {
        let (desc, iid, out) = (0x9000, 0x9400, 0x9420);
        let at = cpu.allocate(bytes.len() as u32);
        cpu.bytes_mut(at, bytes.len() as u32).copy_from_slice(bytes);
        cpu.fill(desc, DESC_SIZE, 0);
        cpu.w32(desc, DESC_SIZE);
        cpu.w32(desc + 4, VALID_CLASS | VALID_MEMORY);
        write_guid(cpu, desc + DESC_CLASS, &class);
        cpu.w32(desc + DESC_LENGTH, bytes.len() as u32);
        cpu.w32(desc + DESC_DATA, at);
        write_guid(cpu, iid, &interface);
        let result = call(cpu, loader_methods, 0x0c, &[loader, desc, iid, out]);
        (result, cpu.r32(out))
    }

    #[test]
    fn a_segment_loads_and_gets_its_collection_by_id() {
        let mut cpu = test_cpu();
        let loader = new_object(&mut cpu, Kind::Loader);
        let dls = dls::build::collection(&dls::build::pcm_format(22_050), &[0; 64], None, &[]);
        let (result, collection) = load(&mut cpu, loader, CLSID_COLLECTION, IID_COLLECTION, &dls);
        assert_eq!(result, S_OK);
        let piece = segment::build::Piece {
            header: [7, 768, 0, 0, 0, 0],
            tempo: 120.0,
            notes: Vec::new(),
            curves: Vec::new(),
            band_time: -1,
            instruments: vec![segment::build::instrument(0x105, 0, 0x3, 0, 0, 0)],
        };
        let (result, segment) = load(&mut cpu, loader, CLSID_SEGMENT, IID_SEGMENT, &piece.bytes());
        assert_eq!(result, S_OK);
        write_guid(&mut cpu, 0x9500, &PARAM_DOWNLOAD);
        assert_eq!(call(&mut cpu, segment_methods, 0x4c, &[segment, 0x9500, u32::MAX, 0, 0, 0]), S_OK);
        assert_eq!(call(&mut cpu, segment_methods, 0x18, &[segment, 1_000_000]), S_OK);
        let Kind::Segment(loaded) = &cpu.host.dmusic.objects[&segment].kind else { panic!("not a segment") };
        assert_eq!(loaded.repeats, 1_000_000);
        assert!(loaded.downloaded.is_some());

        assert_eq!(release(&mut cpu, collection), 0);
        assert!(!cpu.host.dmusic.objects.contains_key(&collection));
        assert_eq!(load(&mut cpu, loader, CLSID_SEGMENT, IID_SEGMENT, b"RIFF\x04\0\0\0DMSG"), (E_INVALID_FILE, 0));
        assert_eq!(load(&mut cpu, loader, CLSID_SEGMENT, IID_COLLECTION, &piece.bytes()), (E_NOINTERFACE, 0));
    }

    #[test]
    fn the_music_check_fails_without_music() {
        let silent = output::Meter { frames: 44_100, ..Default::default() };
        let heard = output::Meter { frames: 44_100, peak: 0.1, ..Default::default() };
        assert!(judge("any", None, &output::Meter::default()).is_err());
        assert!(judge("any", Some("gui"), &output::Meter::default()).is_err(), "nothing rendered");
        assert!(judge("gui", Some("gui"), &silent).is_err(), "rendered silence");
        assert!(judge("gui", Some("ord-sub"), &heard).is_err(), "the wrong piece");
        assert!(judge("none", None, &heard).is_err());
        assert!(judge("gui", Some("gui"), &output::Meter { clipped: 1, ..heard }).is_err(), "clipped");
        assert!(judge("gui", Some("gui"), &heard).is_ok() && judge("any", Some("gui"), &heard).is_ok());
        assert!(judge("none", None, &silent).is_ok());
    }
}
