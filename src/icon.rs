//! Tray icons: coloured tiles with a white glyph, rendered from `assets/*.svg`.

use crate::switcher::Status;
use std::io::Cursor;

/// Windows draws tray icons at 32 px or less; macOS wants 64 px for retina.
pub const SIZE: u32 = if cfg!(windows) { 32 } else { 64 };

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

macro_rules! tray_png {
    ($state:literal) => {{
        #[cfg(windows)]
        let png = include_bytes!(concat!("../assets/tray-", $state, "-32.png"));
        #[cfg(not(windows))]
        let png = include_bytes!(concat!("../assets/tray-", $state, "-64.png"));
        png
    }};
}

pub fn rgba(badge: Badge) -> Vec<u8> {
    let png: &[u8] = match badge {
        Badge::A => tray_png!("a"),
        Badge::B => tray_png!("b"),
        Badge::Other => tray_png!("other"),
        Badge::Switching => tray_png!("switching"),
        Badge::Disconnected => tray_png!("disconnected"),
    };
    decode(png).expect("built-in icon is a valid PNG")
}

/// The assets are all 8-bit RGBA, so no conversion is needed.
fn decode(png: &[u8]) -> Result<Vec<u8>, png::DecodingError> {
    let mut reader = png::Decoder::new(Cursor::new(png)).read_info()?;
    let mut pixels = vec![0; (SIZE * SIZE * 4) as usize];
    reader.next_frame(&mut pixels)?;
    Ok(pixels)
}
