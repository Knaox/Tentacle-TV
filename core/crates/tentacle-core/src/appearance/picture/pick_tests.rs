//! Les essais de la peau tirée d'une image (`pick.rs`). Les couleurs sont celles relevées sur de vraies images.
use super::*;

fn scene(parts: &[([u8; 3], usize)]) -> Vec<[u8; 4]> {
    let whole = |([r, g, b], count): &([u8; 3], usize)| vec![[*r, *g, *b, 255]; *count];
    parts.iter().flat_map(whole).collect()
}

fn skin(parts: &[([u8; 3], usize)]) -> Skin {
    skin_of(&scene(parts)).expect("une peau")
}

const NIGHT: [u8; 3] = [14, 18, 24];
const FACE: [u8; 3] = [196, 146, 116];
const LAMP: [u8; 3] = [226, 182, 120];
const WOOD: [u8; 3] = [92, 62, 40];
const SEA_BLUE: [u8; 3] = [30, 74, 130];

#[test]
fn a_blue_scene_with_a_red_coat_gives_both() {
    let skin = skin(&[([20, 70, 90], 900), ([200, 60, 50], 100)]);
    assert!(gap(skin.hue, 220.0) < 20.0, "fond {}", skin.hue);
    assert!(gap(skin.key_hue, 22.0) < 15.0, "vive {}", skin.key_hue);
}

/// « Même Black Clover, qui est plutôt bleu, j'ai des couleurs orange. »
#[test]
fn a_blue_title_is_blue_whatever_its_faces_and_its_lamps() {
    let skin = skin(&[(SEA_BLUE, 500), (NIGHT, 700), (FACE, 260), (LAMP, 60), (WOOD, 200)]);
    assert!(gap(skin.hue, 255.0) < 25.0, "fond {skin:?}");
    assert!(gap(skin.key_hue, 255.0) < 25.0, "vive {skin:?}");
    assert!(skin.key_chroma >= 0.1, "franche {skin:?}");
}

#[test]
fn a_green_title_is_green() {
    let skin = skin(&[([40, 110, 60], 500), (NIGHT, 500), (FACE, 200)]);
    assert!(gap(skin.key_hue, 148.0) < 20.0, "vive {skin:?}");
}

/// « Beaucoup de séries plutôt sombres, et du coup je me tape beaucoup de orange. »
#[test]
fn a_dark_picture_with_a_face_stays_sober() {
    for ground in [NIGHT, [18, 16, 14], [22, 20, 20]] {
        let skin = skin(&[(ground, 1600), (FACE, 220), (WOOD, 160)]);
        assert!(skin.is_pale(), "{skin:?}");
        assert!(skin.key_light > 0.84, "clair {skin:?}");
        assert!(skin.chroma < 0.03, "le fond aussi {skin:?}");
    }
}

#[test]
fn an_orange_desert_stays_orange_and_a_red_picture_red() {
    let desert = skin(&[([226, 128, 28], 900), ([120, 60, 14], 400)]);
    assert!(
        gap(desert.key_hue, 58.0) < 15.0 && desert.key_chroma > 0.14,
        "{desert:?}"
    );
    let red = skin(&[([150, 16, 22], 600), (NIGHT, 600)]);
    assert!(gap(red.key_hue, 20.0) < 10.0 && red.key_chroma > 0.14, "{red:?}");
}

#[test]
fn a_fire_in_the_blue_night_wins_over_the_night() {
    let skin = skin(&[([26, 66, 96], 1400), ([235, 84, 30], 200)]);
    assert!(gap(skin.hue, 240.0) < 20.0, "fond {skin:?}");
    assert!(gap(skin.key_hue, 35.0) < 20.0, "vive {skin:?}");
}

#[test]
fn a_yellow_poster_with_a_blue_corner_takes_blue_for_its_ground() {
    let skin = skin(&[([240, 215, 40], 600), ([20, 70, 140], 300)]);
    assert!(gap(skin.hue, 255.0) < 25.0, "fond {}", skin.hue);
    assert!(gap(skin.key_hue, 100.0) < 20.0, "vive {}", skin.key_hue);
}

#[test]
fn a_few_stray_pixels_are_not_a_color() {
    // Deux points roses dans une forêt : le vert de la forêt, pas le rose.
    let skin = skin(&[([30, 90, 70], 2000), ([190, 70, 200], 2)]);
    assert!(gap(skin.key_hue, 165.0) < 20.0, "{skin:?}");
}

#[test]
fn a_sepia_picture_is_champagne_and_a_mist_is_ice() {
    let sepia = skin(&[([150, 124, 96], 900), ([60, 48, 36], 900)]);
    assert!(
        (70.0..110.0).contains(&sepia.key_hue) && sepia.key_chroma < 0.08,
        "{sepia:?}"
    );
    let mist = skin(&[([190, 200, 206], 900), ([60, 68, 74], 900)]);
    assert!(gap(mist.key_hue, 230.0) < 30.0 && mist.is_pale(), "{mist:?}");
}

#[test]
fn a_grey_picture_stays_neutral_and_an_empty_one_has_none() {
    assert_eq!(skin_of(&scene(&[([90, 90, 90], 64)])), Some(Skin::GRAPHITE));
    assert!(skin_of(&[]).is_none() && skin_of(&[[200, 0, 0, 0]; 8]).is_none());
}

#[test]
fn a_hue_does_not_jump_on_its_way_from_red_to_orange() {
    let mut last = true_red(10.0);
    for tenth in 101..600 {
        let now = true_red(tenth as f32 / 10.0);
        assert!((0.0..0.25).contains(&(now - last)), "{tenth} : {last} → {now}");
        last = now;
    }
}
