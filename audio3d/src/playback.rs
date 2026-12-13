//! A sound being played: where it is, how it loops and how loud each side is.
//! A renderer's stream pulls its frames from it while rendering, so loops are
//! exact to the frame, whatever the renderer does with them.

use std::sync::Arc;

#[derive(Clone)]
pub struct Playback {
    /// Interleaved, `channels` a frame, at the sound's own rate.
    pub samples: Arc<Vec<f32>>,
    pub channels: usize,
    /// The next frame to take.
    pub position: usize,
    /// Plays left: 0 for ever.
    pub loops: u32,
    /// A loop starts again at the first frame and ends before the second. The
    /// last play goes on to the sound's end.
    pub span: (usize, usize),
    /// Left and right.
    pub gains: [f32; 2],
}

impl Playback {
    pub fn frames(&self) -> usize {
        self.samples.len() / self.channels.max(1)
    }

    /// Writes the next stereo frames into `out`, and returns how many: fewer
    /// than `out` holds only when the sound has ended.
    pub fn fill(&mut self, out: &mut [f32]) -> usize {
        let mut written = 0;
        for output in out.chunks_exact_mut(2) {
            let Some(frame) = self.next_frame() else { break };
            output.copy_from_slice(&frame);
            written += 1;
        }
        written
    }

    /// `fill` as one channel, the mean of left and right with their levels.
    pub fn fill_mono(&mut self, out: &mut [f32]) -> usize {
        let mut written = 0;
        for output in out.iter_mut() {
            let Some([left, right]) = self.next_frame() else { break };
            *output = (left + right) * 0.5;
            written += 1;
        }
        written
    }

    /// The next frame, left and right with their levels; none once the sound
    /// has ended.
    fn next_frame(&mut self) -> Option<[f32; 2]> {
        let channels = self.channels.max(1);
        let frames = self.frames();
        let end = self.span.1.min(frames);
        let start = self.span.0.min(end.saturating_sub(1));
        if self.loops != 1 && end > 0 && self.position >= end {
            if self.loops > 1 {
                self.loops -= 1;
            }
            self.position = (start + self.position - end).min(end - 1);
        }
        if self.position >= frames {
            return None;
        }
        let at = self.position * channels;
        let frame = [self.samples[at] * self.gains[0], self.samples[at + channels - 1] * self.gains[1]];
        self.position += 1;
        Some(frame)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The first channel's frames of a playback, as many as asked for.
    fn take(playback: &mut Playback, frames: usize) -> Vec<f32> {
        let mut out = vec![0.0; frames * 2];
        let written = playback.fill(&mut out);
        out.chunks(2).take(written).map(|frame| frame[0]).collect()
    }

    fn four(loops: u32, span: (usize, usize)) -> Playback {
        Playback { samples: Arc::new(vec![1.0, 2.0, 3.0, 4.0]), channels: 1, position: 0, loops, span, gains: [1.0, 1.0] }
    }

    #[test]
    fn played_once_it_ends_at_the_sounds_end_whatever_the_loop() {
        assert_eq!(take(&mut four(1, (1, 3)), 8), [1.0, 2.0, 3.0, 4.0]);
    }

    #[test]
    fn an_endless_loop_goes_back_to_its_start() {
        assert_eq!(take(&mut four(0, (2, 4)), 8), [1.0, 2.0, 3.0, 4.0, 3.0, 4.0, 3.0, 4.0]);
    }

    #[test]
    fn a_counted_loop_plays_that_often_and_then_the_rest() {
        let mut playback = four(3, (1, 3));
        assert_eq!(take(&mut playback, 16), [1.0, 2.0, 3.0, 2.0, 3.0, 2.0, 3.0, 4.0]);
        assert_eq!(playback.loops, 1);
    }

    #[test]
    fn it_goes_on_where_the_last_frames_stopped() {
        let mut playback = four(0, (0, 4));
        assert_eq!(take(&mut playback, 3), [1.0, 2.0, 3.0]);
        assert_eq!(take(&mut playback, 3), [4.0, 1.0, 2.0]);
    }

    #[test]
    fn each_side_has_its_gain_and_stereo_keeps_its_channels() {
        let mut playback = Playback { samples: Arc::new(vec![0.5, -0.5]), channels: 2, position: 0, loops: 1, span: (0, 1), gains: [0.5, 2.0] };
        let mut out = [0.0; 4];
        assert_eq!(playback.fill(&mut out), 1);
        assert_eq!(out[..2], [0.25, -1.0]);
    }

    #[test]
    fn as_one_channel_it_is_the_mean_of_both() {
        let mut playback = Playback { samples: Arc::new(vec![0.5, -0.25, 1.0, 0.0]), channels: 2, position: 0, loops: 1, span: (0, 2), gains: [1.0, 2.0] };
        let mut out = [9.0; 3];
        assert_eq!(playback.fill_mono(&mut out), 2);
        assert_eq!(out[..2], [0.0, 0.5]);
    }

    #[test]
    fn an_empty_sound_or_a_position_past_its_end_gives_nothing() {
        let mut empty = Playback { samples: Arc::new(Vec::new()), channels: 1, position: 0, loops: 0, span: (0, 0), gains: [1.0; 2] };
        assert_eq!(empty.fill(&mut [0.0; 4]), 0);
        let mut past = Playback { position: 9, ..four(1, (0, 4)) };
        assert_eq!(past.fill(&mut [0.0; 4]), 0);
    }
}
