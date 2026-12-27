//! LA PHOTO DU COMPTE envoyée à Jellyfin (C-29) — `useAvatarUpload` de l'ancien web : un
//! personnage de la troupe ou une image importée part en `POST /Users/<id>/Images/Primary`,
//! en base64, avec le type de l'image en `Content-Type` (Jellyfin y lit le format). La photo
//! suit le compte sur tous les clients Jellyfin ; avec ou sans serveur Tentacle, le même geste,
//! avec le jeton du compte (aucune capacité serveur : CLAUDE.md, « Avatars »).

use serde::{Deserialize, Serialize};
use serde_json::Value;
use ts_rs::TS;

use crate::context::CoreContext;
use crate::door::Refusal;
use crate::jellyfin::JellyfinRequest;

/// L'image en base64 la plus lourde acceptée (≈ 6 Mo d'image) : une photo de profil, pas un fichier.
pub const MAX_PHOTO_BASE64: usize = 8 * 1024 * 1024;

/// La photo posée : sa nouvelle étiquette (`PrimaryImageTag`), qui en change l'adresse.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct AvatarPhoto {
    pub image_tag: Option<String>,
}

/// Le type d'une image acceptée — une liste FERMÉE (celles que Jellyfin 10.11 sait garder).
pub fn photo_content_type(content_type: &str) -> Option<&'static str> {
    match content_type.trim().to_ascii_lowercase().as_str() {
        "image/jpeg" | "image/jpg" => Some("image/jpeg"),
        "image/png" => Some("image/png"),
        "image/webp" => Some("image/webp"),
        _ => None,
    }
}

/// Une image base64 recevable : non vide, pas trop lourde, de l'alphabet base64 seulement.
pub fn photo_is_acceptable(image: &str) -> bool {
    !image.is_empty()
        && image.len() <= MAX_PHOTO_BASE64
        && image
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'+' | b'/' | b'='))
}

/// Envoie la photo du compte de la session ; refus `avatars.bad_image` pour une image refusée
/// avant tout envoi, `no_session` sans compte, sinon le refus de Jellyfin.
pub async fn upload_photo(context: &CoreContext, image: &str, content_type: &str) -> Result<AvatarPhoto, Refusal> {
    let Some(kind) = photo_content_type(content_type).filter(|_| photo_is_acceptable(image)) else {
        return Err(Refusal("avatars.bad_image"));
    };
    let user_id = context.session.user_id().ok_or(Refusal("no_session"))?;
    let jellyfin = context.jellyfin()?;
    let path = format!("/Users/{user_id}/Images/Primary");
    jellyfin
        .execute(JellyfinRequest::post(path).raw(image.as_bytes().to_vec(), kind))
        .await?;
    // La nouvelle étiquette : l'adresse de la photo change avec elle (cache des images compris).
    // Un jeton de profil ne relit pas son compte : la photo est partie, « Qui regarde ? » dira son étiquette.
    let Ok(me) = jellyfin.get::<Value>("/Users/Me", &[]).await else {
        return Ok(AvatarPhoto { image_tag: None });
    };
    let image_tag = me.get("PrimaryImageTag").and_then(Value::as_str).map(str::to_owned);
    // Retenue : les listes tenues d'un cache (serveur, annuaire du direct) la montrent aussitôt (`posted`).
    super::posted::note_posted(context, &user_id, image_tag.clone());
    // La photo est partie : une mémoire qui se refuse n'en fait pas un échec.
    let _ = crate::accounts::direct::current_changed(context).await;
    Ok(AvatarPhoto { image_tag })
}
