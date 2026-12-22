//! Tray icons, drawn in code: a coloured disc with a white glyph.

use crate::switcher::Status;

pub const SIZE: u32 = 32;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Badge {
    A,
    B,
    Other,
    Switching,
    Disconnected,
}

impl From<Status> for Badge {
    fn from(status: Status) -> Self {
        match status {
            Status::A => Badge::A,
            Status::B => Badge::B,
            Status::Other => Badge::Other,
            Status::Connecting => Badge::Switching,
            Status::Disconnected => Badge::Disconnected,
        }
    }
}

type Glyph = [&'static str; 7];

fn design(badge: Badge) -> ([u8; 3], Glyph) {
    match badge {
        Badge::A => (
            [22, 130, 80],
            [
                " ### ", "#   #", "#   #", "#####", "#   #", "#   #", "#   #",
            ],
        ),
        Badge::B => (
            [200, 85, 10],
            [
                "#### ", "#   #", "#   #", "#### ", "#   #", "#   #", "#### ",
            ],
        ),
        Badge::Other => (
            [35, 105, 200],
            [
                "     ", "     ", " ### ", " ### ", " ### ", "     ", "     ",
            ],
        ),
        Badge::Switching => (
            [120, 80, 180],
            [
                "     ", "     ", "     ", "# # #", "     ", "     ", "     ",
            ],
        ),
        Badge::Disconnected => (
            [110, 110, 110],
            [
                "     ", "#   #", " # # ", "  #  ", " # # ", "#   #", "     ",
            ],
        ),
    }
}

pub fn rgba(badge: Badge) -> Vec<u8> {
    const SCALE: u32 = 3;
    const LEFT: u32 = (SIZE - 5 * SCALE) / 2;
    const TOP: u32 = (SIZE - 7 * SCALE) / 2;

    let ([r, g, b], glyph) = design(badge);
    let radius = SIZE as f32 / 2.0;
    let mut pixels = Vec::with_capacity((SIZE * SIZE * 4) as usize);
    for y in 0..SIZE {
        for x in 0..SIZE {
            let in_glyph = x >= LEFT
                && y >= TOP
                && glyph
                    .get(((y - TOP) / SCALE) as usize)
                    .and_then(|row| row.as_bytes().get(((x - LEFT) / SCALE) as usize))
                    == Some(&b'#');
            if in_glyph {
                pixels.extend([255; 4]);
            } else {
                let (dx, dy) = (x as f32 + 0.5 - radius, y as f32 + 0.5 - radius);
                let coverage = (radius - dx.hypot(dy) + 0.5).clamp(0.0, 1.0);
                pixels.extend([r, g, b, (coverage * 255.0) as u8]);
            }
        }
    }
    pixels
}
