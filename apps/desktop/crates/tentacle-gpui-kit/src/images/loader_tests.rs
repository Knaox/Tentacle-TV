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
        let image = decode(&png, cap).expect("décodage");
        let size = image.size(0);
        (size.width.0, size.height.0)
    };
    assert_eq!(size("u#gpui-decode=32x16,blur=2"), (32 + 12, 16 + 12));
    assert_eq!(size("u#gpui-decode=32x16"), (8, 4), "nette : jamais agrandie");
}
