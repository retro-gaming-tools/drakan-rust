//! A lower sound quality, for games that let the player choose the rate and
//! bits of their output (FAKK 2's `s_khz` and `s_loadas8bit`): the runtime
//! mixes at `RATE` as always and brings the finished mix down, to the lower
//! rate by averaging and back up in straight lines, with 8 bits rounded to
//! their 256 levels in between. How the originals' libraries and Windows did
//! it wasn't compared.

use crate::RATE;

pub struct Quality {
    /// Frames of the mix for each frame of the output: 1, 2 or 4.
    factor: u32,
    eight_bit: bool,
    /// Frames summed towards the next output frame.
    count: u32,
    sum: [f32; 2],
    /// The two output frames the mix is drawn between.
    from: [f32; 2],
    to: [f32; 2],
}

impl Default for Quality {
    fn default() -> Quality {
        Quality::new(RATE, 16)
    }
}

impl Quality {
    /// An output of 11025, 22050 or 44100 Hz, 8 or 16 bits.
    pub fn new(rate: u32, bits: u32) -> Quality {
        let factor = (RATE / rate.max(1)).clamp(1, 4);
        Quality { factor, eight_bit: bits == 8, count: 0, sum: [0.0; 2], from: [0.0; 2], to: [0.0; 2] }
    }

    pub fn rate(&self) -> u32 {
        RATE / self.factor
    }

    pub fn bits(&self) -> u32 {
        if self.eight_bit { 8 } else { 16 }
    }

    /// Brings a block of a stereo pair of the mix down to the output's format.
    /// At 44100 Hz and 16 bits it's left as it is. Each pair of a mix with
    /// more speakers has its own `Quality`.
    pub fn apply(&mut self, mix: &mut [f32]) {
        if self.factor == 1 && !self.eight_bit {
            return;
        }
        for frame in mix.chunks_exact_mut(2) {
            self.count += 1;
            let along = self.count as f32 / self.factor as f32;
            for (side, value) in frame.iter_mut().enumerate() {
                self.sum[side] += *value;
                *value = self.from[side] + (self.to[side] - self.from[side]) * along;
            }
            if self.count == self.factor {
                self.from = self.to;
                self.to = self.sum.map(|sum| self.level(sum / self.factor as f32));
                (self.count, self.sum) = (0, [0.0; 2]);
            }
        }
    }

    /// A value as the output's bits hold it.
    fn level(&self, value: f32) -> f32 {
        if self.eight_bit { (value * 128.0).round().clamp(-128.0, 127.0) / 128.0 } else { value }
    }
}

#[cfg(test)]
mod tests {
    use super::Quality;

    fn stereo(frames: usize, value: impl Fn(usize) -> f32) -> Vec<f32> {
        (0..frames).flat_map(|n| [value(n), -value(n)]).collect()
    }

    #[test]
    fn full_quality_leaves_the_mix_alone() {
        let mix = stereo(64, |n| (n as f32 * 0.3).sin());
        let mut out = mix.clone();
        Quality::new(44_100, 16).apply(&mut out);
        assert_eq!(out, mix);
    }

    #[test]
    fn eight_bits_have_256_levels() {
        let mut out = stereo(4000, |n| n as f32 / 2000.0 - 1.0);
        Quality::new(44_100, 8).apply(&mut out);
        let mut levels: Vec<i32> = out.iter().map(|value| {
            assert_eq!((value * 128.0).fract(), 0.0);
            (value * 128.0) as i32
        }).collect();
        levels.sort_unstable();
        levels.dedup();
        assert_eq!(levels.len(), 256);
    }

    #[test]
    fn lower_rates_lose_the_high_frequencies_and_keep_the_low() {
        for (rate, factor) in [(11_025, 4), (22_050, 2)] {
            let mut quality = Quality::new(rate, 16);
            assert_eq!(quality.rate(), rate);
            // Every other frame up and down: above half of either rate.
            let mut high = stereo(400, |n| if n % 2 == 0 { 0.5 } else { -0.5 });
            quality.apply(&mut high);
            assert!(high.iter().all(|value| value.abs() < 1e-6));
            let mut steady = stereo(400, |_| 0.5);
            Quality::new(rate, 16).apply(&mut steady);
            assert!(steady[4 * factor..].chunks(2).all(|frame| frame == [0.5, -0.5]));
        }
    }

    #[test]
    fn blocks_join_without_a_seam() {
        let mix = stereo(300, |n| (n as f32 * 0.05).sin());
        let mut whole = mix.clone();
        Quality::new(11_025, 8).apply(&mut whole);
        let mut parts = mix;
        let mut quality = Quality::new(11_025, 8);
        let (first, rest) = parts.split_at_mut(2 * 37);
        quality.apply(first);
        quality.apply(rest);
        assert_eq!(parts, whole);
    }
}
