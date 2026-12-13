//! Where a scaled HUD sprite lands on the screen, for the HUD size mod
//! (`mods/hud_scale.rs`). Kept here, not in the mod, so that its unit tests
//! run in `./port check` (tests in `mods/` never run).
//!
//! Each axis of a sprite is mapped from the game's pixels to the screen by a
//! straight line, `offset + value * scale`. A sprite's two edges are each
//! mapped and rounded to whole pixels, so sprites that touch in the original
//! touch on the screen too, at any scale. Rounding only the start and keeping
//! the scaled length left a gap of up to a pixel between them (Drakan's health
//! orb, two halves 35 pixels wide: a dark line at column 96 at 1920x1080 and
//! HUD size 125%, scale 1.7578).

/// One axis's mapping from the game's pixels to the screen's.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AxisMap {
    pub offset: f32,
    pub scale: f32,
}

impl AxisMap {
    /// Grows away from `anchor`, which stays where it is.
    pub fn away_from(anchor: f32, scale: f32) -> AxisMap {
        AxisMap { offset: anchor * (1.0 - scale), scale }
    }

    /// The thirds rule for a sprite from `start` with `length` on an axis of
    /// `screen` pixels: by where its centre is, it keeps to the near edge or
    /// to the middle, and its distance from that grows by `scale`.
    pub fn thirds(start: f32, length: f32, screen: f32, scale: f32) -> AxisMap {
        let centre = start + length / 2.0;
        let anchor = if centre < screen / 3.0 {
            0.0
        } else if centre > screen * 2.0 / 3.0 {
            screen
        } else {
            screen / 2.0
        };
        AxisMap::away_from(anchor, scale)
    }

    /// Puts the game's `start` at `at` on the screen.
    pub fn moved_to(start: f32, at: f32, scale: f32) -> AxisMap {
        AxisMap { offset: at - start * scale, scale }
    }

    pub fn at(self, value: f32) -> f32 {
        self.offset + value * self.scale
    }

    /// The screen pixels a sprite from `start` with `length` covers: its
    /// first and its end, both whole.
    pub fn span(self, start: f32, length: f32) -> (f32, f32) {
        (self.at(start).round(), self.at(start + length).round())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const HEIGHTS: [f32; 10] = [720.0, 768.0, 800.0, 900.0, 1024.0, 1080.0, 1200.0, 1440.0, 1600.0, 2160.0];

    /// Drakan's HUD scales for "75%" to "150%" at `height` (as `hud_scale.rs`).
    fn scales(height: f32) -> Vec<f32> {
        [0.75f32, 1.0, 1.25, 1.5].iter().map(|&size| {
            let scale = size * height / 768.0;
            if size >= 1.0 { scale.max(1.0) } else { scale }
        }).collect()
    }

    /// Screen widths for `height`: 4:3, 16:10, 16:9 and 21:9.
    fn widths(height: f32) -> [f32; 4] {
        [height * 4.0 / 3.0, height * 1.6, (height * 16.0 / 9.0).round(), (height * 64.0 / 27.0).round()]
    }

    #[test]
    fn the_health_orbs_two_halves_touch_at_every_size() {
        // The halves of the red ball: 35 pixels each, at slide + 10 and slide
        // + 45 (slide 10 once in, less while it slides in).
        for height in HEIGHTS {
            for width in widths(height) {
                for scale in scales(height) {
                    for slide in [0.0, 3.5, 10.0] {
                        let (left, right) = (slide + 10.0, slide + 45.0);
                        let a = AxisMap::thirds(left, 35.0, width, scale).span(left, 35.0);
                        let b = AxisMap::thirds(right, 35.0, width, scale).span(right, 35.0);
                        assert_eq!(a.1, b.0, "gap or overlap at {width}x{height}, scale {scale}, slide {slide}: {a:?} {b:?}");
                    }
                }
            }
        }
    }

    #[test]
    fn the_orbs_known_gap_is_closed() {
        // 1920x1080 at 125%: the left half ended at 96.52, the right one
        // started at 97.
        let scale = 1.25 * 1080.0 / 768.0;
        let a = AxisMap::thirds(20.0, 35.0, 1920.0, scale).span(20.0, 35.0);
        let b = AxisMap::thirds(55.0, 35.0, 1920.0, scale).span(55.0, 35.0);
        assert_eq!((a, b), ((35.0, 97.0), (97.0, 158.0)));
    }

    #[test]
    fn pieces_in_a_row_around_an_anchor_touch() {
        // A bar of 64-pixel pieces across the bottom centre, as the
        // inventory bar grows around it, and rows of 9 pixels downwards.
        for height in HEIGHTS {
            for width in widths(height) {
                for scale in scales(height) {
                    let map = AxisMap::away_from((width / 2.0).floor(), scale);
                    let start = (width / 2.0).floor() - 160.0;
                    for piece in 0..5 {
                        let (a, b) = (start + piece as f32 * 64.0, start + (piece + 1) as f32 * 64.0);
                        assert_eq!(map.span(a, 64.0).1, map.span(b, 64.0).0, "{width}x{height}, scale {scale}, piece {piece}");
                    }
                    let map = AxisMap::away_from(height, scale);
                    for row in 0..4 {
                        let (a, b) = (height - 100.0 + row as f32 * 9.0, height - 91.0 + row as f32 * 9.0);
                        assert_eq!(map.span(a, 9.0).1, map.span(b, 9.0).0, "{width}x{height}, scale {scale}, row {row}");
                    }
                }
            }
        }
    }

    #[test]
    fn the_maps_match_the_rules_they_replace() {
        // Thirds: from the left edge, the right edge and the middle.
        assert_eq!(AxisMap::thirds(20.0, 35.0, 1920.0, 2.0).at(20.0), 40.0);
        assert_eq!(AxisMap::thirds(1880.0, 20.0, 1920.0, 2.0).at(1880.0), 1840.0);
        assert_eq!(AxisMap::thirds(950.0, 20.0, 1920.0, 2.0).at(950.0), 940.0);
        // A text line moved as a whole: its start goes where asked, glyphs
        // follow at the scale.
        let line = AxisMap::moved_to(100.0, 250.0, 1.5);
        assert_eq!((line.at(100.0), line.at(110.0)), (250.0, 265.0));
    }
}
