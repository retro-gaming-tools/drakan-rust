//! The room the Microsoft synthesizer puts its music in by default.
//!
//! Its own reverb (Waves' SimpleVerb) isn't documented as an algorithm, so
//! this is a stand-in with its documented defaults: a 1000 ms decay, high
//! frequencies gone almost at once, and a -10 dB mix at an even level. It's a
//! plain feedback delay network (after Jot), not a copy of SimpleVerb.

const LINES: usize = 8;
/// Primes, 27 to 51 ms at 22.05 kHz.
const LENGTHS: [usize; LINES] = [601, 691, 773, 839, 919, 997, 1061, 1129];
const DECAY_SECONDS: f32 = 1.0;
const MIX_DECIBELS: f32 = -10.0;

pub struct Reverb {
    lines: [Vec<f32>; LINES],
    places: [usize; LINES],
    last: [f32; LINES],
    feedback: [f32; LINES],
    dry: f32,
    wet: f32,
}

impl Reverb {
    pub fn new(rate: f64) -> Reverb {
        let rate = rate as f32;
        let mut reverb = Reverb {
            lines: std::array::from_fn(|line| vec![0.0; LENGTHS[line]]),
            places: [0; LINES],
            last: [0.0; LINES],
            feedback: std::array::from_fn(|line| 10f32.powf(-3.0 * LENGTHS[line] as f32 / (DECAY_SECONDS * rate))),
            dry: 0.0,
            wet: 1.0,
        };
        // Scale the wet signal to an impulse's own energy.
        let mut energy = 0.0;
        for frame in 0..(rate * DECAY_SECONDS) as usize {
            let input = if frame == 0 { 1.0 } else { 0.0 };
            let (left, right) = reverb.room(input);
            energy += (left * left + right * right) / 2.0;
        }
        reverb.clear();
        let mix = 10f32.powf(MIX_DECIBELS / 20.0);
        reverb.wet = mix / energy.sqrt();
        reverb.dry = (1.0 - mix * mix).sqrt();
        reverb
    }

    /// No room at all, so that tests measure the voices alone.
    #[cfg(test)]
    pub fn bypass(&mut self) {
        (self.dry, self.wet) = (1.0, 0.0);
    }

    pub fn clear(&mut self) {
        self.lines.iter_mut().for_each(|line| line.fill(0.0));
        self.last = [0.0; LINES];
    }

    fn room(&mut self, input: f32) -> (f32, f32) {
        let mut out = [0f32; LINES];
        for line in 0..LINES {
            let value = self.lines[line][self.places[line]];
            // Averaging two samples takes the top of the range away each time round.
            out[line] = (value + self.last[line]) * 0.5 * self.feedback[line];
            self.last[line] = value;
        }
        let spread = out.iter().sum::<f32>() * 2.0 / LINES as f32;
        let (mut left, mut right) = (0.0, 0.0);
        for line in 0..LINES {
            let mut next = out[line] - spread + input;
            if next.abs() < 1e-15 {
                next = 0.0;
            }
            self.lines[line][self.places[line]] = next;
            self.places[line] = (self.places[line] + 1) % LENGTHS[line];
            let signed = if line & 2 == 0 { out[line] } else { -out[line] };
            if line & 1 == 0 {
                left += signed;
            } else {
                right += signed;
            }
        }
        (left, right)
    }

    /// Puts interleaved stereo in the room.
    pub fn process(&mut self, samples: &mut [f32]) {
        for pair in samples.chunks_exact_mut(2) {
            let (left, right) = self.room((pair[0] + pair[1]) * 0.5);
            pair[0] = pair[0] * self.dry + left * self.wet;
            pair[1] = pair[1] * self.dry + right * self.wet;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::Reverb;

    #[test]
    fn an_impulse_keeps_its_energy_and_dies_away() {
        let mut reverb = Reverb::new(22_050.0);
        let mut sound = vec![0f32; 22_050 * 4];
        sound[..2].fill(1.0);
        reverb.process(&mut sound);
        let energy = |part: &[f32]| part.iter().map(|value| value * value).sum::<f32>() / 2.0;
        let whole = energy(&sound);
        assert!((whole - 1.0).abs() < 0.05, "energy {whole}");
        assert!(sound[2..4410].iter().any(|value| value.abs() > 0.001), "no tail");
        assert!(energy(&sound[22_050 * 3..]) < 1e-5, "still sounding after 1.5 s");
        assert!(sound.iter().all(|value| value.is_finite()));
        let side = |first: usize| sound[2..].iter().skip(first).step_by(2).map(|value| value * value).sum::<f32>();
        assert!((10.0 * (side(0) / side(1)).log10()).abs() < 1.0, "the tail leans to one side");
    }
}
