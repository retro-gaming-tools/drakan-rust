//! The speaker test: beeps on each speaker of a layout in turn (two, four or
//! six), written straight into its channel, so they test the way to that
//! speaker and nothing else. Then a noise that OpenAL Soft carries once round
//! the listener, which tests the 3D renderer from the library to the speakers.

use crate::{Layout, Renderer, Sound, RATE};

/// The speakers, in the order of a quad frame's samples.
pub const SPEAKERS: [&str; 4] = ["Front left", "Front right", "Rear left", "Rear right"];

/// The speakers of a layout, in the order of its frame's samples. Headphones
/// and matrix stereo are two speakers, as stereo.
pub fn speakers(layout: Layout) -> &'static [&'static str] {
    match layout {
        Layout::Stereo | Layout::Headphones | Layout::Matrix => &["Left", "Right"],
        Layout::Quad => &SPEAKERS,
        Layout::Surround => &["Front left", "Front right", "Centre", "Subwoofer", "Surround left", "Surround right"],
    }
}

const SPEAKER_FRAMES: u64 = RATE as u64 * 3 / 2;
const CIRCLE_FRAMES: u64 = RATE as u64 * 6;
const GAP_FRAMES: u64 = RATE as u64 / 2;
/// A beep and the silence after it.
const BEEP_PERIOD: u64 = RATE as u64 / 2;
const BEEP_FRAMES: u64 = RATE as u64 * 7 / 20;
const BEEP_FADE: u64 = RATE as u64 / 200;
const BEEP_PITCH: f64 = 440.0;
const LEVEL: f32 = 0.35;
/// How often the circling sound is moved.
const STEP_FRAMES: u64 = 512;
/// Where the circle starts for four speakers, at the front left speaker, in
/// degrees from ahead.
const CIRCLE_START: f32 = -45.0;

