//! A DLS level 1 wavetable synthesizer, 16 channels, at the rate and with
//! the voice count of the Microsoft synthesizer's default port.
//!
//! The rules are the DLS level 1 specification's: concave 40 log(127/x)
//! attenuation for velocity, volume and expression, envelopes linear in
//! amplitude rising and in decibels falling, 96 dB to silence. The 22050 Hz
//! and 32 voices are the defaults Wine's dmsynth uses for the native
//! synthesizer (facts only: no code from it).
//!
//! The absolute level is an estimate: the native synthesizer's 6 dB boost,
//! and no more gain than that for a voice (from Wine's dmsynth too). With it
//! the menu's and the cut-scene's pieces are within 1 dB of the gameplay
//! recording at the default Music Volume, if it was recorded at that. Nothing
//! is clipped here: the game's volume comes after (output.rs).

use super::dls::{Instrument, Region};
use super::reverb::Reverb;
use super::segment::CHANNELS;
use std::f64::consts::TAU;
use std::sync::Arc;

pub const RATE: f64 = 22_050.0;
pub const VOICES: usize = 32;
/// In decibels over the wave: what every voice gets, and the most one gets.
const BOOST: f64 = 6.0;
const SILENCE: f64 = 96.0;
/// Envelopes and modulation are worked out this often, and glide between.
const CONTROL_FRAMES: usize = 32;
/// The shortest release, and the fade of a voice that's taken away.
const SHORTEST_RELEASE: f64 = 0.01;
const CUT_SECONDS: f64 = 0.015;
const BEND_CENTRE: f64 = 8192.0;
const UNSELECTED: u8 = 0x7f;

#[derive(Clone, Copy)]
pub struct Channel {
    pub patch: (u32, u8),
    pub transpose: i32,
    pub volume: u8,
    pub pan: u8,
    expression: u8,
    wheel: u8,
    sustain: bool,
    bend: u16,
    parameter: (u8, u8),
    bend_range: (u8, u8),
}

impl Default for Channel {
    fn default() -> Channel {
        Channel {
            patch: (0, 0),
            transpose: 0,
            volume: 100,
            pan: 64,
            expression: 127,
            wheel: 0,
            sustain: false,
            bend: BEND_CENTRE as u16,
            parameter: (UNSELECTED, UNSELECTED),
            bend_range: (2, 0),
        }
    }
}

struct Voice {
    region: Arc<Region>,
    instrument: Arc<Instrument>,
    id: u64,
    channel: usize,
    key: u8,
    velocity_gain: f64,
    position: f64,
    age: f64,
    attack: f64,
    decay: f64,
    release: f64,
    modulation: (f64, f64, f64),
    /// Seconds into the note, and what the two envelopes stood at, when it was released.
    released: Option<(f64, f64, f64)>,
    /// The key is up and the sustain pedal holds the note.
    pedalled: bool,
    /// Frames left of a quick fade, of a voice taken away.
    cut: Option<(usize, usize)>,
    gains: Option<(f32, f32)>,
    /// Its loudness without the attack, for choosing which voice to give up.
    level: f64,
    done: bool,
}

fn concave(value: u8) -> f64 {
    if value == 0 {
        // Off, whatever else is added.
        f64::NEG_INFINITY
    } else {
        (40.0 * (value.min(127) as f64 / 127.0).log10()).max(-SILENCE)
    }
}

fn amplitude(decibels: f64) -> f64 {
    if decibels <= -SILENCE {
        0.0
    } else {
        10f64.powf(decibels / 20.0)
    }
}

impl Voice {
    /// The volume envelope in decibels, as (with the attack, without it).
    fn envelope(&self) -> (f64, f64) {
        if let Some((when, from, _)) = self.released {
            let now = (from - SILENCE * (self.age - when) / self.release).max(-SILENCE);
            return (now, now);
        }
        if self.age < self.attack {
            let rise = self.age / self.attack;
            return (if rise > 0.0 { (20.0 * rise.log10()).max(-SILENCE) } else { -SILENCE }, 0.0);
        }
        let floor = -(1.0 - self.region.articulation.volume.sustain) * SILENCE;
        let now = if self.decay > 0.0 { (-SILENCE * (self.age - self.attack) / self.decay).max(floor) } else { floor };
        (now, now)
    }

