use super::*;

#[test]
fn marqueur_de_decodage() {
    let (url, cap) = split_decode_cap("http://h/a?x=1#gpui-decode=320x480");
    assert_eq!(url, "http://h/a?x=1");
    assert_eq!(cap.map(|c| (c.width, c.height, c.contain)), Some((320, 480, false)));
    let (_, flou) = split_decode_cap("http://h/a#gpui-decode=48x27,blur=6");
    assert_eq!(flou.map(|cap| (cap.contain, cap.blur)), Some((false, 6)));
    let (_, vif) = split_decode_cap("http://h/a#gpui-decode=48x27,blur=6,sat=170");
    assert_eq!(vif.map(|cap| (cap.blur, cap.saturate)), Some((6, 170)));
    // En gris n'est pas « telle quelle ».
    let (_, gris) = split_decode_cap("http://h/a#gpui-decode=48x27,sat=0");
    assert_eq!(
        (gris.map(|cap| cap.saturate), flou.map(|cap| cap.saturate)),
        (Some(0), Some(100))
    );
    let (_, cap) = split_decode_cap("http://h/a#gpui-decode=500x120,contain");
    assert_eq!(cap.map(|c| (c.width, c.height, c.contain)), Some((500, 120, true)));
    assert_eq!(split_decode_cap("http://h/a").1, None);
}

/// D-39 : une petite source FLOUTÉE est agrandie à la taille demandée (plus sa marge de trois
/// rayons) ; nette, elle ne l'est jamais.
#[test]
fn une_image_flouee_est_agrandie_a_la_taille_demandee() {
    let mut png = Vec::new();
    image::RgbaImage::from_pixel(8, 4, image::Rgba([200, 60, 40, 255]))
        .write_to(&mut std::io::Cursor::new(&mut png), image::ImageFormat::Png)
        .expect("png");
    let size = |cap: &str| {
        let (_, cap) = split_decode_cap(cap);
        let image = decode("", &png, cap).expect("décodage");
        let size = image.size(0);
        (size.width.0, size.height.0)
    };
    assert_eq!(size("u#gpui-decode=32x16,blur=2"), (32 + 12, 16 + 12));
    assert_eq!(size("u#gpui-decode=32x16"), (8, 4), "nette : jamais agrandie");
}

/// I-7 : la reprise d'une carte ne garde que SA case de la planche — mêmes pixels, une fraction
/// des octets (3200 × 1800 : ~22 Mo ; une case de 320 × 180 : ~230 Ko).
#[test]
fn une_case_de_planche_est_decoupee_au_decodage() {
    // Une planche de 4 × 2 cases de 8 × 6, chaque case de sa couleur.
    let sheet = image::RgbaImage::from_fn(32, 12, |x, y| {
        image::Rgba([(x / 8) as u8 * 50, (y / 6) as u8 * 100, 7, 255])
    });
    let mut png = Vec::new();
    sheet
        .write_to(&mut std::io::Cursor::new(&mut png), image::ImageFormat::Png)
        .expect("png");
    let (_, cap) = split_decode_cap("u#gpui-decode=16x12,tile=4:2:3:1");
    assert_eq!(cap.and_then(|cap| cap.tile), Some([4, 2, 3, 1]));
    let image = decode("", &png, cap).expect("décodage");
    let size = image.size(0);
    assert_eq!((size.width.0, size.height.0), (8, 6), "la case seule, jamais agrandie");
    // BGRA : la case (3, 1) — rouge 150, vert 100.
    let bytes = image.as_bytes(0).expect("pixels");
    assert_eq!(&bytes[..4], &[7, 100, 150, 255]);
    assert_eq!(bytes.len(), 8 * 6 * 4);
    // Une case hors de la planche : la planche entière (rien de perdu).
    assert_eq!(tile_of(sheet.clone(), [4, 2, 9, 0]).dimensions(), (32, 12));
}
