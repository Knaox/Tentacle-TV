use super::*;

#[test]
fn an_image_is_the_same_at_any_size_and_from_any_host() {
    let card = "https://tele.exemple/Items/42/Images/Primary?tag=ab&maxWidth=356&quality=90#gpui-decode=178x267";
    let small = "http://192.168.1.2:8096/Items/42/Images/Primary?maxWidth=96&api_key=secret&tag=ab";
    assert_eq!(identity(card), "/Items/42/Images/Primary|ab");
    assert_eq!(key(card), key(small));
    // Une autre image du même titre, ou la même remplacée : une autre peau.
    assert_ne!(key(card), key("http://h/Items/42/Images/Backdrop/0?tag=ab"));
    assert_ne!(key(card), key("http://h/Items/42/Images/Primary?tag=cd"));
    assert_eq!(
        identity("https://image.tmdb.org/t/p/w342/x.jpg"),
        identity("https://image.tmdb.org/t/p/original/x.jpg")
    );
    assert!(!identity(small).contains("secret"));
}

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
    let sample = reduce(&picture, width, height);
    assert_eq!(sample.len(), (SIDE * SIDE) as usize);
    assert_eq!(
        (sample[0], sample[SIDE as usize - 1]),
        ([10, 60, 90, 255], [210, 40, 30, 255])
    );
}
