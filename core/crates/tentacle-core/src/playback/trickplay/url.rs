//! L'URL d'une planche trickplay — LA même sur toutes les plateformes.
//!
//! Portage à l'identique de `buildTrickplayTileUrl` (`jellyfin/trickplayUrl.ts`,
//! api-client). Elle vise le proxy Tentacle (`/items/…/trickplay/…`), qui la
//! sert avec un cache immuable d'un an : la carte de reprise et l'aperçu de la
//! barre de progression partagent la même entrée de cache.
//!
//! Le jeton passe en `api_key` : une image ne sait pas poser d'en-tête. Sur le
//! web, le cookie `tentacle_token` suffit — le paramètre ne part que s'il y a
//! un jeton. Ce que le TypeScript lisait du client (adresse, jeton) est ici un
//! paramètre.

use crate::offline::direct::query::encode_uri_component;
use crate::playback::js_number::js_number_string;

pub fn build_trickplay_tile_url(
    base_url: &str,
    access_token: Option<&str>,
    item_id: &str,
    media_source_id: &str,
    width: f64,
    tile_index: f64,
) -> String {
    let mut query = format!("mediaSourceId={}", encode_uri_component(media_source_id));
    // `if (accessToken)` : ni absent, ni vide.
    if let Some(token) = access_token.filter(|token| !token.is_empty()) {
        query.push_str("&api_key=");
        query.push_str(&encode_uri_component(token));
    }
    format!(
        "{base_url}/items/{item_id}/trickplay/{}/{}.jpg?{query}",
        js_number_string(width),
        js_number_string(tile_index)
    )
}