    /// The pitch envelope, from 0 to 1.
    fn modulation(&self) -> f64 {
        let (attack, decay, release) = self.modulation;
        if let Some((when, _, from)) = self.released {
            return if release > 0.0 { (from - (self.age - when) / release).max(0.0) } else { 0.0 };
        }
        if self.age < attack {
            return self.age / attack;
        }
        let sustain = self.region.articulation.modulation.sustain;
        if decay > 0.0 { (1.0 - (self.age - attack) / decay).max(sustain) } else { sustain }
    }

    fn let_go(&mut self) {
        if self.released.is_none() {
            self.released = Some((self.age, self.envelope().0, self.modulation()));
        }
        self.pedalled = false;
    }

    fn take_away(&mut self) {
        if self.cut.is_none() {
            let frames = (CUT_SECONDS * RATE) as usize;
            self.cut = Some((frames, frames));
        }
    }

    fn mix(&mut self, channel: &Channel, out: &mut [f32]) {
        let (envelope, held) = self.envelope();
        if envelope <= -SILENCE && (self.age >= self.attack || self.released.is_some()) {
            self.done = true;
            return;
        }
        let region = self.region.clone();
        let art = &region.articulation;
        let lfo_time = self.age - art.lfo_delay;
        let lfo = if lfo_time > 0.0 { (TAU * art.lfo_rate * lfo_time).sin() } else { 0.0 };
        let wheel = channel.wheel as f64 / 128.0;
        let bend_range = channel.bend_range.0 as f64 * 100.0 + channel.bend_range.1 as f64;
        let cents = (self.key as f64 - region.unity) * 100.0
            + region.fine
            + art.pitch
            + (channel.bend as f64 - BEND_CENTRE) / BEND_CENTRE * bend_range
            + lfo * (art.lfo_to_pitch + wheel * art.wheel_lfo_to_pitch)
            + self.modulation() * art.modulation_to_pitch;
        let step = region.wave.rate / RATE * 2f64.powf(cents.clamp(-12_000.0, 12_000.0) / 1200.0);

        let steady = region.gain
            + art.gain
            + BOOST
            + self.velocity_gain
            + concave(channel.volume)
            + concave(channel.expression)
            + lfo * (art.lfo_to_gain + wheel * art.wheel_lfo_to_gain);
        let gain = amplitude((steady + envelope).min(BOOST));
        self.level = steady + held;
        let place = if channel.pan == 64 { 0.5 } else { channel.pan as f64 / 127.0 };
        let place = (place + art.pan).clamp(0.0, 1.0);
        let to = ((gain * (1.0 - place).sqrt()) as f32, (gain * place.sqrt()) as f32);
        let from = self.gains.replace(to).unwrap_or(to);

        let frames = out.len() / 2;
        let change = ((to.0 - from.0) / frames as f32, (to.1 - from.1) / frames as f32);
        let samples = &region.wave.samples;
        let (mut left, mut right) = from;
        for pair in out.chunks_exact_mut(2) {
            if let Some(looped) = region.looped {
                let end = looped.start + looped.length;
                if self.position >= end {
                    self.position = looped.start + (self.position - looped.start) % looped.length;
                }
            }
            let whole = self.position as usize;
            let last = samples.len().saturating_sub(1);
            if samples.is_empty() || (region.looped.is_none() && whole > last) {
                self.done = true;
                return;
            }
            let mut following = whole + 1;
            if let Some(looped) = region.looped {
                if following as f64 >= looped.start + looped.length {
                    following = looped.start as usize;
                }
            }
            let here = samples[whole.min(last)];
            let next = samples[following.min(last)];
            let mut sample = here + (next - here) * (self.position - whole as f64) as f32;
            if let Some((remaining, total)) = self.cut.as_mut() {
                if *remaining == 0 {
                    self.done = true;
                    return;
                }
                sample *= *remaining as f32 / *total as f32;
                *remaining -= 1;
            }
            pair[0] += sample * left;
            pair[1] += sample * right;
            left += change.0;
            right += change.1;
            self.position += step;
        }
        self.age += frames as f64 / RATE;
    }
}

