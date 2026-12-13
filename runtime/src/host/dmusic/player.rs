//! Plays a segment's events on the synthesizer, to the frame.
//!
//! A pass runs from the start point to the loop's end, then from the loop's
//! start again for each repeat, and the last one to the segment's end. At
//! each pass's beginning the state the segment has set up to there is sent
//! again (the band, the last value of each controller, the tempo), so a loop
//! that comes back sounds like the first time through.

use super::dls::Collection;
use super::segment::{Action, Segment, TICKS_PER_QUARTER};
use super::synth::{Synth, RATE};
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::sync::Arc;

const DEFAULT_TEMPO: f64 = 120.0;
/// How far ahead events are laid out.
const LOOKAHEAD: i64 = 768;
/// A shorter loop isn't one anybody could hear, and would cost without end.
const SHORTEST_LOOP: i64 = 48;

/// What `PlaySegment` starts.
#[derive(Clone)]
pub struct Play {
    pub segment: Arc<Segment>,
    pub collection: Option<Arc<Collection>>,
    pub repeats: u32,
    pub length: i32,
    pub start: i32,
    pub loop_start: i32,
    pub loop_end: i32,
}

impl Play {
    /// Notes the collection has no instrument or region for, for the log.
    pub fn silent_notes(&self) -> BTreeSet<String> {
        let mut missing = BTreeMap::<String, u32>::new();
        let mut state = HashMap::<u8, ((u32, u8), i32)>::new();
        for event in &self.segment.events {
            match event.action {
                Action::Preset { channel, preset } => {
                    let entry = state.entry(channel).or_default();
                    if let Some(patch) = preset.patch {
                        entry.0 = patch;
                    }
                    if let Some(transpose) = preset.transpose {
                        entry.1 = transpose as i32;
                    }
                }
                Action::Note { channel, key, velocity, .. } => {
                    let ((bank, program), transpose) = state.get(&channel).copied().unwrap_or_default();
                    let instrument = self.collection.as_ref().and_then(|collection| collection.instrument(bank, program));
                    let key = key as i32 + transpose;
                    let sounds = (0..=127).contains(&key) && instrument.is_some_and(|one| one.region(key as u8, velocity).is_some());
                    if !sounds {
                        let why = match instrument {
                            Some(_) => format!("channel {channel}: key {key} is outside instrument {bank:#x}/{program}'s regions"),
                            None => format!("channel {channel}: no instrument {bank:#x}/{program}"),
                        };
                        *missing.entry(why).or_default() += 1;
                    }
                }
                _ => {}
            }
        }
        missing.into_iter().map(|(why, count)| format!("{count} notes silent, {why}")).collect()
    }
}

#[derive(Clone, Copy)]
enum Step {
    Play(Action),
    Off(u64),
    /// A pass begins again: counted for the log and the checks.
    Again,
    End,
}

struct Running {
    play: Play,
    /// Music time since the start, in ticks.
    now: f64,
    ticks_per_frame: f64,
    /// What's laid out: by time, then rank, then the order it was laid out in.
    queue: BTreeMap<(i64, u8, u64), Step>,
    order: u64,
    /// Music time less the segment's own time, in the pass being laid out.
    base: i64,
    pass_end: i64,
    loop_start: i64,
    next_event: usize,
    repeats_left: u32,
    laid_out: bool,
    lookahead: i64,
}

impl Running {
    fn new(play: Play) -> Running {
        let start = play.start as i64;
        let loop_end = if play.loop_end > 0 { play.loop_end } else { play.length } as i64;
        let loop_start = play.loop_start as i64;
        let loops = loop_end - loop_start >= SHORTEST_LOOP && start < loop_end;
        let earliest = play.segment.events.iter().map(|event| event.time - event.at).max().unwrap_or(0).max(0);
        let mut running = Running {
            now: 0.0,
            ticks_per_frame: DEFAULT_TEMPO * TICKS_PER_QUARTER / 60.0 / RATE,
            queue: BTreeMap::new(),
            order: 0,
            base: -start,
            pass_end: 0,
            loop_start,
            next_event: 0,
            repeats_left: if loops { play.repeats } else { 0 },
            laid_out: false,
            lookahead: LOOKAHEAD + earliest,
            play,
        };
        running.begin_pass(start, loop_end);
        running
    }

