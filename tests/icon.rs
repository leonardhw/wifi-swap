use std::collections::HashSet;
use wifi_swap::icon::{Badge, SIZE, rgba};

const ALL: [Badge; 5] = [
    Badge::A,
    Badge::B,
    Badge::Other,
    Badge::Switching,
    Badge::Disconnected,
];

#[test]
fn icons_are_full_rgba_squares_at_the_platform_size() {
    assert_eq!(SIZE, if cfg!(windows) { 32 } else { 64 });
    for badge in ALL {
        assert_eq!(rgba(badge).len(), (SIZE * SIZE * 4) as usize);
    }
}

#[test]
fn icons_are_rounded_tiles_with_transparent_corners() {
    let size = SIZE as usize;
    let last = size - 1;
    for badge in ALL {
        let pixels = rgba(badge);
        let alpha = |x: usize, y: usize| pixels[(y * size + x) * 4 + 3];
        for (x, y) in [(0, 0), (last, 0), (0, last), (last, last)] {
            assert_eq!(alpha(x, y), 0, "{badge:?} corner {x},{y}");
        }
        // The tile reaches the edges, so it is as large as the bar allows.
        assert!(alpha(size / 2, 1) > 200, "{badge:?} top edge");
    }
}

#[test]
fn every_state_has_a_different_shape_not_just_a_colour() {
    // The white glyph alone, so tile colours cannot tell states apart.
    let glyphs: HashSet<Vec<bool>> = ALL
        .iter()
        .map(|b| {
            rgba(*b)
                .chunks(4)
                .map(|p| p.iter().all(|&channel| channel > 200))
                .collect()
        })
        .collect();
    assert_eq!(glyphs.len(), ALL.len());
}
