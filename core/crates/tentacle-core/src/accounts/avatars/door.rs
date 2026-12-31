//! Les avatars par la PORTE. Les deux clés de l'invitation (stockage de
//! l'app) sont lues et écrites par le cœur.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::context::CoreContext;
use crate::door::Refusal;
use crate::host::HostError;

use super::catalog::{AVATAR_CHARACTERS, AVATAR_COLLECTIONS, AvatarCharacter};
use super::invite::{
    AVATAR_INVITE_ROUND_KEY, AVATAR_INVITE_SEEN_KEY, AvatarInviteContext, AvatarInviteRound, AvatarInviteSubject,
    AvatarInviteSubjectInput, avatar_invite_subject, honor_avatar_invite_round, parse_invited_subjects,
    should_invite_to_avatars, with_subject_invited, without_subject_invited,
};
use super::served::{AvatarPicture, served_character};
use super::upload::{AvatarPhoto, upload_photo};

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(tag = "type", rename_all = "camelCase", rename_all_fields = "camelCase")]
#[ts(export)]
pub enum AvatarsIntent {
    /// La troupe : collections et personnages, dans l'ordre de la galerie.
    Avatars,
    /// `shouldInviteToAvatars` : ouvrir la galerie d'elle-même ? Les sujets déjà
    /// invités sur cet appareil sont lus par le cœur (`context.invited` est ignoré).
    AvatarInvite { context: AvatarInviteContext },
    /// `avatarInviteSubject` : qui l'invitation habillerait.
    AvatarInviteSubject { input: AvatarInviteSubjectInput },
    /// Un sujet vient d'être invité (`invited`), ou la galerie doit lui être
    /// reproposée : la liste à garder sous `tentacle_avatar_invite_seen`.
    AvatarInvited { subject_id: String, invited: bool },
    /// `honorAvatarInviteRound` : passer l'appareil à ce tour de l'invitation.
    AvatarInviteRound {
        #[ts(type = "number")]
        round: i64,
    },
    /// La photo du compte de la session envoyée à Jellyfin (C-29) : `image` en base64,
    /// `content_type` : `image/jpeg`, `image/png` ou `image/webp`.
    AvatarUpload { image: String, content_type: String },
    /// L'image entière d'un personnage, servie par le serveur Tentacle : le recours d'une app qui n'a pas pu lire la sienne.
    AvatarServed { id: String },
}

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct AvatarTroupe {
    #[serde(deserialize_with = "crate::wire::fixed")]
    pub collections: [&'static str; 3],
    pub characters: Vec<AvatarCharacter>,
}

/// Les sujets déjà invités sur cet appareil, le plus récent en tête.
#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct AvatarInvitedList {
    pub invited: Vec<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(tag = "type", content = "data", rename_all = "camelCase")]
#[ts(export)]
pub enum AvatarsAnswer {
    Avatars(Box<AvatarTroupe>),
    AvatarInvite(bool),
    AvatarInviteSubject(AvatarInviteSubject),
    AvatarInvited(AvatarInvitedList),
    AvatarInviteRound(AvatarInviteRound),
    AvatarUpload(AvatarPhoto),
    AvatarServed(AvatarPicture),
}

pub async fn handle_avatars(context: &CoreContext, intent: AvatarsIntent) -> Result<AvatarsAnswer, Refusal> {
    let kept = &context.services.store;
    let host = |error: HostError| Refusal(error.code());
    Ok(match intent {
        AvatarsIntent::Avatars => AvatarsAnswer::Avatars(Box::new(AvatarTroupe {
            collections: AVATAR_COLLECTIONS,
            characters: AVATAR_CHARACTERS.to_vec(),
        })),
        AvatarsIntent::AvatarInvite {
            context: mut invitation,
        } => {
            invitation.invited =
                parse_invited_subjects(kept.get(AVATAR_INVITE_SEEN_KEY).await.map_err(host)?.as_deref());
            AvatarsAnswer::AvatarInvite(should_invite_to_avatars(&invitation))
        }
        AvatarsIntent::AvatarInviteSubject { input } => {
            AvatarsAnswer::AvatarInviteSubject(avatar_invite_subject(&input))
        }
        AvatarsIntent::AvatarInvited { subject_id, invited } => {
            let current = parse_invited_subjects(kept.get(AVATAR_INVITE_SEEN_KEY).await.map_err(host)?.as_deref());
            let next = if invited {
                with_subject_invited(&current, &subject_id)
            } else {
                without_subject_invited(&current, &subject_id)
            };
            // `JSON.stringify` d'une liste de textes.
            kept.set(
                AVATAR_INVITE_SEEN_KEY,
                &serde_json::Value::from(next.clone()).to_string(),
            )
            .await
            .map_err(host)?;
            AvatarsAnswer::AvatarInvited(AvatarInvitedList { invited: next })
        }
        AvatarsIntent::AvatarInviteRound { round } => {
            let stored_round = kept.get(AVATAR_INVITE_ROUND_KEY).await.map_err(host)?;
            let stored_invited = kept.get(AVATAR_INVITE_SEEN_KEY).await.map_err(host)?;
            let honored = honor_avatar_invite_round(stored_round.as_deref(), stored_invited.as_deref(), round);
            for (key, value) in &honored.writes {
                kept.set(key, value).await.map_err(host)?;
            }
            AvatarsAnswer::AvatarInviteRound(honored)
        }
        AvatarsIntent::AvatarUpload { image, content_type } => {
            AvatarsAnswer::AvatarUpload(upload_photo(context, &image, &content_type).await?)
        }
        AvatarsIntent::AvatarServed { id } => AvatarsAnswer::AvatarServed(served_character(context, &id).await?),
    })
}