pub struct Synth {
    pub channels: [Channel; CHANNELS],
    voices: Vec<Voice>,
    reverb: Reverb,
    /// Frames since anything sounded, until the room has died away.
    quiet: usize,
}

impl Synth {
    pub fn new() -> Synth {
        Synth { channels: [Channel::default(); CHANNELS], voices: Vec::new(), reverb: Reverb::new(RATE), quiet: usize::MAX }
    }

    pub fn note_on(&mut self, channel: usize, instrument: &Arc<Instrument>, key: u8, velocity: u8, id: u64) {
        let Some(region) = instrument.region(key, velocity) else { return };
        let same = |voice: &Voice| voice.channel == channel && Arc::ptr_eq(&voice.instrument, instrument);
        for voice in self.voices.iter_mut().filter(|voice| same(voice)) {
            if (region.exclusive && voice.key == key) || (region.group != 0 && voice.region.group == region.group) {
                voice.take_away();
            }
        }
        if self.sounding() >= VOICES {
            // The quietest of those already released, else the quietest of all.
            let victim = self
                .voices
                .iter_mut()
                .filter(|voice| !voice.done && voice.cut.is_none())
                .min_by(|a, b| (a.released.is_none(), a.level).partial_cmp(&(b.released.is_none(), b.level)).unwrap_or(std::cmp::Ordering::Equal));
            if let Some(voice) = victim {
                voice.take_away();
            }
        }
        let art = &region.articulation;
        let velocity_gain = concave(velocity);
        self.voices.push(Voice {
            region: region.clone(),
            instrument: instrument.clone(),
            id,
            channel,
            key,
            velocity_gain,
            position: 0.0,
            age: 0.0,
            attack: art.volume.attack.seconds(velocity, key),
            decay: art.volume.decay.seconds(velocity, key),
            release: art.volume.release.seconds(velocity, key).max(SHORTEST_RELEASE),
            modulation: (
                art.modulation.attack.seconds(velocity, key),
                art.modulation.decay.seconds(velocity, key),
                art.modulation.release.seconds(velocity, key),
            ),
            released: None,
            pedalled: false,
            cut: None,
            gains: None,
            level: BOOST + velocity_gain + region.gain + concave(self.channels[channel].volume),
            done: false,
        });
        self.quiet = 0;
    }

    pub fn note_off(&mut self, id: u64) {
        for voice in self.voices.iter_mut().filter(|voice| voice.id == id) {
            if self.channels[voice.channel].sustain {
                voice.pedalled = true;
            } else {
                voice.let_go();
            }
        }
    }

    pub fn control(&mut self, channel: usize, controller: u8, value: u8) {
        let state = &mut self.channels[channel];
        match controller {
            1 => state.wheel = value,
            7 => state.volume = value,
            10 => state.pan = value,
            11 => state.expression = value,
            64 => {
                state.sustain = value >= 64;
                if !state.sustain {
                    self.voices.iter_mut().filter(|voice| voice.channel == channel && voice.pedalled).for_each(Voice::let_go);
                }
            }
            // Registered parameter 0 is the pitch bend's range.
            100 => state.parameter.1 = value,
            101 => state.parameter.0 = value,
            6 if state.parameter == (0, 0) => state.bend_range.0 = value,
            38 if state.parameter == (0, 0) => state.bend_range.1 = value.min(99),
            120 => self.voices.iter_mut().filter(|voice| voice.channel == channel).for_each(Voice::take_away),
            121 => {
                state.wheel = 0;
                state.expression = 127;
                state.bend = BEND_CENTRE as u16;
                state.parameter = (UNSELECTED, UNSELECTED);
                state.sustain = false;
                self.voices.iter_mut().filter(|voice| voice.channel == channel && voice.pedalled).for_each(Voice::let_go);
            }
            123 => self.voices.iter_mut().filter(|voice| voice.channel == channel).for_each(Voice::let_go),
            _ => {}
        }
    }

