//! Les TUILES de « Qui regarde ? » avec un serveur, d'après sa réponse (`PickerProfilesDto`) :
//! nom, rôle, couleur, code PIN, blocage, profil du compte, profil en cours.

use serde::{Deserialize, Serialize};
use serde_json::Value;
use ts_rs::TS;

use super::client::profile_color_stops;
use super::iso_date::js_date_parse;
use super::picker_launch::is_picker_profile_locked;

/// Une tuile de « Qui regarde ? », prête à dessiner.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct PickerTile {
    pub user_id: String,
    pub name: String,
    /// `owner`, `member`, `guest`.
    pub kind: String,
    /// Les deux arrêts du dégradé de sa couleur.
    pub color_stops: [String; 2],
    /// Un code PIN protège ce profil : le choisir le demande.
    pub has_pin: bool,
    /// Bloqué à cet instant (trop d'essais), et jusqu'à quand (ISO).
    pub locked: bool,
    #[serde(default)]
    pub locked_until: Option<String>,
    pub locked_until_ms: Option<i64>,
    /// Le profil du compte lui-même.
    pub personal: bool,
    /// Le profil en cours sur cet appareil.
    pub current: bool,
    /// L'étiquette de sa photo Jellyfin (`imageTag` du serveur) ; rien : pas de photo.
    #[serde(default)]
    pub image_tag: Option<String>,
    /// L'adresse de sa photo chez le Jellyfin de la session (`tile_photo_request`) ; rien : pas
    /// de photo — l'initiale sur sa couleur, jamais une requête vouée au 404.
    #[serde(default)]
    pub photo_url: Option<String>,
}

/// La largeur demandée pour la photo d'une tuile (`UserAvatar.tsx` : le double de la taille
/// affichée, 132, arrondi à l'échelon — 256) et sa qualité.
pub const TILE_PHOTO_WIDTH: &str = "256";
pub const TILE_PHOTO_QUALITY: &str = "85";

/// La demande de la photo d'un profil à Jellyfin : son chemin et ses paramètres ; l'étiquette en
/// fait changer l'adresse quand la photo change. Sans étiquette : pas de photo, rien.
pub fn tile_photo_request(user_id: &str, image_tag: Option<&str>) -> Option<(String, [(&'static str, String); 3])> {
    let tag = image_tag.filter(|tag| !tag.is_empty())?;
    Some((
        format!("/Users/{user_id}/Images/Primary"),
        [
            ("maxWidth", TILE_PHOTO_WIDTH.to_owned()),
            ("quality", TILE_PHOTO_QUALITY.to_owned()),
            ("tag", tag.to_owned()),
        ],
    ))
}

/// Les tuiles, d'après la réponse du serveur (`PickerProfilesDto`).
pub fn tiles_of(listing: &Value, now: i64) -> Vec<PickerTile> {
    let current = listing.get("currentProfileId").and_then(Value::as_str);
    let profiles = listing.get("profiles").and_then(Value::as_array);
    profiles
        .into_iter()
        .flatten()
        .filter_map(|profile| {
            let text = |key: &str| profile.get(key).and_then(Value::as_str).map(str::to_owned);
            let flag = |key: &str| profile.get(key) == Some(&Value::Bool(true));
            let user_id = text("userId").filter(|id| !id.is_empty())?;
            let locked_until = text("lockedUntil");
            let [from, to] = profile_color_stops(text("color").as_deref().unwrap_or(""));
            Some(PickerTile {
                current: current == Some(user_id.as_str()),
                name: text("name").unwrap_or_default(),
                kind: text("kind").unwrap_or_default(),
                color_stops: [from.to_owned(), to.to_owned()],
                has_pin: flag("hasPin"),
                locked: is_picker_profile_locked(locked_until.as_deref(), now),
                locked_until_ms: locked_until.as_deref().and_then(js_date_parse),
                locked_until,
                personal: flag("personal"),
                image_tag: text("imageTag").filter(|tag| !tag.is_empty()),
                // Posée par la porte, qui connaît le Jellyfin de la session.
                photo_url: None,
                user_id,
            })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn a_tile_reads_its_photo_tag_and_asks_nothing_without_one() {
        let listing = json!({ "profiles": [
            { "userId": "u1", "name": "Inès", "kind": "owner", "color": "violet", "imageTag": "abc" },
            { "userId": "u2", "name": "Léo", "kind": "guest", "color": "teal", "imageTag": "" },
        ]});
        let tiles = tiles_of(&listing, 0);
        assert_eq!(tiles[0].image_tag.as_deref(), Some("abc"));
        assert_eq!(tiles[1].image_tag, None);
        let (path, query) = tile_photo_request("u1", tiles[0].image_tag.as_deref()).expect("une photo");
        assert_eq!(path, "/Users/u1/Images/Primary");
        assert_eq!(query[2], ("tag", "abc".to_owned()));
        // Sans étiquette : aucune adresse (jamais une requête vouée au 404).
        assert!(tile_photo_request("u2", tiles[1].image_tag.as_deref()).is_none());
    }
}
