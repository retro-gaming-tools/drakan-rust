//! A DirectMusic segment (`RIFF DMSG`): its tempo, sequence and band tracks,
//! as one list of events.
//!
//! The layouts are those of the DirectX SDK's `dmusicf.h` (read in mingw-w64's
//! copy). An item's time is where it sits on the grid and decides which pass
//! of a loop it belongs to; it sounds `nOffset` later (or earlier). Drakan's
//! data shows this: every item's time lies on the grid, and only with the
//! offset added do repeated notes stop falling on top of each other.

use super::riff;
use std::collections::BTreeSet;

pub const TICKS_PER_QUARTER: f64 = 768.0;
pub const CHANNELS: usize = 16;

// DMUS_IO_INSTRUMENT's flags.
const INST_PATCH: u32 = 0x1;
const INST_BANKSELECT: u32 = 0x2;
const INST_NOTERANGES: u32 = 0x10;
const INST_PAN: u32 = 0x20;
const INST_VOLUME: u32 = 0x40;
const INST_TRANSPOSE: u32 = 0x80;
/// GM, GS and XG only say which standard set a patch could come from, and
/// the channel priority only matters between ports' channel groups.
const INST_HARMLESS: u32 = 0x100 | 0x200 | 0x400 | 0x800 | INST_NOTERANGES;
const PATCH_DRUMS: u32 = 0x8000_0000;

const CURVE_BEND: u8 = 3;
const CURVE_CONTROL: u8 = 4;
const CURVE_PRESSURE: u8 = 5;
const CURVE_KEY_PRESSURE: u8 = 6;
const SHAPE_INSTANT: u8 = 1;

/// What a band sets for one channel.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Preset {
    /// The DLS bank and program.
    pub patch: Option<(u32, u8)>,
    pub volume: Option<u8>,
    pub pan: Option<u8>,
    pub transpose: Option<i16>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Action {
    Preset { channel: u8, preset: Preset },
    Tempo(f64),
    Control { channel: u8, controller: u8, value: u8 },
    Bend { channel: u8, value: u16 },
    Note { channel: u8, key: u8, velocity: u8, duration: i32 },
}