/// Where the circle starts for a test of `count` speakers: at its front left
/// speaker. 5.1's front speakers are at 30 degrees, not 45, and starting at 45
/// put as much sound in the surround speaker beside it (measured with OpenAL
/// Soft 1.25: front left 0.44, surround left 0.20, against 0.43 and 0.13 at 30).
fn circle_start_of(count: usize) -> f32 {
    if count == 6 { -30.0 } else { CIRCLE_START }
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Phase {
    /// Beeps on one speaker, an index into `SPEAKERS`.
    Speaker(usize),
    /// The circling noise, at this many degrees clockwise from straight ahead.
    Circle(f32),
    Pause,
}

/// How long one round of four speakers lasts.
pub fn round_frames(circle: bool) -> u64 {
    round_frames_of(4, circle)
}

/// How long one round of `count` speakers lasts.
pub fn round_frames_of(count: usize, circle: bool) -> u64 {
    count as u64 * (SPEAKER_FRAMES + GAP_FRAMES) + if circle { CIRCLE_FRAMES + GAP_FRAMES } else { 0 }
}

/// What plays at a frame of a four speaker test, and for how many more
/// frames. The test goes round and round.
pub fn phase_at(frame: u64, circle: bool) -> (Phase, u64) {
    phase_in(frame, circle, 4)
}

/// What plays at a frame of a test of `count` speakers.
pub fn phase_in(frame: u64, circle: bool, count: usize) -> (Phase, u64) {
    let at = frame % round_frames_of(count, circle);
    let slot = SPEAKER_FRAMES + GAP_FRAMES;
    if at < count as u64 * slot {
        let (speaker, within) = ((at / slot) as usize, at % slot);
        return if within < SPEAKER_FRAMES { (Phase::Speaker(speaker), SPEAKER_FRAMES - within) } else { (Phase::Pause, slot - within) };
    }
    let within = at - count as u64 * slot;
    if within < CIRCLE_FRAMES {
        let degrees = circle_start_of(count) + 360.0 * within as f32 / CIRCLE_FRAMES as f32;
        (Phase::Circle(degrees), CIRCLE_FRAMES - within)
    } else {
        (Phase::Pause, CIRCLE_FRAMES + GAP_FRAMES - within)
    }
}

/// The place one unit from the listener, `degrees` clockwise from ahead.
fn place(degrees: f32) -> [f32; 3] {
    let angle = degrees.to_radians();
    [angle.sin(), 0.0, -angle.cos()]
}

/// A beep's sample at a frame of a speaker's phase.
fn beep(within: u64) -> f32 {
    let at = within % BEEP_PERIOD;
    if at >= BEEP_FRAMES {
        return 0.0;
    }
    let fade = (at.min(BEEP_FRAMES - at) as f32 / BEEP_FADE as f32).min(1.0);
    let wave = (std::f64::consts::TAU * BEEP_PITCH * at as f64 / RATE as f64).sin() as f32;
    wave * fade * LEVEL
}

/// Short bursts of noise, which the ear places better than a tone.
fn noise() -> Vec<i16> {
    let mut seed: u32 = 0x1234_5678;
    let length = RATE as usize / 5;
    let burst = length * 3 / 5;
    (0..length)
        .map(|at| {
            seed ^= seed << 13;
            seed ^= seed >> 17;
            seed ^= seed << 5;
            if at < burst { ((seed >> 16) as i16) / 3 } else { 0 }
        })
        .collect()
}

pub struct SpeakerTest {
    circle: Result<(Renderer, Sound), String>,
    layout: Layout,
    frame: u64,
}

impl SpeakerTest {
    /// Four speakers, as FAKK 2's.
    pub fn new() -> SpeakerTest {
        SpeakerTest::with_layout(Layout::Quad)
    }

    /// Opens the 3D renderer too. Without it the speakers are still tested.
    pub fn with_layout(layout: Layout) -> SpeakerTest {
        let circle = Renderer::open(layout).and_then(|mut renderer| {
            let sound = renderer.play(&noise(), RATE, true)?;
            Ok((renderer, sound))
        });
        SpeakerTest { circle, layout, frame: 0 }
    }

    pub fn layout(&self) -> Layout {
        self.layout
    }

    /// The speakers in turn, as `speakers` names them.
    pub fn speakers(&self) -> &'static [&'static str] {
        speakers(self.layout)
    }

    /// What plays at a frame of this test, and for how many more frames.
    pub fn phase_at(&self, frame: u64) -> (Phase, u64) {
        phase_in(frame, self.has_circle(), self.speakers().len())
    }

    /// How long one round of this test lasts.
    pub fn round_frames(&self) -> u64 {
        round_frames_of(self.speakers().len(), self.has_circle())
    }

    /// OpenAL's version, or why there's no 3D renderer.
    pub fn renderer(&self) -> Result<String, String> {
        match &self.circle {
            Ok((renderer, _)) => Ok(renderer.version()),
            Err(problem) => Err(problem.clone()),
        }
    }

    pub fn has_circle(&self) -> bool {
        self.circle.is_ok()
    }

    /// Fills `out`, interleaved frames of the layout's channels, with the
    /// test's next part.
    pub fn fill(&mut self, out: &mut [f32]) {
        let channels = self.layout.channels();
        let mut rest = out;
        while !rest.is_empty() {
            let (phase, left) = self.phase_at(self.frame);
            let frames = left.min(STEP_FRAMES).min((rest.len() / channels) as u64);
            if frames == 0 {
                rest.fill(0.0);
                return;
            }
            let (now, later) = rest.split_at_mut(frames as usize * channels);
            now.fill(0.0);
            match phase {
                Phase::Speaker(speaker) => {
                    let within = SPEAKER_FRAMES - left;
                    for (index, frame) in now.chunks_exact_mut(channels).enumerate() {
                        frame[speaker] = beep(within + index as u64);
                    }
                }
                Phase::Circle(degrees) => {
                    if let Ok((renderer, sound)) = &mut self.circle {
                        renderer.place(*sound, place(degrees));
                        renderer.render(now);
                    }
                }
                Phase::Pause => {}
            }
            self.frame += frames;
            rest = later;
        }
    }
}