    pub fn bend(&mut self, channel: usize, value: u16) {
        self.channels[channel].bend = value;
    }

    /// Lets every note go, as when a segment ends or another replaces it.
    pub fn release_all(&mut self) {
        self.voices.iter_mut().for_each(Voice::let_go);
    }

    /// Everything off and every controller back, as when all music is stopped.
    pub fn silence(&mut self) {
        self.voices.iter_mut().for_each(Voice::take_away);
        self.channels = [Channel::default(); CHANNELS];
    }

    /// The voices alone, for tests.
    #[cfg(test)]
    pub fn without_room(&mut self) {
        self.reverb.bypass();
    }

    pub fn sounding(&self) -> usize {
        self.voices.iter().filter(|voice| !voice.done && voice.cut.is_none()).count()
    }

    /// Fills `out`, interleaved stereo, with the next frames.
    pub fn render(&mut self, out: &mut [f32]) {
        out.fill(0.0);
        for part in out.chunks_mut(CONTROL_FRAMES * 2) {
            for voice in &mut self.voices {
                voice.mix(&self.channels[voice.channel], part);
            }
            self.voices.retain(|voice| !voice.done);
        }
        let frames = out.len() / 2;
        self.quiet = if self.voices.is_empty() { self.quiet.saturating_add(frames) } else { 0 };
        // The room has died away two seconds after the last voice.
        let room_empty = (RATE * 2.0) as usize;
        if self.quiet <= room_empty {
            self.reverb.process(out);
        } else if self.quiet <= room_empty.saturating_add(frames) {
            self.reverb.clear();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::host::dmusic::dls;

    /// A looped 441 Hz sine at 22050 Hz, whose unity key is 69.
    fn instrument(connections: &[(u16, u16, u16, i32)], looped: bool) -> Arc<Instrument> {
        let data: Vec<u8> = (0..22_050).flat_map(|i| (((i as f64 / 50.0 * TAU).sin() * 16_000.0) as i16).to_le_bytes()).collect();
        let file = dls::build::collection(&dls::build::pcm_format(22_050), &data, looped.then_some((0, 22_050)), connections);
        dls::parse(&file).unwrap().instruments[0].clone()
    }

    fn play(synth: &mut Synth, seconds: f64) -> Vec<f32> {
        let mut out = vec![0f32; (seconds * RATE) as usize * 2];
        synth.render(&mut out);
        out
    }

    fn pitch(sound: &[f32]) -> f64 {
        let left: Vec<f32> = sound.iter().step_by(2).copied().collect();
        let rising: Vec<usize> = (1..left.len()).filter(|&i| left[i - 1] < 0.0 && left[i] >= 0.0).collect();
        (rising.len() - 1) as f64 * RATE / (rising[rising.len() - 1] - rising[0]) as f64
    }

    fn loudness(sound: &[f32], side: usize) -> f64 {
        let values: Vec<f64> = sound.iter().skip(side).step_by(2).map(|&value| value as f64).collect();
        10.0 * (values.iter().map(|value| value * value).sum::<f64>() / values.len() as f64).log10()
    }

    /// One second of a held note, after the first tenth of a second.
    fn held(key: u8, velocity: u8, setup: impl Fn(&mut Synth)) -> Vec<f32> {
        let mut synth = Synth::new();
        synth.reverb.bypass();
        setup(&mut synth);
        synth.note_on(0, &instrument(&[], true), key, velocity, 1);
        play(&mut synth, 1.1)[4410..].to_vec()
    }

    #[test]
    fn keys_and_bends_give_their_pitch() {
        assert!((pitch(&held(69, 127, |_| {})) - 441.0).abs() < 1.5);
        assert!((pitch(&held(81, 127, |_| {})) - 882.0).abs() < 3.0);
        assert!((pitch(&held(62, 127, |_| {})) - 294.3).abs() < 1.5);
        // Two semitones are the default range.
        assert!((pitch(&held(69, 127, |synth| synth.bend(0, 0x3fff))) - 495.0).abs() < 2.0);
        let octave = |synth: &mut Synth| {
            for (controller, value) in [(101, 0), (100, 0), (6, 12), (38, 0)] {
                synth.control(0, controller, value);
            }
            synth.bend(0, 0);
        };
        assert!((pitch(&held(69, 127, octave)) - 220.5).abs() < 1.5);
    }

    #[test]
    fn velocity_and_volume_follow_the_concave_curve() {
        let full = |synth: &mut Synth| synth.control(0, 7, 127);
        let loud = loudness(&held(69, 127, full), 0);
        let expected = 40.0 * (64f64 / 127.0).log10();
        assert!((loudness(&held(69, 64, full), 0) - loud - expected).abs() < 0.1);
        assert!((loudness(&held(69, 127, |synth| synth.control(0, 7, 64)), 0) - loud - expected).abs() < 0.1);
        assert!(held(69, 127, |synth| synth.control(0, 7, 0)).iter().all(|value| value.abs() < 1e-6));
    }

    #[test]
    fn pan_moves_the_sound() {
        let middle = held(69, 127, |_| {});
        assert!((loudness(&middle, 0) - loudness(&middle, 1)).abs() < 0.2);
        let left = held(69, 127, |synth| synth.control(0, 10, 0));
        assert!(loudness(&left, 0) - loudness(&left, 1) > 8.0);
    }

    #[test]
    fn a_release_falls_evenly_in_decibels() {
        // A release of 2 seconds is 48 dB a second.
        let instrument = instrument(&[(0, 0, 0x209, 1200 * 65536)], true);
        let mut synth = Synth::new();
        synth.reverb.bypass();
        synth.note_on(0, &instrument, 69, 127, 1);
        let before = loudness(&play(&mut synth, 0.5)[11_025..], 0);
        synth.note_off(1);
        let sound = play(&mut synth, 0.6);
        let after = loudness(&sound[21_168..22_932], 0);
        assert!((before - after - 24.0).abs() < 1.0, "fell {}", before - after);
        play(&mut synth, 2.0);
        assert_eq!(synth.sounding(), 0);
    }

    #[test]
    fn an_attack_rises_and_a_wave_without_a_loop_ends() {
        let slow = instrument(&[(0, 0, 0x206, 0)], true);
        let mut synth = Synth::new();
        synth.note_on(0, &slow, 69, 127, 1);
        let sound = play(&mut synth, 0.9);
        assert!(loudness(&sound[..4410], 0) + 10.0 < loudness(&sound[35_280..], 0));

        let mut synth = Synth::new();
        synth.note_on(0, &instrument(&[], false), 69, 127, 1);
        play(&mut synth, 1.1);
        assert_eq!(synth.sounding(), 0);
    }

    #[test]
    fn the_pedal_holds_a_released_note() {
        let instrument = instrument(&[], true);
        let mut synth = Synth::new();
        synth.control(0, 64, 127);
        synth.note_on(0, &instrument, 69, 127, 1);
        synth.note_off(1);
        play(&mut synth, 0.5);
        assert_eq!(synth.sounding(), 1);
        synth.control(0, 64, 0);
        play(&mut synth, 0.1);
        assert_eq!(synth.sounding(), 0);
    }

    #[test]
    fn no_more_voices_than_the_port_has() {
        let instrument = instrument(&[], true);
        let mut synth = Synth::new();
        for id in 0..100 {
            synth.note_on(0, &instrument, 20 + id as u8, 100, id);
        }
        assert_eq!(synth.sounding(), VOICES);
        synth.silence();
        play(&mut synth, 0.05);
        assert!(synth.voices.is_empty());
        play(&mut synth, 2.1);
        assert!(play(&mut synth, 0.1).iter().all(|&value| value == 0.0));
    }
}
