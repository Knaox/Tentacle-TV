//! « Qui regarde ? » HORS de l'ouverture : « Changer de profil » a-t-il un sens, l'interrupteur
//! « Demander qui regarde à l'ouverture », et le VISAGE du sujet en cours — dans les deux modes.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::super::picker::PickerStay;
use super::super::picker_setting::set_launch;
use super::super::picker_tiles::tile_photo_request;
use super::board::{Listing, WhoTile};
use super::listing::{kept, read, with_server};
use crate::accounts::ask_direct;
use crate::accounts::direct::DirectAccountsIntent;
use crate::context::CoreContext;
use crate::door::Refusal;

/// Ce que l'app montre du sujet en cours, partout où son visage paraît.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct WhoFace {
    pub user_id: String,
    pub name: String,
    pub photo_url: Option<String>,
    /// Les deux teintes de son rond sans photo ; `null` : pas de famille à montrer, le dégradé de marque.
    pub color_stops: Option<[String; 2]>,
    pub guest: bool,
}

/// L'état de « Qui regarde ? » pour la session en cours.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct WhoOffer {
    /// « Changer de profil » a un sens : deux profils au moins, la famille le permet.
    pub can_switch: bool,
    /// L'administration permet la question à l'ouverture ; sinon la ligne le dit, sans interrupteur.
    pub allowed: bool,
    /// La ligne de réglage existe (l'administration la fait proposer d'office).
    pub asked: bool,
    /// L'interrupteur : l'appareil demande à la prochaine ouverture.
    pub proposes: bool,
    /// Le profil retenu par « Ne plus proposer », s'il vaut encore.
    pub stay_name: Option<String>,
    /// La session est celle d'un PROFIL, pas du compte de l'appareil.
    pub profile_session: bool,
    /// Le profil en cours a une photo ; `null` : on ne sait pas.
    pub has_photo: Option<bool>,
    /// « Gérer les profils » s'offre ici.
    pub manages: bool,
    pub tiles: Vec<WhoTile>,
    pub face: Option<WhoFace>,
}

fn face_of(tile: &WhoTile, colored: bool) -> WhoFace {
    WhoFace {
        user_id: tile.user_id.clone(),
        name: tile.name.clone(),
        photo_url: tile.photo_url.clone(),
        color_stops: colored.then(|| tile.color_stops.clone()),
        guest: tile.kind == "guest",
    }
}

/// L'offre, d'après la liste vue de la session. Règle PURE.
pub(super) fn offer_of(listing: Listing, user: Option<&str>) -> WhoOffer {
    let current = listing.current().cloned();
    let enough = listing.tiles.len() >= 2;
    let profile_session = listing.profile_session(user);
    let named = |id: &str| {
        listing
            .tiles
            .iter()
            .find(|tile| tile.id == id)
            .map(|tile| tile.name.clone())
    };
    let manages = listing.manager(false).is_some();
    match listing.setting.clone() {
        Some(setting) => WhoOffer {
            can_switch: setting.picker_required && enough,
            allowed: setting.allowed,
            asked: setting.asked,
            proposes: setting.proposes,
            stay_name: setting.stay_profile_id.as_deref().and_then(named),
            profile_session,
            has_photo: current.as_ref().map(|tile| tile.photo_url.is_some()),
            manages,
            face: current
                .as_ref()
                .map(|tile| face_of(tile, profile_session || setting.picker_required)),
            tiles: listing.tiles,
        },
        // En direct : dès deux comptes ; « Ne plus proposer » retient le compte en cours.
        None => {
            let stays = listing.stay.unwrap_or(false);
            WhoOffer {
                can_switch: enough,
                allowed: true,
                asked: enough,
                proposes: !stays,
                stay_name: stays.then(|| current.as_ref().map(|tile| tile.name.clone())).flatten(),
                profile_session: false,
                has_photo: None,
                manages,
                face: current.as_ref().map(|tile| face_of(tile, enough)),
                tiles: listing.tiles,
            }
        }
    }
}

/// Sans « Qui regarde ? » (serveur d'avant la Famille, aucun profil) : le compte de la session.
fn session_face(context: &CoreContext) -> Option<WhoFace> {
    let session = context.session.current()?;
    let tag = session
        .user
        .raw
        .get("PrimaryImageTag")
        .and_then(serde_json::Value::as_str);
    let photo_url = tile_photo_request(&session.user.id, tag)
        .and_then(|(path, query)| Some(context.jellyfin().ok()?.url(&path, &query)));
    Some(WhoFace {
        user_id: session.user.id.clone(),
        name: session.user.name.clone(),
        photo_url,
        color_stops: None,
        guest: false,
    })
}

/// L'offre de la session. Hors ligne : la dernière famille gardée (une séance de profil se sait sans réseau).
pub async fn offer(context: &CoreContext) -> Result<WhoOffer, Refusal> {
    let user = context.session.user_id();
    let listing = match read(context).await {
        Ok(listing) => listing,
        Err(refusal) => kept(context).await.ok_or(refusal)?,
    };
    let mut offer = offer_of(listing.seen_by(user.as_deref()), user.as_deref());
    if offer.face.is_none() {
        offer.face = session_face(context);
    }
    Ok(offer)
}

/// Le visage seul, jamais refusé : ce que la session sait, sans attendre la famille.
pub async fn face(context: &CoreContext) -> Option<WhoFace> {
    match offer(context).await {
        Ok(offer) => offer.face,
        Err(_) => session_face(context),
    }
}

/// L'interrupteur : allumé, l'appareil propose de nouveau ; éteint, il retient le profil en cours.
pub async fn set_asks(context: &CoreContext, on: bool) -> Result<WhoOffer, Refusal> {
    if with_server(context) {
        let current = offer(context).await?.tiles.into_iter().find(|tile| tile.current);
        let stay = current.filter(|_| !on).map(|tile| PickerStay {
            profile_id: tile.id,
            has_pin: tile.has_pin,
        });
        set_launch(context, stay.as_ref()).await?;
    } else {
        ask_direct(context, DirectAccountsIntent::DirectSetStay { remember: !on }).await?;
    }
    offer(context).await
}
