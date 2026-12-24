//! Les IMAGES des titres que cette zone nomme sans en avoir l'adresse (statistiques, salle, notifications) :
//! le moteur la FORME d'après l'identifiant (`mediaImageUrl`), sans rien demander à personne.
use std::collections::HashMap;

use tentacle_client::{
    Client, MediaImageRequest, PlaybackAddressAnswer, PlaybackAddressIntent, PlaybackAnswer, PlaybackIntent,
};

/// La hauteur d'une vignette de liste — et de toute affiche lue seulement pour sa couleur.
pub(crate) const THUMB: f64 = 120.0;

/// L'image `kind` (`Primary`, `Backdrop`, `Logo`) d'un titre, à cette hauteur ; `None` : identifiant refusé.
pub(crate) async fn address(client: &Client, item_id: &str, kind: &str, height: f64) -> Option<String> {
    let intent = PlaybackIntent::Address(Box::new(PlaybackAddressIntent::MediaImageUrl {
        item_id: item_id.to_owned(),
        image_type: kind.to_owned(),
        request: Some(MediaImageRequest {
            height: Some(height),
            quality: Some(85.0),
            ..Default::default()
        }),
    }));
    match client.ask(intent).await {
        Ok(PlaybackAnswer::Address(answer)) => match *answer {
            PlaybackAddressAnswer::MediaImageUrl(url) => url,
            _ => None,
        },
        _ => None,
    }
}

/// L'affiche de chacun de ces titres, par identifiant.
pub(crate) async fn posters(client: Client, ids: Vec<String>, height: f64) -> HashMap<String, String> {
    let mut found = HashMap::with_capacity(ids.len());
    for id in ids {
        if let Some(url) = address(&client, &id, "Primary", height).await {
            found.insert(id, url);
        }
    }
    found
}
