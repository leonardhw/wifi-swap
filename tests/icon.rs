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
fn icons_are_full_rgba_squares() {
    for badge in ALL {
        assert_eq!(rgba(badge).len(), (SIZE * SIZE * 4) as usize);
    }
}

#[test]
fn every_state_has_a_different_shape_not_just_a_colour() {
    let glyphs: HashSet<Vec<bool>> = ALL
        .iter()
        .map(|b| {
            rgba(*b)
                .chunks(4)
                .map(|p| p == [255, 255, 255, 255])
                .collect()
        })
        .collect();
    assert_eq!(glyphs.len(), ALL.len());
}
