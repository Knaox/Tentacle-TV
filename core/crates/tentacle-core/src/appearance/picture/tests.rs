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
    // Par le relais du serveur, ou chez un Jellyfin rangé sous un chemin : la même affiche.
    for prefix in ["/api/jellyfin", "/jellyfin"] {
        let relayed = format!("https://tele.exemple{prefix}/Items/42/Images/Primary?maxHeight=450&tag=ab");
        assert_eq!(key(&relayed), key(card), "{relayed}");
    }
    assert_eq!(identity("https://h/a/Images/x.jpg"), "/a/Images/x.jpg|");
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
    let sample = reduce(&picture, width, height, |[b, g, r, a]| [r, g, b, a]);
    assert_eq!(sample.len(), SIDE * SIDE);
    assert_eq!((sample[0], sample[SIDE - 1]), ([10, 60, 90, 255], [210, 40, 30, 255]));
}

#[test]
fn a_title_waits_for_its_backdrop_and_a_pale_one_borrows_from_its_poster() {
    let pale = Skin::new(240.0, 0.02, 245.0, 0.022, 0.87);
    let red = Skin::new(20.0, 0.08, 20.0, 0.19, 0.69);
    let [backdrop, pale_one, poster] = [Skin::BRAND, pale, red].map(Seen::Skin);
    // Le décor pas encore lu : rien, même si l'affiche est connue.
    assert_eq!(film_of(&[Seen::Unread, poster]), (None, vec![0]));
    assert_eq!(film_of(&[backdrop, Seen::Unread]), (Some(Skin::BRAND), vec![]));
    assert_eq!(film_of(&[pale_one, Seen::Unread]), (Some(pale), vec![1]));
    assert_eq!(film_of(&[pale_one, poster]), (Some(pale.voiced_by(Some(red))), vec![]));
    assert_eq!(film_of(&[pale_one, Seen::Blank]), (Some(pale), vec![]));
    // Un décor illisible : l'affiche parle.
    assert_eq!(film_of(&[Seen::Blank, poster]), (Some(red), vec![]));
    assert_eq!(film_of(&[Seen::Blank, Seen::Unread]), (None, vec![1]));
    assert_eq!(film_of(&[]), (None, vec![]));
}