    fn schedule(&mut self, at: i64, rank: u8, step: Step) {
        self.order += 1;
        self.queue.insert((at, rank, self.order), step);
    }

    fn begin_pass(&mut self, from: i64, loop_end: i64) {
        self.pass_end = if self.repeats_left > 0 { loop_end } else { self.play.length as i64 };
        let segment = self.play.segment.clone();
        let first = segment.events.partition_point(|event| event.time < from);
        self.next_event = first;
        // Pickups sound before the pass's own beginning and mustn't be undone
        // by the state that's sent again, so that goes before them.
        let mut when = from;
        for event in &segment.events[first..] {
            if event.time >= from + self.lookahead {
                break;
            }
            when = when.min(event.at);
        }
        let mut latest = HashMap::<(u8, u32), usize>::new();
        let mut state = Vec::new();
        for (index, event) in segment.events[..first].iter().enumerate() {
            let key = match event.action {
                Action::Preset { .. } => {
                    state.push(index);
                    continue;
                }
                Action::Tempo(_) => (0, 0x1000),
                Action::Control { channel, controller, .. } => (channel, controller as u32),
                Action::Bend { channel, .. } => (channel, 0x100),
                Action::Note { .. } => continue,
            };
            latest.insert(key, index);
        }
        state.extend(latest.into_values());
        state.sort_unstable();
        for index in state {
            self.schedule(self.base + when, 1, Step::Play(segment.events[index].action));
        }
    }

    /// Lays out every event that could sound within the lookahead.
    fn lay_out(&mut self) {
        let horizon = self.now.ceil() as i64 + self.lookahead;
        while !self.laid_out {
            let event = self.play.segment.events.get(self.next_event).copied().filter(|event| event.time < self.pass_end);
            match event {
                Some(event) => {
                    if self.base + event.time >= horizon {
                        return;
                    }
                    self.schedule(self.base + event.at, event.action.rank(), Step::Play(event.action));
                    self.next_event += 1;
                }
                None => {
                    if self.base + self.pass_end >= horizon {
                        return;
                    }
                    if self.repeats_left > 0 {
                        let loop_end = self.pass_end;
                        self.schedule(self.base + loop_end, 5, Step::Again);
                        self.repeats_left -= 1;
                        self.base += loop_end - self.loop_start;
                        self.begin_pass(self.loop_start, loop_end);
                    } else {
                        self.schedule(self.base + self.pass_end, 6, Step::End);
                        self.laid_out = true;
                    }
                }
            }
        }
    }
}

pub struct Player {
    pub synth: Synth,
    running: Option<Running>,
    next_note: u64,
    /// How often the piece has gone back to its loop's start.
    pub loops: u32,
}

impl Player {
    pub fn new() -> Player {
        Player { synth: Synth::new(), running: None, next_note: 0, loops: 0 }
    }

    pub fn play(&mut self, play: Play) {
        self.synth.release_all();
        self.loops = 0;
        self.running = Some(Running::new(play));
    }

    /// Stops the segment and lets its notes ring out.
    pub fn stop(&mut self) {
        self.running = None;
        self.synth.release_all();
    }

    /// Stops all music at once.
    pub fn stop_all(&mut self) {
        self.running = None;
        self.synth.silence();
    }

    pub fn playing(&self) -> Option<&Arc<Segment>> {
        self.running.as_ref().map(|running| &running.play.segment)
    }

    /// Fills `out`, interleaved stereo at the synthesizer's rate.
    pub fn render(&mut self, out: &mut [f32]) {
        let frames = out.len() / 2;
        let mut done = 0;
        while done < frames {
            let mut count = frames - done;
            let mut ended = false;
            if let Some(running) = self.running.as_mut() {
                running.lay_out();
                while let Some(entry) = running.queue.first_entry() {
                    let at = entry.key().0;
                    let wait = at as f64 - running.now;
                    if wait > 1e-6 {
                        count = count.min((wait / running.ticks_per_frame).ceil().max(1.0) as usize);
                        break;
                    }
                    match entry.remove() {
                        Step::End => {
                            ended = true;
                            break;
                        }
                        Step::Again => self.loops += 1,
                        Step::Off(id) => self.synth.note_off(id),
                        Step::Play(action) => perform(&mut self.synth, running, &mut self.next_note, at, action),
                    }
                }
                // Never further than the layout reaches.
                count = count.min((LOOKAHEAD as f64 / running.ticks_per_frame) as usize).max(1);
            }
            if ended {
                self.stop();
                continue;
            }
            self.synth.render(&mut out[done * 2..(done + count) * 2]);
            if let Some(running) = self.running.as_mut() {
                running.now += count as f64 * running.ticks_per_frame;
            }
            done += count;
        }
    }
}

