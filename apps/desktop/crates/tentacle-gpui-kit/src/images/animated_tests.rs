use super::*;
use crate::images::animated_sample::sample_gif;

#[test]
fn une_image_se_reduit_a_sa_boite_sans_jamais_grandir() {
    assert_eq!(fit_within(440, 248, (160, 96)), (160, 90));
    assert_eq!(fit_within(100, 50, (320, 192)), (100, 50));
    assert_eq!(fit_within(0, 0, (10, 10)), (1, 1));
}

#[test]
fn une_trame_trop_breve_dure_cent_millisecondes() {
    assert_eq!(frame_delay_ms(0, 1), 100);
    assert_eq!(frame_delay_ms(10, 1), 100);
    assert_eq!(frame_delay_ms(60, 1), 60);
    assert_eq!(frame_delay_ms(150, 2), 75);
    assert_eq!(frame_delay_ms(5, 0), 100);
}

#[test]
fn un_gif_anime_garde_toutes_ses_trames_et_leur_rythme() {
    let bytes = sample_gif(6, 40, 20).unwrap();
    let image = decode_frames(&bytes, (20, 20)).unwrap();
    assert_eq!(image.frame_count(), 6);
    let size = image.size(0);
    assert_eq!(
        (size.width.0, size.height.0),
        (20, 10),
        "réduit à la boîte, proportions gardées"
    );
    assert_eq!(image.delay(3).numer_denom_ms(), (60, 1));
}

#[test]
fn les_trames_sont_bornees() {
    let bytes = sample_gif(MAX_FRAMES as u32 + 5, 4, 4).unwrap();
    assert_eq!(decode_frames(&bytes, (4, 4)).unwrap().frame_count(), MAX_FRAMES);
}

#[test]
fn une_image_fixe_donne_une_seule_trame() {
    let mut png = Vec::new();
    image::RgbaImage::new(8, 8)
        .write_to(&mut std::io::Cursor::new(&mut png), image::ImageFormat::Png)
        .unwrap();
    assert_eq!(decode_frames(&png, (8, 8)).unwrap().frame_count(), 1);
    assert!(decode_frames(b"pas une image", (8, 8)).is_err());
}