impl Action {
    /// What comes first of the events at one moment.
    pub fn rank(&self) -> u8 {
        match self {
            Action::Preset { .. } => 1,
            Action::Tempo(_) => 2,
            Action::Control { .. } | Action::Bend { .. } => 3,
            Action::Note { .. } => 4,
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Event {
    /// The grid time, which decides the pass it's played in.
    pub time: i64,
    /// When it's played.
    pub at: i64,
    pub action: Action,
}

#[derive(Debug)]
pub struct Segment {
    pub name: String,
    pub repeats: u32,
    pub length: i32,
    pub start: i32,
    pub loop_start: i32,
    pub loop_end: i32,
    /// Sorted by `time`, then rank.
    pub events: Vec<Event>,
    /// The collections the band's instruments point at, by their DLS id.
    pub collections: Vec<[u8; 16]>,
    /// What the segment holds that isn't played, for the log.
    pub unsupported: BTreeSet<String>,
}

pub fn parse(bytes: &[u8]) -> Result<Segment, String> {
    let mut segment = Segment {
        name: String::new(),
        repeats: 0,
        length: 0,
        start: 0,
        loop_start: 0,
        loop_end: 0,
        events: Vec::new(),
        collections: Vec::new(),
        unsupported: BTreeSet::new(),
    };
    let mut header = false;
    for chunk in riff::form(bytes, b"DMSG")? {
        if &chunk.id == b"segh" {
            segment.repeats = riff::u32_at(chunk.body, 0)?;
            segment.length = riff::i32_at(chunk.body, 4)?;
            segment.start = riff::i32_at(chunk.body, 8)?;
            segment.loop_start = riff::i32_at(chunk.body, 12)?;
            segment.loop_end = riff::i32_at(chunk.body, 16)?;
            header = true;
        } else if chunk.is_list(b"UNFO") {
            for info in riff::chunks(chunk.body)? {
                if &info.id == b"UNAM" {
                    let units = info.body.chunks_exact(2).map(|pair| u16::from_le_bytes([pair[0], pair[1]])).take_while(|&unit| unit != 0);
                    segment.name = char::decode_utf16(units).map(|unit| unit.unwrap_or('?')).collect();
                }
            }
        } else if chunk.is_list(b"trkl") {
            for track in riff::chunks(chunk.body)? {
                if track.is_list(b"DMTK") {
                    parse_track(track.body, &mut segment)?;
                } else {
                    segment.unsupported.insert(format!("a {} in the track list", riff::name(&track.id)));
                }
            }
        }
    }
    if !header {
        return Err("a segment without a header".to_string());
    }
    if segment.length <= 0 || !(0..=segment.length).contains(&segment.start) {
        return Err(format!("a segment of {} ticks starting at {}", segment.length, segment.start));
    }
    if segment.loop_start < 0 || segment.loop_start > segment.length || segment.loop_end < 0 || segment.loop_end > segment.length {
        return Err(format!("a loop from {} to {} in a segment of {} ticks", segment.loop_start, segment.loop_end, segment.length));
    }
    segment.events.sort_by_key(|event| (event.time, event.action.rank()));
    Ok(segment)
}

fn parse_track(body: &[u8], segment: &mut Segment) -> Result<(), String> {
    for chunk in riff::chunks(body)? {
        match (&chunk.id, &chunk.kind) {
            (b"trkh", _) => {}
            (b"tetr", _) => {
                for item in riff::items(chunk.body, 12)? {
                    let time = riff::i32_at(item, 0)? as i64;
                    let tempo = riff::f64_at(item, item.len() - 8)?;
                    if !(1.0..=1000.0).contains(&tempo) {
                        return Err(format!("a tempo of {tempo}"));
                    }
                    segment.events.push(Event { time, at: time, action: Action::Tempo(tempo) });
                }
            }
            (b"seqt", _) => {
                for part in riff::chunks(chunk.body)? {
                    match &part.id {
                        b"evtl" => parse_events(part.body, segment)?,
                        b"curl" => parse_curves(part.body, segment)?,
                        _ => {
                            segment.unsupported.insert(format!("sequence chunk {}", riff::name(&part.id)));
                        }
                    }
                }
            }
            (_, b"DMBT") => parse_bands(chunk.body, segment)?,
            // Chords are for styles and patterns, and the time signature for
            // starting on a beat. A sequence track's notes need neither.
            (_, b"cord") | (b"tims", _) => {}
            _ => {
                let id = if chunk.kind == [0; 4] { &chunk.id } else { &chunk.kind };
                segment.unsupported.insert(format!("track {}", riff::name(id)));
            }
        }
    }
    Ok(())
}

/// The channel, or `None` outside the port's one group of 16.
fn channel_of(pchannel: u32, segment: &mut Segment) -> Option<u8> {
    if pchannel < CHANNELS as u32 {
        return Some(pchannel as u8);
    }
    segment.unsupported.insert(format!("performance channel {pchannel}"));
    None
}

/// Whether the synthesizer acts on a controller.
fn known_controller(controller: u8) -> bool {
    matches!(controller, 1 | 6 | 7 | 10 | 11 | 38 | 64 | 100 | 101 | 120 | 121 | 123)
}

fn parse_events(body: &[u8], segment: &mut Segment) -> Result<(), String> {
    for item in riff::items(body, 19)? {
        let time = riff::i32_at(item, 0)? as i64;
        let duration = riff::i32_at(item, 4)?.max(0);
        let pchannel = riff::u32_at(item, 8)?;
        let at = time + riff::i16_at(item, 12)? as i64;
        let (status, first, second) = (riff::u8_at(item, 14)?, riff::u8_at(item, 15)? & 0x7f, riff::u8_at(item, 16)? & 0x7f);
        let Some(channel) = channel_of(pchannel, segment) else { continue };
        let action = match status & 0xf0 {
            0x90 if second > 0 => Action::Note { channel, key: first, velocity: second, duration },
            0xb0 if known_controller(first) => Action::Control { channel, controller: first, value: second },
            0xe0 => Action::Bend { channel, value: first as u16 | (second as u16) << 7 },
            // DLS level 1 connects pressure to nothing.
            0xa0 | 0xd0 => continue,
            0xb0 => {
                segment.unsupported.insert(format!("controller {first}"));
                continue;
            }
            _ => {
                segment.unsupported.insert(format!("MIDI event {status:#x}"));
                continue;
            }
        };
        segment.events.push(Event { time, at, action });
    }
    Ok(())
}

fn parse_curves(body: &[u8], segment: &mut Segment) -> Result<(), String> {
    for item in riff::items(body, 28)? {
        let time = riff::i32_at(item, 0)? as i64;
        let pchannel = riff::u32_at(item, 12)?;
        let at = time + riff::i16_at(item, 16)? as i64;
        let end = riff::i16_at(item, 20)?;
        let (kind, shape, controller) = (riff::u8_at(item, 24)?, riff::u8_at(item, 25)?, riff::u8_at(item, 26)?);
        let Some(channel) = channel_of(pchannel, segment) else { continue };
        let action = match kind {
            CURVE_BEND => Action::Bend { channel, value: end.clamp(0, 0x3fff) as u16 },
            CURVE_CONTROL if known_controller(controller) => Action::Control { channel, controller, value: end.clamp(0, 127) as u8 },
            CURVE_PRESSURE | CURVE_KEY_PRESSURE => continue,
            CURVE_CONTROL => {
                segment.unsupported.insert(format!("controller {controller}"));
                continue;
            }
            _ => {
                segment.unsupported.insert(format!("curve type {kind}"));
                continue;
            }
        };
        if shape != SHAPE_INSTANT {
            segment.unsupported.insert(format!("curve shape {shape} (played as a step)"));
        }
        segment.events.push(Event { time, at, action });
    }
    Ok(())
}

fn parse_bands(body: &[u8], segment: &mut Segment) -> Result<(), String> {
    for list in riff::chunks(body)? {
        if !list.is_list(b"lbdl") {
            continue;
        }
        for band in riff::chunks(list.body)? {
            if !band.is_list(b"lbnd") {
                continue;
            }
            let parts = riff::chunks(band.body)?;
            let mut time = None;
            for part in &parts {
                match &part.id {
                    b"bdih" => time = Some(riff::i32_at(part.body, 0)?),
                    // DirectX 8's header: the logical time, then the physical.
                    b"bd2h" => time = Some(riff::i32_at(part.body, 4)?),
                    _ => {}
                }
            }
            let time = time.ok_or("a band without a time")? as i64;
            for form in parts.iter().filter(|part| part.is_list(b"DMBD")) {
                parse_band(form.body, time, segment)?;
            }
        }
    }
    Ok(())
}

fn parse_band(body: &[u8], time: i64, segment: &mut Segment) -> Result<(), String> {
    for list in riff::chunks(body)? {
        if !list.is_list(b"lbil") {
            continue;
        }
        for instrument in riff::chunks(list.body)? {
            if !instrument.is_list(b"lbin") {
                continue;
            }
            for part in riff::chunks(instrument.body)? {
                if &part.id == b"bins" {
                    parse_instrument(part.body, time, segment)?;
                } else if part.is_list(b"DMRF") {
                    for field in riff::chunks(part.body)? {
                        if &field.id == b"guid" {
                            let guid = riff::guid_at(field.body, 0)?;
                            if !segment.collections.contains(&guid) {
                                segment.collections.push(guid);
                            }
                        }
                    }
                }
            }
        }
    }
    Ok(())
}

fn parse_instrument(body: &[u8], time: i64, segment: &mut Segment) -> Result<(), String> {
    let patch = riff::u32_at(body, 0)?;
    let pchannel = riff::u32_at(body, 24)?;
    let flags = riff::u32_at(body, 28)?;
    let (pan, volume) = (riff::u8_at(body, 32)?, riff::u8_at(body, 33)?);
    let transpose = riff::i16_at(body, 34)?;
    let Some(channel) = channel_of(pchannel, segment) else { return Ok(()) };
    let odd = flags & !(INST_PATCH | INST_BANKSELECT | INST_PAN | INST_VOLUME | INST_TRANSPOSE | INST_HARMLESS);
    if odd != 0 {
        segment.unsupported.insert(format!("band flags {odd:#x}"));
    }
    let has = |flag: u32| flags & flag != 0;
    let bank = if has(INST_BANKSELECT) { (patch >> 8) & 0x7f | ((patch >> 16) & 0x7f) << 8 } else { 0 };
    let preset = Preset {
        patch: has(INST_PATCH).then_some((bank | patch & PATCH_DRUMS, (patch & 0x7f) as u8)),
        volume: has(INST_VOLUME).then_some(volume & 0x7f),
        pan: has(INST_PAN).then_some(pan & 0x7f),
        transpose: has(INST_TRANSPOSE).then_some(transpose),
    };
    segment.events.push(Event { time, at: time, action: Action::Preset { channel, preset } });
    Ok(())
}

/// Synthetic segments for the tests.
#[cfg(test)]
pub mod build {
    use crate::host::dmusic::riff::build::{chunk, list, words};

    pub fn note(time: i32, offset: i16, duration: i32, channel: u32, key: u8, velocity: u8) -> Vec<u8> {
        message(time, offset, duration, channel, [0x90, key, velocity])
    }

    pub fn message(time: i32, offset: i16, duration: i32, channel: u32, bytes: [u8; 3]) -> Vec<u8> {
        let mut item = words(&[time, duration, channel as i32]);
        item.extend(offset.to_le_bytes());
        item.extend(bytes);
        item.resize(20, 0);
        item
    }

    pub fn curve(time: i32, offset: i16, channel: u32, kind: u8, controller: u8, value: i16) -> Vec<u8> {
        let mut item = words(&[time, 1, 0, channel as i32]);
        for value in [offset, 0, value, 0] {
            item.extend(value.to_le_bytes());
        }
        item.extend([kind, 1, controller, 0]);
        item
    }

    pub fn instrument(patch: u32, channel: u32, flags: u32, pan: u8, volume: u8, transpose: i16) -> Vec<u8> {
        let mut body = words(&[patch as i32, 0, 0, 0, 0, 0, channel as i32, flags as i32]);
        body.extend([pan, volume]);
        body.extend(transpose.to_le_bytes());
        body.extend(words(&[0]));
        chunk(b"bins", &body)
    }

    pub struct Piece {
        pub header: [i32; 6],
        pub tempo: f64,
        pub notes: Vec<Vec<u8>>,
        pub curves: Vec<Vec<u8>>,
        pub band_time: i32,
        pub instruments: Vec<Vec<u8>>,
    }

    impl Piece {
        pub fn bytes(&self) -> Vec<u8> {
            let mut tempo = words(&[16, 0, 0]);
            tempo.extend(self.tempo.to_le_bytes());
            let mut events = words(&[20]);
            events.extend(self.notes.concat());
            let mut curves = words(&[28]);
            curves.extend(self.curves.concat());
            let instruments: Vec<Vec<u8>> = self
                .instruments
                .iter()
                .map(|bins| list(b"LIST", b"lbin", &[bins.clone(), list(b"LIST", b"DMRF", &[chunk(b"guid", &[7; 16])])]))
                .collect();
            let band = list(b"RIFF", b"DMBD", &[list(b"LIST", b"lbil", &instruments)]);
            let bands = list(b"RIFF", b"DMBT", &[list(b"LIST", b"lbdl", &[list(b"LIST", b"lbnd", &[chunk(b"bdih", &words(&[self.band_time])), band])])]);
            let sequence = chunk(b"seqt", &[chunk(b"evtl", &events), chunk(b"curl", &curves)].concat());
            let name: Vec<u8> = "test piece\0".encode_utf16().flat_map(|unit| unit.to_le_bytes()).collect();
            list(
                b"RIFF",
                b"DMSG",
                &[
                    chunk(b"segh", &words(&self.header)),
                    list(b"LIST", b"UNFO", &[chunk(b"UNAM", &name)]),
                    list(
                        b"LIST",
                        b"trkl",
                        &[
                            list(b"RIFF", b"DMTK", &[chunk(b"tetr", &tempo)]),
                            list(b"RIFF", b"DMTK", &[sequence]),
                            list(b"RIFF", b"DMTK", &[bands]),
                        ],
                    ),
                ],
            )
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn piece() -> build::Piece {
        build::Piece {
            header: [32767, 4000, 0, 768, 3072, 0],
            tempo: 90.0,
            notes: vec![build::note(768, -96, 384, 3, 60, 100), build::message(0, 5, 0, 2, [0xe0, 0x01, 0x40])],
            curves: vec![build::curve(192, 24, 3, CURVE_CONTROL, 7, 90), build::curve(0, 0, 3, CURVE_PRESSURE, 0, 50)],
            band_time: -1,
            instruments: vec![build::instrument(0x8000_0105, 3, 0xe3, 10, 20, -12)],
        }
    }

    #[test]
    fn tracks_become_events() {
        let segment = parse(&piece().bytes()).unwrap();
        assert_eq!(segment.name, "test piece");
        assert_eq!((segment.repeats, segment.length, segment.start, segment.loop_start, segment.loop_end), (32767, 4000, 0, 768, 3072));
        let found: Vec<(i64, i64, Action)> = segment.events.iter().map(|event| (event.time, event.at, event.action)).collect();
        let preset = Preset { patch: Some((0x8000_0001, 5)), volume: Some(20), pan: Some(10), transpose: Some(-12) };
        assert_eq!(
            found,
            vec![
                (-1, -1, Action::Preset { channel: 3, preset }),
                (0, 0, Action::Tempo(90.0)),
                (0, 5, Action::Bend { channel: 2, value: 0x2001 }),
                (192, 216, Action::Control { channel: 3, controller: 7, value: 90 }),
                (768, 672, Action::Note { channel: 3, key: 60, velocity: 100, duration: 384 }),
            ]
        );
        assert_eq!(segment.collections, vec![[7; 16]]);
        assert!(segment.unsupported.is_empty(), "{:?}", segment.unsupported);
    }

    #[test]
    fn a_band_sets_only_what_its_flags_say() {
        let mut piece = piece();
        piece.instruments = vec![build::instrument(0x0002_0304, 1, 0x1, 9, 9, 9)];
        let segment = parse(&piece.bytes()).unwrap();
        let preset = Preset { patch: Some((0, 4)), volume: None, pan: None, transpose: None };
        assert!(segment.events.iter().any(|event| event.action == Action::Preset { channel: 1, preset }));
    }

    #[test]
    fn what_is_not_played_is_listed() {
        let mut piece = piece();
        piece.notes.push(build::message(0, 0, 0, 2, [0xb0, 91, 50]));
        piece.notes.push(build::message(0, 0, 0, 2, [0xc0, 3, 0]));
        piece.notes.push(build::note(0, 0, 10, 16, 60, 100));
        let listed = parse(&piece.bytes()).unwrap().unsupported;
        for wanted in ["controller 91", "MIDI event 0xc0", "performance channel 16"] {
            assert!(listed.contains(wanted), "{wanted} in {listed:?}");
        }
    }

    #[test]
    fn truncated_segments_are_refused() {
        let file = piece().bytes();
        for length in 0..file.len() {
            assert!(parse(&file[..length]).is_err(), "cut to {length} bytes");
        }
    }

    #[test]
    fn corrupt_segments_dont_panic() {
        let file = piece().bytes();
        for at in 0..file.len() {
            for value in [0x00, 0x7f, 0xff] {
                let mut broken = file.clone();
                broken[at] = value;
                let _ = parse(&broken);
            }
        }
        for header in [[0, 0, 0, 0, 0, 0], [0, 100, 200, 0, 0, 0], [0, 100, 0, 0, 101, 0], [0, 100, 0, -1, 0, 0]] {
            assert!(parse(&build::Piece { header, ..piece() }.bytes()).is_err(), "{header:?}");
        }
        assert!(parse(&build::Piece { tempo: f64::NAN, ..piece() }.bytes()).is_err());
    }
}
