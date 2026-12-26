use super::*;

#[test]
fn recent_colors_are_all_different() {
    let skin = |hue| Skin { hue, ..Skin::BRAND };
    let seen = [10.0, 355.0, 30.0, 200.0, 40.0, 190.0].map(skin).to_vec();
    let hues = |count| distinct(seen.clone(), count).iter().map(|s| s.hue).collect::<Vec<_>>();
    assert_eq!(hues(9), [10.0, 200.0, 40.0]);
    assert_eq!(hues(2), [10.0, 200.0]);
    assert!(hues(0).is_empty());
}

#[test]
fn a_reduced_picture_keeps_its_colors() {
    // Moitié gauche bleue, moitié droite rouge (BGRA).
    let (width, height) = (200, 130);
    let picture: Vec<[u8; 4]> = (0..width * height)
        .map(|i| {
            if i % width < width / 2 {
                [90, 60, 10, 255]
            } else {
                [30, 40, 210, 255]
            }
        })
        .collect();
    let sample = reduced(&picture, width, height);
    assert_eq!(sample.len(), (SIDE * SIDE) as usize);
    assert_eq!(
        (sample[0], sample[SIDE as usize - 1]),
        ([10, 60, 90, 255], [210, 40, 30, 255])
    );
}