fn perform(synth: &mut Synth, running: &mut Running, next_note: &mut u64, at: i64, action: Action) {
    match action {
        Action::Tempo(tempo) => running.ticks_per_frame = tempo * TICKS_PER_QUARTER / 60.0 / RATE,
        Action::Control { channel, controller, value } => synth.control(channel as usize, controller, value),
        Action::Bend { channel, value } => synth.bend(channel as usize, value),
        Action::Preset { channel, preset } => {
            let state = &mut synth.channels[channel as usize];
            state.patch = preset.patch.unwrap_or(state.patch);
            state.volume = preset.volume.unwrap_or(state.volume);
            state.pan = preset.pan.unwrap_or(state.pan);
            state.transpose = preset.transpose.map_or(state.transpose, i32::from);
        }
        Action::Note { channel, key, velocity, duration } => {
            let state = synth.channels[channel as usize];
            let key = key as i32 + state.transpose;
            let instrument = running.play.collection.as_ref().and_then(|collection| collection.instrument(state.patch.0, state.patch.1));
            if let (Some(instrument), 0..=127) = (instrument, key) {
                *next_note += 1;
                synth.note_on(channel as usize, instrument, key as u8, velocity, *next_note);
                // A note that should have begun before the start plays its whole length.
                let off = at.max(running.now as i64) + i64::from(duration.max(1));
                running.schedule(off, 0, Step::Off(*next_note));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::host::dmusic::{dls, segment};
    use std::f64::consts::TAU;

    fn collection() -> Arc<Collection> {
        let data: Vec<u8> = (0..22_050).flat_map(|i| (((i as f64 / 50.0 * TAU).sin() * 16_000.0) as i16).to_le_bytes()).collect();
        Arc::new(dls::parse(&dls::build::collection(&dls::build::pcm_format(22_050), &data, Some((0, 22_050)), &[])).unwrap())
    }

    fn start(piece: &segment::build::Piece) -> Player {
        let parsed = Arc::new(segment::parse(&piece.bytes()).unwrap());
        let mut player = Player::new();
        player.synth.without_room();
        player.play(Play {
            repeats: parsed.repeats,
            length: parsed.length,
            start: parsed.start,
            loop_start: parsed.loop_start,
            loop_end: parsed.loop_end,
            collection: Some(collection()),
            segment: parsed,
        });
        player
    }

    fn piece(header: [i32; 6], tempo: f64, notes: Vec<Vec<u8>>) -> segment::build::Piece {
        segment::build::Piece {
            header,
            tempo,
            notes,
            curves: vec![segment::build::curve(0, 0, 0, 4, 7, 127)],
            band_time: -1,
            instruments: vec![segment::build::instrument(0x105, 0, 0xe3, 64, 0, 0)],
        }
    }

    /// The RMS of each hundredth of a second.
    fn levels(player: &mut Player, seconds: f64) -> Vec<f32> {
        let mut out = vec![0f32; (seconds * RATE) as usize * 2];
        // In pieces, as the output thread asks for it.
        out.chunks_mut(442).for_each(|block| player.render(block));
        out.chunks(441).map(|block| (block.iter().map(|value| value * value).sum::<f32>() / block.len() as f32).sqrt()).collect()
    }

    fn onsets(levels: &[f32]) -> Vec<f64> {
        let mut found = Vec::new();
        for index in 0..levels.len() {
            if levels[index] > 0.1 && (index == 0 || levels[index - 1] <= 0.1) {
                found.push(index as f64 / 100.0);
            }
        }
        found
    }

    fn near(found: &[f64], wanted: &[f64]) {
        assert_eq!(found.len(), wanted.len(), "{found:?} against {wanted:?}");
        for (found, wanted) in found.iter().zip(wanted) {
            assert!((found - wanted).abs() <= 0.021, "{found} against {wanted}");
        }
    }

    #[test]
    fn notes_start_at_the_tempo_s_times() {
        let notes = vec![segment::build::note(0, 0, 192, 0, 69, 127), segment::build::note(1536, 0, 192, 0, 69, 127)];
        // 1536 ticks are one second at 120, two at 60.
        near(&onsets(&levels(&mut start(&piece([0, 3072, 0, 0, 0, 0], 120.0, notes.clone())), 2.0)), &[0.0, 1.0]);
        near(&onsets(&levels(&mut start(&piece([0, 3072, 0, 0, 0, 0], 60.0, notes)), 3.0)), &[0.0, 2.0]);
    }

    #[test]
    fn a_loop_goes_back_to_its_start_point() {
        let notes = vec![segment::build::note(0, 0, 192, 0, 69, 127), segment::build::note(768, 0, 192, 0, 69, 127)];
        let mut player = start(&piece([2, 4000, 0, 768, 1536, 0], 120.0, notes));
        near(&onsets(&levels(&mut player, 3.0)), &[0.0, 0.5, 1.0, 1.5]);
        assert_eq!(player.loops, 2);
        assert!(player.playing().is_some());
    }

    #[test]
    fn a_held_note_crosses_the_loop_without_a_gap() {
        let notes = vec![segment::build::note(0, 0, 768, 0, 69, 127)];
        let mut player = start(&piece([32767, 768, 0, 0, 768, 0], 120.0, notes));
        let found = levels(&mut player, 5.0);
        assert!(found[2..].iter().all(|&level| level > 0.08), "{found:?}");
    }

    #[test]
    fn a_pickup_belongs_to_the_pass_it_leads_into() {
        // On the grid at the loop's start, played an eighth of a second before it.
        let notes = vec![segment::build::note(768, -192, 96, 0, 69, 127)];
        let mut player = start(&piece([2, 2000, 0, 768, 1536, 0], 120.0, notes));
        near(&onsets(&levels(&mut player, 2.0)), &[0.375, 0.875, 1.375]);
    }

    #[test]
    fn a_loop_restores_what_was_set_before_it() {
        let notes = vec![segment::build::note(768, 0, 192, 0, 69, 127)];
        let mut piece = piece([3, 2000, 0, 768, 1536, 0], 120.0, notes);
        // Turned off late in the loop: the next pass has the volume from before it.
        piece.curves.push(segment::build::curve(1344, 0, 0, 4, 7, 0));
        near(&onsets(&levels(&mut start(&piece), 2.2)), &[0.5, 1.0, 1.5, 2.0]);
    }

    #[test]
    fn it_ends_after_its_repeats_and_stops_when_told() {
        let notes = vec![segment::build::note(0, 0, 384, 0, 69, 127)];
        let mut player = start(&piece([1, 1000, 0, 0, 768, 0], 120.0, notes.clone()));
        levels(&mut player, 1.2);
        assert!(player.playing().is_none(), "768 ticks, then all 1000: 1.15 seconds");

        let mut player = start(&piece([9, 768, 0, 0, 768, 0], 120.0, notes));
        levels(&mut player, 0.1);
        player.stop_all();
        assert!(player.playing().is_none());
        levels(&mut player, 2.2);
        assert!(levels(&mut player, 0.2).iter().all(|&level| level == 0.0));
    }

    #[test]
    fn notes_without_an_instrument_are_reported() {
        let mut piece = piece([0, 768, 0, 0, 0, 0], 120.0, vec![segment::build::note(0, 0, 10, 0, 69, 100)]);
        piece.instruments = vec![segment::build::instrument(0x106, 0, 0xe3, 64, 100, 0)];
        let parsed = Arc::new(segment::parse(&piece.bytes()).unwrap());
        let play = Play { segment: parsed, collection: Some(collection()), repeats: 0, length: 768, start: 0, loop_start: 0, loop_end: 0 };
        assert_eq!(play.silent_notes().len(), 1);
    }
}
