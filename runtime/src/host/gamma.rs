//! The gamma ramp a game sets through DirectDraw's `IDirectDrawGammaControl`, as Drakan's
//! *Brightness/Gamma* bar does. A graphics card of the time sent every colour through this
//! table on its way to the screen; here the window's shader does (`gl::Cover::draw_ramped`),
//! and screenshots go through `Ramp::apply`. The game's own picture stays as it is.

use crate::cpu::Cpu;

/// Shades in each of the ramp's three parts: red, green, blue.
const SHADES: usize = 256;
/// Entries of a ramp in the game's memory, 16 bits each.
const ENTRIES: usize = 3 * SHADES;

/// A ramp as the game wrote it: 256 values each for red, green and blue, 0 to 65535. The
/// screen shows their high bytes.
#[derive(Clone, PartialEq, Debug)]
pub struct Ramp(Vec<u16>);

impl Ramp {
    /// The ramp that changes nothing, as Windows starts with.
    pub fn even() -> Ramp {
        Ramp((0..ENTRIES).map(|index| ((index % SHADES) * 257) as u16).collect())
    }

    pub fn read(cpu: &Cpu, at: u32) -> Ramp {
        Ramp((0..ENTRIES as u32).map(|index| cpu.r16(at + index * 2)).collect())
    }

    pub fn write(&self, cpu: &mut Cpu, at: u32) {
        for (index, value) in self.0.iter().enumerate() {
            cpu.w16(at + index as u32 * 2, *value);
        }
    }

    /// Whether every colour stays as it is.
    pub fn changes_nothing(&self) -> bool {
        self.0.iter().enumerate().all(|(index, value)| (value >> 8) as usize == index % SHADES)
    }

    /// One shade of a colour (0 red, 1 green, 2 blue) as the screen shows it.
    fn shade(&self, colour: usize, value: u8) -> u8 {
        (self.0[colour * SHADES + value as usize] >> 8) as u8
    }

    /// Puts a picture of RGB bytes through the ramp.
    pub fn apply(&self, pixels: &mut [u8]) {
        for pixel in pixels.chunks_exact_mut(3) {
            for (colour, value) in pixel.iter_mut().enumerate() {
                *value = self.shade(colour, *value);
            }
        }
    }

    /// The ramp as a row of 256 RGBA pixels, for the shader.
    pub fn row(&self) -> Vec<u8> {
        (0..=u8::MAX).flat_map(|value| [self.shade(0, value), self.shade(1, value), self.shade(2, value), 255]).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The ramp Drakan's engine builds for a value of its bar (`Drakan.exe` 0x43a0e7).
    fn drakans(gamma: f64) -> Ramp {
        Ramp((0..ENTRIES).map(|index| ((((index % SHADES) << 8) as f64 / 65535.0).powf(1.0 / gamma) * 65535.0) as u16).collect())
    }

    #[test]
    fn the_even_ramp_changes_nothing() {
        assert!(Ramp::even().changes_nothing());
        let mut pixels: Vec<u8> = (0..=255).collect();
        pixels.truncate(255);
        let before = pixels.clone();
        Ramp::even().apply(&mut pixels);
        assert_eq!(pixels, before);
    }

    #[test]
    fn a_higher_gamma_brightens_the_middle_and_keeps_black_and_white() {
        let ramp = drakans(1.2);
        assert!(!ramp.changes_nothing());
        let mut pixels = [0, 0, 0, 64, 128, 192, 255, 255, 255];
        ramp.apply(&mut pixels);
        assert_eq!(pixels[..3], [0, 0, 0]);
        assert!(pixels[3] > 64 && pixels[4] > 128 && pixels[5] > 192, "{pixels:?}");
        assert!(pixels[6..].iter().all(|&value| value >= 254), "{pixels:?}");
        let mut darker = [128, 128, 128];
        drakans(0.6).apply(&mut darker);
        assert!(darker[0] < 128);
    }

    #[test]
    fn each_colour_has_its_own_part_of_the_ramp() {
        let mut values = Ramp::even().0;
        values[SHADES + 100] = 200 << 8;
        let ramp = Ramp(values);
        let mut pixels = [100, 100, 100];
        ramp.apply(&mut pixels);
        assert_eq!(pixels, [100, 200, 100]);
        assert_eq!(ramp.row()[400..404], [100, 200, 100, 255]);
    }
}
