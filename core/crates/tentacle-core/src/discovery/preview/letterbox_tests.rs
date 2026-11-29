//! Le letterbox, PAR LA PORTE : chaque image de `core/parity/discovery/previewLetterbox.cases.json`
//! rend la part utile et l'échelle que rend le TypeScript (`previewLetterbox.ts`).

use serde_json::{Value, json};

use super::letterbox::{CropGeometry, LetterboxFrame, letterbox_crop_scale};
use crate::host::testing::TestHost;
use crate::parity;

#[test]
fn the_letterbox_crop_matches_the_typescript_rule() {
    let cases = parity::load::<Value, Value>("discovery/previewLetterbox.cases.json");
    assert!(cases.len() >= 15, "le jeu de cas communs est trop mince");
    let host = TestHost::new();
    for case in cases {
        let reply = host.ask(json!({
            "domain": "discovery", "type": "previewLetterbox",
            "frame": case.input["frame"], "geometry": case.input["geometry"],
        }));
        assert_eq!(reply["status"], "ok", "{} : {reply}", case.name);
        parity::assert_same_json(&reply["data"], &case.expected, &case.name);
    }
}

#[test]
fn a_frame_read_in_place_crops_a_wide_film_and_nothing_in_doubt() {
    // 2,39:1 dans du 16:9, sur une image BGRA à la taille du lecteur (les octets dans l'ordre de mpv).
    let (width, height) = (64usize, 144usize);
    let bars = 18usize;
    let mut data = Vec::with_capacity(width * height * 4);
    for y in 0..height {
        for x in 0..width {
            let level = if y < bars || y >= height - bars {
                0
            } else {
                70 + ((x * 7 + y * 3) % 120) as u8
            };
            data.extend_from_slice(&[level, level, level, 255]);
        }
    }
    let wide = CropGeometry {
        source_aspect: 16.0 / 9.0,
        box_aspect: 16.0 / 9.0,
    };
    let scale = letterbox_crop_scale(&LetterboxFrame { data, width, height }, wide);
    assert!((scale - 1.333).abs() < 0.01, "{scale}");
    let black = LetterboxFrame {
        data: vec![0; width * height * 4],
        width,
        height,
    };
    assert_eq!(letterbox_crop_scale(&black, wide), 1.0);
}
