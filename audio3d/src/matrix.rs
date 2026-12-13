//! Four speakers' sound in two channels, for a receiver that gets the rear
//! speakers back out of stereo (Dolby Pro Logic and the like): the rear sound
//! goes into the left and right with opposite signs, more of it on its own
//! side. The shares are Pro Logic II's published ones; its 90 degree phase
//! shift of the rear channels is left out. Our own encoder, not compared with
//! a decoder.

/// A rear speaker's share in the channel of its own side, and in the other.
const NEAR: f32 = 0.8165;
const FAR: f32 = 0.5774;

/// Writes `quad` (front left, front right, rear left, rear right) into
/// `stereo`.
pub fn encode(quad: &[f32], stereo: &mut [f32]) {
    for (from, to) in quad.chunks_exact(4).zip(stereo.chunks_exact_mut(2)) {
        to[0] = from[0] - NEAR * from[2] - FAR * from[3];
        to[1] = from[1] + FAR * from[2] + NEAR * from[3];
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn of(quad: [f32; 4]) -> [f32; 2] {
        let mut stereo = [9.0; 2];
        encode(&quad, &mut stereo);
        stereo
    }

    #[test]
    fn the_front_speakers_stay_as_they_are() {
        assert_eq!(of([0.5, -0.25, 0.0, 0.0]), [0.5, -0.25]);
    }

    #[test]
    fn a_rear_speaker_goes_out_of_phase_mostly_to_its_side() {
        let [left, right] = of([0.0, 0.0, 1.0, 0.0]);
        assert!(left < 0.0 && right > 0.0 && -left > right, "{left} {right}");
        let [left, right] = of([0.0, 0.0, 0.0, 1.0]);
        assert!(left < 0.0 && right > 0.0 && right > -left, "{left} {right}");
        let [left, right] = of([0.0, 0.0, 1.0, 1.0]);
        assert_eq!(left, -right);
    }
}
