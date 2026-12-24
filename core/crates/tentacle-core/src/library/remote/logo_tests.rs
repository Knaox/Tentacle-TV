//! LE LOGO D'UN TITRE, par la porte : la même adresse d'un écran à l'autre.

use serde_json::json;

use super::cards_tests::jellyfin;
use super::fetch::Remote;
use super::tests::ask;
use crate::host::testing::TestHost;
use crate::library::cards::image_url::LOGO_HEIGHT;
use crate::playback::address::MediaAddressing;

/// Le logo d'un titre a UNE adresse, en direct comme par le serveur : la fiche qui remplace une carte ne change pas
/// de fichier, et le logo que la carte a fait venir est déjà là.
#[test]
fn the_logo_of_a_title_has_one_address_on_its_card_its_page_and_its_player() {
    let film = json!({ "Id": "m", "Name": "Film", "Type": "Movie", "ImageTags": { "Logo": "l" } });
    let next = json!({ "Id": "e", "Name": "E", "Type": "Episode", "SeriesId": "s", "ParentLogoItemId": "s",
        "ParentLogoImageTag": "sl" });
    for host in [TestHost::with_direct_session(), TestHost::with_server_session()] {
        jellyfin(&host);
        let sizes = json!({ "posterHeight": 450, "bannerHeight": 400, "logoHeight": LOGO_HEIGHT, "quality": 85 });
        let intent = json!({ "type": "cardModels", "items": [film, next], "imageSizes": sizes });
        let cards = ask(&host, intent)["data"].clone();
        let context = host.context();
        let remote = Remote::open(&context).expect("une session");
        let addressing = MediaAddressing::of(&context).expect("une session");
        for (rank, (item, path)) in [(&film, "/Items/m/Images/Logo"), (&next, "/Items/s/Images/Logo")]
            .into_iter()
            .enumerate()
        {
            let card = cards[rank]["logoUrl"].as_str().expect("un logo");
            assert!(
                card.contains(path) && card.contains("maxHeight=320&quality=90"),
                "{card}"
            );
            let page = crate::library::detail::view_images::logo_url(&remote, item);
            assert_eq!(page.as_deref(), Some(card));
            let player = crate::playback::watch::logo_url(&addressing, item).expect("un logo");
            assert_eq!(player, card, "en direct, sans la clé des flux");
        }
    }
}