impl Default for SpeakerTest {
    fn default() -> SpeakerTest {
        SpeakerTest::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The loudest sample of each channel.
    fn peaks(samples: &[f32]) -> [f32; 4] {
        let mut peaks = [0.0f32; 4];
        for frame in samples.chunks_exact(4) {
            for (peak, sample) in peaks.iter_mut().zip(frame) {
                *peak = peak.max(sample.abs());
            }
        }
        peaks
    }

    #[test]
    fn a_round_names_each_speaker_in_turn_and_then_circles() {
        let slot = SPEAKER_FRAMES + GAP_FRAMES;
        for speaker in 0..4 {
            assert_eq!(phase_at(speaker as u64 * slot, true).0, Phase::Speaker(speaker));
            assert_eq!(phase_at(speaker as u64 * slot + SPEAKER_FRAMES, true).0, Phase::Pause);
        }
        assert_eq!(phase_at(4 * slot, true).0, Phase::Circle(CIRCLE_START));
        assert_eq!(phase_at(4 * slot, false).0, Phase::Speaker(0), "with no renderer the next round starts");
        assert_eq!(phase_at(round_frames(true), true).0, Phase::Speaker(0));
    }

    #[test]
    fn the_circle_goes_clockwise_from_the_front_left() {
        let [x, _, z] = place(CIRCLE_START);
        assert!(x < 0.0 && z < 0.0, "front left");
        let [x, _, z] = place(CIRCLE_START + 90.0);
        assert!(x > 0.0 && z < 0.0, "then front right");
        let [x, _, z] = place(CIRCLE_START + 180.0);
        assert!(x > 0.0 && z > 0.0, "then rear right");
    }

    #[test]
    fn each_speakers_beeps_stay_in_its_channel() {
        let mut test = SpeakerTest { circle: Err("none".to_string()), layout: Layout::Quad, frame: 0 };
        for speaker in 0..4 {
            let mut out = vec![1.0; (SPEAKER_FRAMES + GAP_FRAMES) as usize * 4];
            test.fill(&mut out);
            let peaks = peaks(&out);
            for (channel, peak) in peaks.iter().enumerate() {
                if channel == speaker {
                    assert!(*peak > 0.3, "speaker {speaker} is heard: {peaks:?}");
                } else {
                    assert_eq!(*peak, 0.0, "speaker {speaker} alone: {peaks:?}");
                }
            }
        }
    }

    /// The loudest sample of each of a layout's channels.
    fn peaks_of(samples: &[f32], channels: usize) -> Vec<f32> {
        let mut peaks = vec![0.0f32; channels];
        for frame in samples.chunks_exact(channels) {
            for (peak, sample) in peaks.iter_mut().zip(frame) {
                *peak = peak.max(sample.abs());
            }
        }
        peaks
    }

    #[test]
    fn each_layout_names_one_speaker_for_each_of_its_channels() {
        for layout in [Layout::Stereo, Layout::Headphones, Layout::Matrix, Layout::Quad, Layout::Surround] {
            assert_eq!(speakers(layout).len(), layout.channels(), "{layout:?}");
        }
        assert_eq!(speakers(Layout::Surround), ["Front left", "Front right", "Centre", "Subwoofer", "Surround left", "Surround right"]);
    }

    #[test]
    fn a_round_of_six_goes_through_all_six_and_then_circles() {
        let slot = SPEAKER_FRAMES + GAP_FRAMES;
        for speaker in 0..6 {
            assert_eq!(phase_in(speaker as u64 * slot, true, 6).0, Phase::Speaker(speaker));
            assert_eq!(phase_in(speaker as u64 * slot + SPEAKER_FRAMES, true, 6).0, Phase::Pause);
        }
        assert_eq!(phase_in(6 * slot, true, 6).0, Phase::Circle(-30.0));
        assert_eq!(phase_in(round_frames_of(6, true), true, 6).0, Phase::Speaker(0));
        // A round of four is what it was.
        assert_eq!(round_frames_of(4, true), round_frames(true));
        assert_eq!(phase_in(5 * slot, false, 2).0, phase_in(slot, false, 2).0, "two speakers go round again");
    }

    #[test]
    fn a_six_speaker_test_beeps_in_one_channel_at_a_time() {
        let mut test = SpeakerTest { circle: Err("none".to_string()), layout: Layout::Surround, frame: 0 };
        for speaker in 0..6 {
            let mut out = vec![1.0; (SPEAKER_FRAMES + GAP_FRAMES) as usize * 6];
            test.fill(&mut out);
            let peaks = peaks_of(&out, 6);
            for (channel, peak) in peaks.iter().enumerate() {
                if channel == speaker {
                    assert!(*peak > 0.3, "speaker {speaker} is heard: {peaks:?}");
                } else {
                    assert_eq!(*peak, 0.0, "speaker {speaker} alone: {peaks:?}");
                }
            }
        }
    }

    #[test]
    fn a_stereo_test_beeps_left_then_right() {
        let mut test = SpeakerTest { circle: Err("none".to_string()), layout: Layout::Stereo, frame: 0 };
        for speaker in 0..2 {
            let mut out = vec![1.0; (SPEAKER_FRAMES + GAP_FRAMES) as usize * 2];
            test.fill(&mut out);
            let peaks = peaks_of(&out, 2);
            assert!(peaks[speaker] > 0.3 && peaks[1 - speaker] == 0.0, "{peaks:?}");
        }
    }

    /// Needs OpenAL Soft, which the build image of a port with 3D sound has.
    /// One test, since OpenAL's current context belongs to the whole process.
    #[test]
    fn openal_soft_renders_a_sound_toward_its_speaker() {
        let mut renderer = Renderer::open(Layout::Quad).expect("OpenAL Soft with a quad loopback device");
        assert!(renderer.version().contains("ALSOFT"), "{}", renderer.version());
        let sound = renderer.play(&noise(), RATE, true).expect("a looping sound");
        for (speaker, degrees) in [(0, -45.0), (1, 45.0), (2, -135.0), (3, 135.0)] {
            renderer.place(sound, place(degrees));
            // The first block is the way there from the last place.
            let mut out = vec![0.0; RATE as usize / 5 * 4];
            renderer.render(&mut out);
            renderer.render(&mut out);
            let peaks = peaks(&out);
            assert!(peaks[speaker] > 0.05, "{}: {peaks:?}", SPEAKERS[speaker]);
            for (channel, peak) in peaks.iter().enumerate() {
                assert!(channel == speaker || *peak < peaks[speaker], "{} loudest: {peaks:?}", SPEAKERS[speaker]);
            }
        }
        renderer.stop(sound);
        drop(renderer);
        headphones_place_sounds_by_ear();
        a_room_makes_a_tail_in_step_with_the_send();
        surround_renders_toward_its_speakers();
        streams_come_out_as_they_went_in();
    }

    /// The mean square of a block's left and right, and of its change from one
    /// frame to the next (which is the high frequencies, the part a head and ears
    /// shade differently from behind than from the front).
    fn ears(out: &[f32]) -> ([f32; 2], [f32; 2]) {
        let (mut level, mut change) = ([0.0f32; 2], [0.0f32; 2]);
        let mut last = [0.0f32; 2];
        for frame in out.chunks_exact(2) {
            for ear in 0..2 {
                level[ear] += frame[ear] * frame[ear];
                change[ear] += (frame[ear] - last[ear]).powi(2);
                last[ear] = frame[ear];
            }
        }
        (level, change)
    }

    /// Part of the test above, since there's one OpenAL context at a time. A
    /// sound sent into a room comes out as reverb only, which rings on after the
    /// sound ends and follows the level it is sent at, which a runtime can set
    /// against the dry sound (EAX in Drakan's: `ROOM_LEVEL`).
    fn a_room_makes_a_tail_in_step_with_the_send() {
        use crate::Playback;
        use std::sync::Arc;
        let mut renderer = Renderer::open(Layout::Stereo).expect("a stereo loopback device");
        // The ROOM environment as Drakan's engine sets it in the Wartok cave: 0.67 s.
        let mut room = crate::ROOMS[2];
        room.decay_time = 0.67;
        renderer.set_room(Some(&room)).expect("a room");
        // 0.3 s of noise, then silence.
        let mut seed: u32 = 0x9e37_79b9;
        let samples: Vec<f32> = (0..RATE as usize * 2)
            .map(|at| {
                seed ^= seed << 13;
                seed ^= seed >> 17;
                seed ^= seed << 5;
                if at < RATE as usize * 3 / 10 { ((seed >> 16) as i16) as f32 / 32768.0 / 3.0 } else { 0.0 }
            })
            .collect();
        let playback = |gain: f32| Playback { samples: Arc::new(samples.clone()), channels: 1, position: 0, loops: 1, span: (0, samples.len()), gains: [gain; 2] };
        // Power of the first part (the sound) and the second (what rings after), of
        // the dry sound, from the left, alone and the room's alone, at the same gain.
        let mut run = |wet: bool| {
            let stream = if wet {
                renderer.room_stream(playback(0.2), RATE, 1.0).expect("a room stream")
            } else {
                renderer.placed_stream(playback(0.2), RATE, [-1.0, 0.0, 0.0]).expect("a placed stream")
            };
            let (mut during, mut after) = (0.0f64, 0.0f64);
            for block in 0..(RATE as usize * 3 / 2 / 441) {
                let mut out = vec![0.0; 441 * 2];
                renderer.render(&mut out);
                let power: f64 = out.iter().map(|sample| (*sample as f64).powi(2)).sum();
                // The sound lasts 0.3 s, the renderer takes a few blocks ahead.
                if block * 441 < RATE as usize * 3 / 10 { during += power } else if block * 441 > RATE as usize / 2 { after += power }
            }
            renderer.close(stream);
            (during, after)
        };
        let (dry_during, dry_after) = run(false);
        let (wet_during, wet_after) = run(true);
        let ratio = wet_during / dry_during;
        let measured = format!("dry sound {dry_during:.3} then {dry_after:.4}; room alone {wet_during:.3} then {wet_after:.4}; room to dry power {ratio:.3}");
        println!("room: {measured}");
        assert!(dry_after < dry_during * 0.01, "the dry sound ends with the sound: {measured}");
        assert!(wet_after > wet_during * 0.0005, "the room rings on: {measured}");
        // Measured 0.021: at the same gain the room alone has about 2% of the dry
        // sound's power, which is why a runtime sends it in several times louder.
        assert!((0.005..0.1).contains(&ratio), "the room's strength against the dry sound changed: {measured}");
    }

    /// Part of the test above, since there's one OpenAL context at a time. The
    /// headphones layout runs OpenAL Soft's HRTF, so a sound at one side is louder
    /// in that ear, and one behind is duller than the same sound ahead; these are
    /// the numbers a player's ear goes by, measured on noise.
    fn headphones_place_sounds_by_ear() {
        let mut renderer = Renderer::open(Layout::Headphones).expect("OpenAL Soft with HRTF headphones");
        let sound = renderer.play(&noise(), RATE, true).expect("a looping sound");
        let mut heard = |degrees: f32| {
            renderer.place(sound, place(degrees));
            let mut out = vec![0.0; RATE as usize / 5 * 2];
            renderer.render(&mut out);
            // Four rounds of the noise, for its bursts to even out.
            let mut level = [0.0f32; 2];
            let mut change = [0.0f32; 2];
            for _ in 0..4 {
                renderer.render(&mut out);
                let (more_level, more_change) = ears(&out);
                for ear in 0..2 {
                    level[ear] += more_level[ear];
                    change[ear] += more_change[ear];
                }
            }
            (level, change)
        };
        let (left, _) = heard(-90.0);
        let (right, _) = heard(90.0);
        let (ahead, ahead_change) = heard(0.0);
        let (behind, behind_change) = heard(180.0);
        let db = |louder: f32, quieter: f32| 10.0 * (louder / quieter).log10();
        let ahead_dull = ahead_change[0] / ahead[0] + ahead_change[1] / ahead[1];
        let behind_dull = behind_change[0] / behind[0] + behind_change[1] / behind[1];
        let measured = format!(
            "left source: left ear {:.1} dB over right; right source: right ear {:.1} dB over left; ahead: ears differ by {:.1} dB; behind: ears differ by {:.1} dB; brightness ahead {:.3}, behind {:.3}",
            db(left[0], left[1]),
            db(right[1], right[0]),
            db(ahead[0], ahead[1]).abs(),
            db(behind[0], behind[1]).abs(),
            ahead_dull,
            behind_dull
        );
        println!("headphones: {measured}");        assert!(db(left[0], left[1]) > 6.0 && db(right[1], right[0]) > 6.0, "a sound at one side is clearly louder in that ear: {measured}");
        assert!(db(ahead[0], ahead[1]).abs() < 1.5 && db(behind[0], behind[1]).abs() < 1.5, "ahead and behind reach both ears alike: {measured}");
        assert!(behind_dull < ahead_dull * 0.95, "behind is duller than ahead: {measured}");
        renderer.stop(sound);
    }

    /// Part of the test above, since there's one OpenAL context at a time.
    fn surround_renders_toward_its_speakers() {
        let mut renderer = Renderer::open(Layout::Surround).expect("OpenAL Soft with a 5.1 loopback device");
        assert_eq!(renderer.layout().channels(), 6);
        let sound = renderer.play(&noise(), RATE, true).expect("a looping sound");
        // Front left, front right, centre, surround left, surround right, by
        // their usual places round the listener (the subwoofer, 3, gets none).
        for (speaker, degrees) in [(0, -30.0), (1, 30.0), (2, 0.0), (4, -110.0), (5, 110.0)] {
            renderer.place(sound, place(degrees));
            let mut out = vec![0.0; RATE as usize / 5 * 6];
            renderer.render(&mut out);
            renderer.render(&mut out);
            let peaks = peaks_of(&out, 6);
            let names = speakers(Layout::Surround);
            assert!(peaks[speaker] > 0.05, "{}: {peaks:?}", names[speaker]);
            if speaker == 2 {
                // Straight ahead, OpenAL Soft's decoder shares the sound between the
                // three front speakers (measured: front pair 0.30, centre 0.23),
                // evenly between the pair and not into the rear.
                assert!((peaks[0] - peaks[1]).abs() < 0.01, "even front pair: {peaks:?}");
                assert!(peaks[4] < peaks[2] / 3.0 && peaks[5] < peaks[2] / 3.0, "not in the rear: {peaks:?}");
            } else {
                for (channel, peak) in peaks.iter().enumerate() {
                    assert!(channel == speaker || *peak < peaks[speaker], "{} loudest: {peaks:?}", names[speaker]);
                }
            }
            assert!(peaks[3] < 0.01, "the subwoofer gets no 3D sound: {peaks:?}");
        }
        // Where the circle starts, which the page names as the front left.
        renderer.place(sound, place(circle_start_of(6)));
        let mut out = vec![0.0; RATE as usize / 5 * 6];
        renderer.render(&mut out);
        renderer.render(&mut out);
        let peaks = peaks_of(&out, 6);
        assert!(peaks[0] > 2.0 * peaks[4] && peaks[0] > 2.0 * peaks[2] && peaks[0] > 2.0 * peaks[1], "the circle starts at the front left: {peaks:?}");
        renderer.stop(sound);
    }

    /// Part of the test above, since there's one OpenAL context at a time.
    fn streams_come_out_as_they_went_in() {
        use crate::Playback;
        use std::sync::Arc;
        let mut renderer = Renderer::open(Layout::Stereo).expect("a stereo loopback device");
        // At the mix's own rate nothing is resampled: each side comes out as the
        // sound times its gain.
        let ramp: Vec<f32> = (0..2000).map(|at| (at % 100) as f32 / 200.0).collect();
        let playback = Playback { samples: Arc::new(ramp.clone()), channels: 1, position: 0, loops: 1, span: (0, ramp.len()), gains: [0.25, 1.0] };
        let stream = renderer.stream(playback.clone(), RATE).expect("a stream");
        let check = |out: &[f32], from: usize, gains: [f32; 2], what: &str| {
            for (at, frame) in out.chunks_exact(2).enumerate() {
                let sample = ramp.get(from + at).copied().unwrap_or(0.0);
                assert!((frame[0] - sample * gains[0]).abs() < 1e-3 && (frame[1] - sample * gains[1]).abs() < 1e-3, "{what}, frame {}: {frame:?} of {sample}", from + at);
            }
        };
        let mut out = vec![0.0; 600 * 2];
        renderer.render(&mut out);
        check(&out, 0, [0.25, 1.0], "as it went in");
        // New levels reach the frames not yet taken, a few after these.
        renderer.set_gains(stream, [1.0, 0.5]);
        renderer.render(&mut out);
        check(&out[100 * 2..], 700, [1.0, 0.5], "with new levels");
        // To its end, then silence.
        let mut rest = vec![0.0; 1000 * 2];
        renderer.render(&mut rest);
        check(&rest, 1200, [1.0, 0.5], "to its end");
        // Closed in the middle, it gives nothing after the few frames it had taken.
        let again = renderer.stream(playback.clone(), RATE).expect("another stream");
        renderer.render(&mut out);
        renderer.close(again);
        for _ in 0..3 {
            renderer.render(&mut out);
            assert!(out[64 * 2..].iter().all(|&sample| sample == 0.0), "closed");
        }
        renderer.close(stream);
        // Half the rate lasts twice as long.
        renderer.stream(playback, RATE / 2).expect("a stream at half the rate");
        let mut long = vec![0.0; 3900 * 2];
        renderer.render(&mut long);
        assert!(long[3890 * 2..].iter().any(|&sample| sample != 0.0), "still playing near twice its frames");
        renderer.render(&mut long);
        assert!(long[200 * 2..].iter().all(|&sample| sample == 0.0), "over after them");
        // A renderer dropped with streams open and closed frees them.
        let playback = Playback { samples: Arc::new(vec![0.1; 4]), channels: 1, position: 0, loops: 0, span: (0, 4), gains: [1.0; 2] };
        renderer.stream(playback.clone(), RATE).expect("an endless stream");
        let closed = renderer.stream(playback, RATE).expect("a second one");
        renderer.close(closed);
    }
}
