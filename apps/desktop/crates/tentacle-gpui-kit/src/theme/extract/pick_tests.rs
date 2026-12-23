//! Les essais de la peau tirée d'une image (`pick.rs`).
use super::*;

fn scene(parts: &[([u8; 3], usize)]) -> Vec<[u8; 4]> {
    let whole = |([r, g, b], count): &([u8; 3], usize)| vec![[*r, *g, *b, 255]; *count];
    parts.iter().flat_map(whole).collect()
}

#[test]
fn a_blue_scene_with_a_red_coat_gives_both() {
    let skin = skin_of(&scene(&[([20, 70, 90], 900), ([200, 60, 50], 100)])).expect("une peau");
    assert!(gap(skin.hue, 220.0) < 20.0, "fond {}", skin.hue);
    assert!(gap(skin.key_hue, 27.0) < 15.0, "vive {}", skin.key_hue);
}

#[test]
fn a_yellow_poster_with_a_blue_corner_takes_blue_for_its_ground() {
    let skin = skin_of(&scene(&[([240, 215, 40], 600), ([20, 70, 140], 300)])).expect("une peau");
    assert!(gap(skin.hue, 255.0) < 25.0, "fond {}", skin.hue);
    assert!(gap(skin.key_hue, 100.0) < 20.0, "vive {}", skin.key_hue);
}

#[test]
fn a_few_stray_pixels_are_not_a_color() {
    // Deux points roses dans une forêt : le corail d'office, pas le rose.
    let skin = skin_of(&scene(&[([30, 90, 70], 2000), ([190, 70, 200], 2)])).expect("une peau");
    assert!(gap(skin.key_hue, 325.0) > 25.0, "{skin:?}");
    assert!(gap(skin.key_hue, skin.hue) > APART, "la vive tranche : {skin:?}");
}

#[test]
fn a_red_coat_under_a_blue_light_is_still_red() {
    // Tout est turquoise, et le manteau à peine plus gris : aucun rouge dans ses pixels.
    let skin = skin_of(&scene(&[
        ([40, 130, 150], 900),
        ([18, 66, 80], 900),
        ([112, 122, 128], 60),
    ]));
    let skin = skin.expect("une peau");
    assert!(gap(skin.hue, 215.0) < 20.0, "fond {}", skin.hue);
    assert!(gap(skin.key_hue, 32.0) < 25.0, "vive {}", skin.key_hue);
}

#[test]
fn a_warm_picture_keeps_its_own_fire() {
    let skin = skin_of(&scene(&[
        ([90, 45, 20], 900),
        ([230, 120, 30], 200),
        ([60, 90, 110], 40),
    ]));
    let skin = skin.expect("une peau");
    assert!(gap(skin.key_hue, 60.0) < 20.0, "vive {}", skin.key_hue);
}

#[test]
fn a_grey_picture_stays_neutral_and_an_empty_one_has_none() {
    assert_eq!(skin_of(&scene(&[([90, 90, 90], 64)])), Some(Skin::GRAPHITE));
    assert!(skin_of(&[]).is_none() && skin_of(&[[200, 0, 0, 0]; 8]).is_none());
}
