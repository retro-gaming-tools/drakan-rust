//! A DLS level 1 instrument collection (`RIFF DLS `): instruments, regions,
//! articulation and waves in PCM or Microsoft ADPCM.
//!
//! The structures are those of the SDK's `dls1.h` (read in mingw-w64's copy),
//! and units and defaults those of the DLS level 1 specification.

use super::riff;
use std::collections::BTreeSet;
use std::sync::Arc;

const DRUMS: u32 = 0x8000_0000;
const NON_EXCLUSIVE: u16 = 1;
const FORMAT_PCM: u16 = 1;
const FORMAT_MS_ADPCM: u16 = 2;
/// A time in timecents that means no time at all.
const NO_TIME: i32 = i32::MIN;

pub struct Wave {
    pub rate: f64,
    pub samples: Vec<f32>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Loop {
    pub start: f64,
    pub length: f64,
}

/// A time in timecents, with what velocity and key add to it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Time {
    base: i32,
    by_velocity: i32,
    by_key: i32,
}

impl Time {
    const NONE: Time = Time { base: NO_TIME, by_velocity: 0, by_key: 0 };

    pub fn seconds(&self, velocity: u8, key: u8) -> f64 {
        if self.base == NO_TIME {
            return 0.0;
        }
        let scaled = self.base as f64 + self.by_velocity as f64 * velocity as f64 / 128.0 + self.by_key as f64 * key as f64 / 128.0;
        2f64.powf((scaled / 65536.0 / 1200.0).clamp(-30.0, 8.0))
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Envelope {
    pub attack: Time,
    pub decay: Time,
    /// From 0 to 1.
    pub sustain: f64,
    pub release: Time,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Articulation {
    pub volume: Envelope,
    pub modulation: Envelope,
    /// Hertz, and seconds before it starts.
    pub lfo_rate: f64,
    pub lfo_delay: f64,
    /// Cents.
    pub pitch: f64,
    pub lfo_to_pitch: f64,
    pub wheel_lfo_to_pitch: f64,
    pub modulation_to_pitch: f64,
    /// Decibels.
    pub gain: f64,
    pub lfo_to_gain: f64,
    pub wheel_lfo_to_gain: f64,
    /// From -0.5 (left) to 0.5.
    pub pan: f64,
}

impl Default for Articulation {
    fn default() -> Articulation {
        let envelope = Envelope { attack: Time::NONE, decay: Time::NONE, sustain: 1.0, release: Time::NONE };
        Articulation {
            volume: envelope,
            modulation: envelope,
            lfo_rate: 5.0,
            lfo_delay: 0.01,
            pitch: 0.0,
            lfo_to_pitch: 0.0,
            wheel_lfo_to_pitch: 0.0,
            modulation_to_pitch: 0.0,
            gain: 0.0,
            lfo_to_gain: 0.0,
            wheel_lfo_to_gain: 0.0,
            pan: 0.0,
        }
    }
}

pub struct Region {
    pub keys: (u16, u16),
    pub velocities: (u16, u16),
    pub group: u16,
    pub exclusive: bool,
    pub unity: f64,
    /// Cents.
    pub fine: f64,
    /// Decibels.
    pub gain: f64,
    pub looped: Option<Loop>,
    pub wave: Arc<Wave>,
    pub articulation: Articulation,
}

pub struct Instrument {
    pub bank: u32,
    pub program: u8,
    pub regions: Vec<Arc<Region>>,
}

impl Instrument {
    pub fn region(&self, key: u8, velocity: u8) -> Option<&Arc<Region>> {
        let within = |(low, high): (u16, u16), value: u8| (low..=high).contains(&(value as u16));
        self.regions.iter().find(|region| within(region.keys, key) && within(region.velocities, velocity))
    }
}

pub struct Collection {
    pub guid: Option<[u8; 16]>,
    pub instruments: Vec<Arc<Instrument>>,
    pub unsupported: BTreeSet<String>,
}

impl Collection {
    pub fn instrument(&self, bank: u32, program: u8) -> Option<&Arc<Instrument>> {
        self.instruments.iter().find(|one| one.bank == bank && one.program == program)
    }
}

/// `wsmp`: how a wave is pitched, attenuated and looped.
#[derive(Clone, Copy)]
struct Sampler {
    unity: u16,
    fine: i16,
    gain: i32,
    looped: Option<(u32, u32)>,
}

const PLAIN: Sampler = Sampler { unity: 60, fine: 0, gain: 0, looped: None };

struct PoolWave {
    /// Where its list starts in the wave pool, as the cue table gives it.
    offset: u32,
    sampler: Sampler,
    wave: Arc<Wave>,
}

pub fn parse(bytes: &[u8]) -> Result<Collection, String> {
    let chunks = riff::form(bytes, b"DLS ")?;
    let mut collection = Collection { guid: None, instruments: Vec::new(), unsupported: BTreeSet::new() };
    let (mut cues, mut waves) = (None, Vec::new());
    let (mut has_header, mut has_instruments, mut has_pool) = (false, false, false);
    for chunk in &chunks {
        match &chunk.id {
            b"dlid" => collection.guid = Some(riff::guid_at(chunk.body, 0)?),
            b"colh" => {
                riff::u32_at(chunk.body, 0)?;
                has_header = true;
            }
            b"ptbl" => cues = Some(parse_cues(chunk.body)?),
            _ if chunk.is_list(b"wvpl") => {
                waves = parse_pool(chunk.body, &mut collection.unsupported)?;
                has_pool = true;
            }
            _ => has_instruments |= chunk.is_list(b"lins"),
        }
    }
    if !has_header || !has_instruments || !has_pool {
        return Err("a collection without its header, instruments or waves".to_string());
    }
    let cues = cues.ok_or("a collection without a cue table")?;
    for chunk in chunks.iter().filter(|chunk| chunk.is_list(b"lins")) {
        for instrument in riff::chunks(chunk.body)? {
            if instrument.is_list(b"ins ") {
                let parsed = parse_instrument(instrument.body, &cues, &waves, &mut collection.unsupported)?;
                collection.instruments.push(Arc::new(parsed));
            }
        }
    }
    Ok(collection)
}

fn parse_cues(body: &[u8]) -> Result<Vec<u32>, String> {
    let header = riff::u32_at(body, 0)? as usize;
    let count = riff::u32_at(body, 4)? as usize;
    if header < 8 || header > body.len() || count > (body.len() - header) / 4 {
        return Err("a broken cue table".to_string());
    }
    (0..count).map(|index| riff::u32_at(body, header + index * 4)).collect()
}

fn parse_pool(body: &[u8], unsupported: &mut BTreeSet<String>) -> Result<Vec<PoolWave>, String> {
    let mut waves = Vec::new();
    let mut offset = 0usize;
    for chunk in riff::chunks(body)? {
        // A list's type is part of its size.
        let size = chunk.body.len() + if &chunk.id == b"LIST" || &chunk.id == b"RIFF" { 4 } else { 0 };
        if chunk.is_list(b"wave") {
            let (mut format, mut data, mut sampler) = (None, None, PLAIN);
            for part in riff::chunks(chunk.body)? {
                match &part.id {
                    b"fmt " => format = Some(part.body),
                    b"data" => data = Some(part.body),
                    b"wsmp" => sampler = parse_sampler(part.body, unsupported)?,
                    // Names, cue labels, and the format before it was compressed.
                    _ => {}
                }
            }
            let wave = decode(format.ok_or("a wave without a format")?, data.ok_or("a wave without data")?)?;
            waves.push(PoolWave { offset: offset as u32, sampler, wave: Arc::new(wave) });
        }
        offset += 8 + size + (size & 1);
    }
    Ok(waves)
}

fn parse_sampler(body: &[u8], unsupported: &mut BTreeSet<String>) -> Result<Sampler, String> {
    let header = riff::u32_at(body, 0)? as usize;
    let unity = riff::u16_at(body, 4)?;
    if header < 20 || header > body.len() || unity > 127 {
        return Err("a broken wave sample chunk".to_string());
    }
    let mut sampler = Sampler { unity, fine: riff::i16_at(body, 6)?, gain: riff::i32_at(body, 8)?, looped: None };
    let count = riff::u32_at(body, 16)?;
    if count > 0 {
        let kind = riff::u32_at(body, header + 4)?;
        let (start, length) = (riff::u32_at(body, header + 8)?, riff::u32_at(body, header + 12)?);
        if kind != 0 {
            unsupported.insert(format!("loop type {kind}"));
        } else if length > 0 {
            sampler.looped = Some((start, length));
        }
        if count > 1 {
            unsupported.insert(format!("{count} loops in one wave"));
        }
    }
    Ok(sampler)
}

fn decode(format: &[u8], data: &[u8]) -> Result<Wave, String> {
    let tag = riff::u16_at(format, 0)?;
    let channels = riff::u16_at(format, 2)?;
    let rate = riff::u32_at(format, 4)?;
    let align = riff::u16_at(format, 12)? as usize;
    let bits = riff::u16_at(format, 14)?;
    if channels != 1 {
        return Err(format!("a wave of {channels} channels, where DLS level 1 has one"));
    }
    if !(1000..=192_000).contains(&rate) {
        return Err(format!("a wave at {rate} Hz"));
    }
    let samples = match (tag, bits) {
        (FORMAT_PCM, 8) => data.iter().map(|&byte| (byte as f32 - 128.0) / 128.0).collect(),
        (FORMAT_PCM, 16) if data.len() % 2 == 0 => {
            data.chunks_exact(2).map(|pair| i16::from_le_bytes([pair[0], pair[1]]) as f32 / 32768.0).collect()
        }
        (FORMAT_MS_ADPCM, 4) => decode_adpcm(format, data, align)?,
        _ => return Err(format!("a wave in format {tag} with {bits} bits")),
    };
    Ok(Wave { rate: rate as f64, samples })
}

/// Microsoft ADPCM, mono, from the format's published description: a block
/// starts with the predictor, the step and two samples, and each nibble
/// after that corrects the prediction from the two samples before it.
fn decode_adpcm(format: &[u8], data: &[u8], align: usize) -> Result<Vec<f32>, String> {
    const ADAPT: [i64; 16] = [230, 230, 230, 230, 307, 409, 512, 614, 768, 614, 512, 409, 307, 230, 230, 230];
    const HEADER: usize = 7;
    let per_block = riff::u16_at(format, 18)? as usize;
    let count = riff::u16_at(format, 20)? as usize;
    if align < HEADER || per_block < 2 || per_block > 2 + (align - HEADER) * 2 {
        return Err("broken ADPCM block sizes".to_string());
    }
    let mut coefficients = Vec::new();
    for index in 0..count {
        coefficients.push((riff::i16_at(format, 22 + index * 4)? as i64, riff::i16_at(format, 24 + index * 4)? as i64));
    }
    let mut samples = Vec::new();
    for block in data.chunks(align) {
        if block.len() < HEADER {
            break;
        }
        let &(first, second) = coefficients.get(block[0] as usize).ok_or("an ADPCM predictor out of range")?;
        let mut step = riff::i16_at(block, 1)? as i64;
        let mut last = riff::i16_at(block, 3)? as i64;
        let mut before = riff::i16_at(block, 5)? as i64;
        samples.push(before as f32 / 32768.0);
        samples.push(last as f32 / 32768.0);
        let nibbles = block[HEADER..].iter().flat_map(|&byte| [byte >> 4, byte & 0xf]);
        for nibble in nibbles.take(per_block - 2) {
            let signed = if nibble >= 8 { nibble as i64 - 16 } else { nibble as i64 };
            let predicted = (last * first + before * second) >> 8;
            let sample = (predicted + signed * step).clamp(-32768, 32767);
            step = ((ADAPT[nibble as usize] * step) >> 8).clamp(16, i32::MAX as i64);
            before = last;
            last = sample;
            samples.push(sample as f32 / 32768.0);
        }
    }
    Ok(samples)
}

fn parse_instrument(body: &[u8], cues: &[u32], waves: &[PoolWave], unsupported: &mut BTreeSet<String>) -> Result<Instrument, String> {
    let chunks = riff::chunks(body)?;
    let header = chunks.iter().find(|chunk| &chunk.id == b"insh").ok_or("an instrument without a header")?;
    let bank = riff::u32_at(header.body, 4)? & (DRUMS | 0x7f7f);
    let program = (riff::u32_at(header.body, 8)? & 0x7f) as u8;
    let mut global = Articulation::default();
    for chunk in chunks.iter().filter(|chunk| chunk.is_list(b"lart")) {
        global = parse_articulation(chunk.body, unsupported)?;
    }
    let mut regions = Vec::new();
    for list in chunks.iter().filter(|chunk| chunk.is_list(b"lrgn")) {
        for region in riff::chunks(list.body)? {
            if region.is_list(b"rgn ") {
                regions.push(Arc::new(parse_region(region.body, global, cues, waves, unsupported)?));
            } else if region.is_list(b"rgn2") {
                unsupported.insert("DLS level 2 regions".to_string());
            }
        }
    }
    Ok(Instrument { bank, program, regions })
}

fn parse_region(
    body: &[u8],
    global: Articulation,
    cues: &[u32],
    waves: &[PoolWave],
    unsupported: &mut BTreeSet<String>,
) -> Result<Region, String> {
    let (mut header, mut sampler, mut link, mut articulation) = (None, None, None, global);
    for chunk in riff::chunks(body)? {
        match &chunk.id {
            b"rgnh" => header = Some(chunk.body),
            b"wsmp" => sampler = Some(parse_sampler(chunk.body, unsupported)?),
            b"wlnk" => link = Some(riff::u32_at(chunk.body, 8)?),
            // A region's own articulation replaces the instrument's.
            _ if chunk.is_list(b"lart") => articulation = parse_articulation(chunk.body, unsupported)?,
            _ => {}
        }
    }
    let header = header.ok_or("a region without a header")?;
    let keys = (riff::u16_at(header, 0)?, riff::u16_at(header, 2)?);
    let velocities = (riff::u16_at(header, 4)?, riff::u16_at(header, 6)?);
    let (options, group) = (riff::u16_at(header, 8)?, riff::u16_at(header, 10)?);
    let cue = *cues.get(link.ok_or("a region without a wave")? as usize).ok_or("a region's wave isn't in the cue table")?;
    let pooled = waves.iter().find(|wave| wave.offset == cue).ok_or("a cue points at no wave")?;
    let sampler = sampler.unwrap_or(pooled.sampler);
    let size = pooled.wave.samples.len() as u64;
    let looped = sampler.looped.and_then(|(start, length)| {
        // 15 of Drakan's loops end past the decoded wave: 14 by one sample,
        // one by two, which is a byte of ADPCM. The player holds the last
        // sample for them, which keeps the loop's period.
        let end = start as u64 + length as u64;
        if end > size + 2 || start as u64 >= size {
            unsupported.insert(format!("a loop {start}+{length} outside its wave of {size} samples"));
            return None;
        }
        Some(Loop { start: start as f64, length: length as f64 })
    });
    Ok(Region {
        keys,
        // DLS level 1 has no velocity ranges, and files write 0 to 0 for them.
        velocities: if velocities.1 == 0 { (0, 127) } else { velocities },
        group,
        exclusive: options & NON_EXCLUSIVE == 0,
        unity: sampler.unity as f64,
        fine: sampler.fine as f64,
        gain: sampler.gain as f64 / 655_360.0,
        looped,
        wave: pooled.wave.clone(),
        articulation,
    })
}

// Connection sources and destinations.
const SRC_NONE: u16 = 0;
const SRC_LFO: u16 = 1;
const SRC_VELOCITY: u16 = 2;
const SRC_KEY: u16 = 3;
const SRC_EG2: u16 = 5;
const SRC_MOD_WHEEL: u16 = 0x81;
const DST_GAIN: u16 = 1;
const DST_PITCH: u16 = 3;
const DST_PAN: u16 = 4;

fn parse_articulation(body: &[u8], unsupported: &mut BTreeSet<String>) -> Result<Articulation, String> {
    let mut result = Articulation::default();
    for chunk in riff::chunks(body)? {
        if &chunk.id != b"art1" {
            unsupported.insert(format!("articulation {}", riff::name(&chunk.id)));
            continue;
        }
        let header = riff::u32_at(chunk.body, 0)? as usize;
        let count = riff::u32_at(chunk.body, 4)? as usize;
        if header < 8 || header > chunk.body.len() || count > (chunk.body.len() - header) / 12 {
            return Err("a broken articulation".to_string());
        }
        for connection in chunk.body[header..].chunks_exact(12).take(count) {
            let source = riff::u16_at(connection, 0)?;
            let control = riff::u16_at(connection, 2)?;
            let destination = riff::u16_at(connection, 4)?;
            let scale = riff::i32_at(connection, 8)?;
            connect(&mut result, (source, control, destination), scale, unsupported);
        }
    }
    Ok(result)
}

fn connect(to: &mut Articulation, route: (u16, u16, u16), scale: i32, unsupported: &mut BTreeSet<String>) {
    let units = scale as f64 / 65536.0;
    let decibels = scale as f64 / 655_360.0;
    let absolute_hertz = || 440.0 * 2f64.powf((units.clamp(-32768.0, 16000.0) - 6900.0) / 1200.0);
    let fraction = (units / 1000.0).clamp(0.0, 1.0);
    let time = |base| Time { base, ..Time::NONE };
    match route {
        (SRC_NONE, 0, 0x206) => to.volume.attack.base = scale,
        (SRC_NONE, 0, 0x207) => to.volume.decay.base = scale,
        (SRC_NONE, 0, 0x209) => to.volume.release.base = scale,
        (SRC_NONE, 0, 0x20a) => to.volume.sustain = fraction,
        (SRC_VELOCITY, 0, 0x206) => to.volume.attack.by_velocity = scale,
        (SRC_KEY, 0, 0x207) => to.volume.decay.by_key = scale,
        (SRC_NONE, 0, 0x30a) => to.modulation.attack.base = scale,
        (SRC_NONE, 0, 0x30b) => to.modulation.decay.base = scale,
        (SRC_NONE, 0, 0x30d) => to.modulation.release.base = scale,
        (SRC_NONE, 0, 0x30e) => to.modulation.sustain = fraction,
        (SRC_VELOCITY, 0, 0x30a) => to.modulation.attack.by_velocity = scale,
        (SRC_KEY, 0, 0x30b) => to.modulation.decay.by_key = scale,
        (SRC_NONE, 0, 0x104) => to.lfo_rate = absolute_hertz(),
        (SRC_NONE, 0, 0x105) => to.lfo_delay = time(scale).seconds(0, 0),
        (SRC_NONE, 0, DST_PITCH) => to.pitch = units,
        (SRC_LFO, 0, DST_PITCH) => to.lfo_to_pitch = units,
        (SRC_LFO, SRC_MOD_WHEEL, DST_PITCH) => to.wheel_lfo_to_pitch = units,
        (SRC_EG2, 0, DST_PITCH) => to.modulation_to_pitch = units,
        (SRC_NONE, 0, DST_GAIN) => to.gain = decibels,
        (SRC_LFO, 0, DST_GAIN) => to.lfo_to_gain = decibels,
        (SRC_LFO, SRC_MOD_WHEEL, DST_GAIN) => to.wheel_lfo_to_gain = decibels,
        (SRC_NONE, 0, DST_PAN) => to.pan = (units / 1000.0).clamp(-0.5, 0.5),
        (source, control, destination) => {
            unsupported.insert(format!("articulation connection {source:#x}/{control:#x} to {destination:#x}"));
        }
    }
}

/// Synthetic collections for the tests.
#[cfg(test)]
pub mod build {
    use crate::host::dmusic::riff::build::{chunk, list, words};

    pub fn pcm_format(rate: i32) -> Vec<u8> {
        let mut body = vec![1, 0, 1, 0];
        body.extend(words(&[rate, rate * 2]));
        body.extend([2, 0, 16, 0]);
        body
    }

    /// Bank 1, program 5: the whole keyboard on one wave with unity key 69.
    pub fn collection(format: &[u8], data: &[u8], looped: Option<(i32, i32)>, connections: &[(u16, u16, u16, i32)]) -> Vec<u8> {
        let mut sampler = words(&[20]);
        sampler.extend([69, 0, 0, 0]);
        sampler.extend(words(&[0, 0, looped.is_some() as i32]));
        if let Some((start, length)) = looped {
            sampler.extend(words(&[16, 0, start, length]));
        }
        let mut articulation = words(&[8, connections.len() as i32]);
        for &(source, control, destination, scale) in connections {
            for value in [source, control, destination, 0] {
                articulation.extend(value.to_le_bytes());
            }
            articulation.extend(scale.to_le_bytes());
        }
        let region = list(
            b"LIST",
            b"rgn ",
            &[
                chunk(b"rgnh", &[0, 0, 127, 0, 0, 0, 0, 0, 1, 0, 0, 0]),
                chunk(b"wsmp", &sampler),
                chunk(b"wlnk", &words(&[0, 1, 0])),
            ],
        );
        let instrument = list(
            b"LIST",
            b"ins ",
            &[
                chunk(b"insh", &words(&[1, 1, 5])),
                list(b"LIST", b"lrgn", &[region]),
                list(b"LIST", b"lart", &[chunk(b"art1", &articulation)]),
            ],
        );
        let wave = list(b"LIST", b"wave", &[chunk(b"fmt ", format), chunk(b"data", data)]);
        list(
            b"RIFF",
            b"DLS ",
            &[
                chunk(b"dlid", &[7; 16]),
                chunk(b"colh", &words(&[1])),
                list(b"LIST", b"lins", &[instrument]),
                chunk(b"ptbl", &words(&[8, 1, 0])),
                list(b"LIST", b"wvpl", &[wave]),
            ],
        )
    }

    pub fn adpcm_format(per_block: u16, align: u16) -> Vec<u8> {
        let mut body = vec![2, 0, 1, 0];
        body.extend(words(&[22_050, 11_025]));
        for value in [align, 4, 32, per_block, 2] {
            body.extend(value.to_le_bytes());
        }
        for value in [256i16, 0, 512, -256] {
            body.extend(value.to_le_bytes());
        }
        body
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn instruments_regions_and_articulation() {
        let connections = [
            (0, 0, 0x206, -1200 * 65536),
            (2, 0, 0x206, -1200 * 65536),
            (0, 0, 0x209, 1200 * 65536),
            (0, 0, 0x20a, 250 * 65536),
            (1, 0, 3, 9 * 65536),
            (0, 0, 4, -500 * 65536),
        ];
        let file = build::collection(&build::pcm_format(22_050), &[0; 64], Some((4, 28)), &connections);
        let collection = parse(&file).unwrap();
        assert_eq!(collection.guid, Some([7; 16]));
        assert!(collection.instrument(1, 4).is_none() && collection.instrument(0, 5).is_none());
        let region = collection.instrument(1, 5).unwrap().region(0, 100).unwrap();
        assert_eq!((region.unity, region.exclusive, region.wave.samples.len()), (69.0, false, 32));
        assert_eq!(region.looped, Some(Loop { start: 4.0, length: 28.0 }));
        let art = &region.articulation;
        assert!((art.volume.attack.seconds(0, 60) - 0.5).abs() < 1e-9);
        assert!((art.volume.attack.seconds(64, 60) - 0.5 / 2f64.sqrt()).abs() < 1e-9);
        assert!((art.volume.release.seconds(0, 0) - 2.0).abs() < 1e-9);
        assert_eq!((art.volume.decay.seconds(0, 0), art.volume.sustain, art.lfo_to_pitch, art.pan), (0.0, 0.25, 9.0, -0.5));
        assert!(collection.unsupported.is_empty(), "{:?}", collection.unsupported);
    }

    #[test]
    fn a_loop_may_end_two_samples_late() {
        let late = parse(&build::collection(&build::pcm_format(22_050), &[0; 64], Some((4, 30)), &[])).unwrap();
        assert!(late.instruments[0].regions[0].looped.is_some());
        let outside = parse(&build::collection(&build::pcm_format(22_050), &[0; 64], Some((4, 31)), &[])).unwrap();
        assert!(outside.instruments[0].regions[0].looped.is_none() && !outside.unsupported.is_empty());
    }

    #[test]
    fn adpcm_is_decoded() {
        let format = build::adpcm_format(6, 9);
        // Predictor 0 (the sample before), step 16, then nibbles 1, -1, 2, 0.
        let block = [0u8, 16, 0, 100, 0, 50, 0, 0x1f, 0x20];
        let wave = decode(&format, &block).unwrap();
        let decoded: Vec<i32> = wave.samples.iter().map(|&sample| (sample * 32768.0) as i32).collect();
        // The step stays at its floor of 16.
        assert_eq!(decoded, [50, 100, 116, 100, 132, 132]);
        let clipped = decode(&format, &[0u8, 0xff, 0x7f, 0xff, 0x7f, 0, 0, 0x77, 0x88]).unwrap();
        assert!(clipped.samples.iter().all(|sample| (-1.0..=1.0).contains(sample)));
        assert!(decode(&format, &[2, 16, 0, 0, 0, 0, 0, 0, 0]).is_err(), "predictor 2 of 2");
        assert!(decode(&format[..24], &block).is_err(), "coefficients cut short");
        assert!(decode(&build::adpcm_format(7, 9), &block).is_err(), "more samples than fit");
    }

    #[test]
    fn unknown_connections_are_listed() {
        let collection = parse(&build::collection(&build::pcm_format(22_050), &[0; 8], None, &[(0x87, 0, 3, 5)])).unwrap();
        assert_eq!(collection.unsupported.len(), 1);
    }

    #[test]
    fn truncated_collections_are_refused() {
        let file = build::collection(&build::adpcm_format(6, 9), &[0; 18], Some((2, 4)), &[(0, 0, 0x209, 65536)]);
        for length in 0..file.len() {
            assert!(parse(&file[..length]).is_err(), "cut to {length} bytes");
        }
    }

    #[test]
    fn corrupt_collections_dont_panic() {
        let file = build::collection(&build::adpcm_format(6, 9), &[0; 18], Some((2, 4)), &[(0, 0, 0x209, 65536)]);
        for at in 0..file.len() {
            for value in [0x00, 0x7f, 0xff] {
                let mut broken = file.clone();
                broken[at] = value;
                let _ = parse(&broken);
            }
        }
    }
}
