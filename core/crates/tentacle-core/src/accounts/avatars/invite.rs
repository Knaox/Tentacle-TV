//! L'invitation unique à choisir un avatar — pendant de `avatarInvite.ts` et
//! `avatarInviteSubject.ts` (shared). Une fois par sujet et par appareil.
//!
//! Pure : chaque client lit et écrit la liste des invités dans SON stockage,
//! sous la même clé. ⚠️ Clés traversées par une chaîne : jamais renommées.

use serde::{Deserialize, Serialize};
use serde_json::Value;
use ts_rs::TS;

use crate::family::rules::same_user_id;
use crate::text::is_js_whitespace;

pub const AVATAR_INVITE_SEEN_KEY: &str = "tentacle_avatar_invite_seen";
pub const AVATAR_INVITE_ROUND_KEY: &str = "tentacle_avatar_invite_round";
/// Le mobile en est au tour 2 (décision du 21/10).
pub const MOBILE_AVATAR_INVITE_ROUND: i64 = 2;

/// Les sujets déjà invités sur cet appareil : on n'en garde qu'une poignée.
const KEEP: usize = 20;

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct AvatarInviteContext {
    /// La plateforme invite (bureau, mobile).
    pub eligible: bool,
    /// Le compte, ou le profil invité de la session en cours.
    pub subject_id: Option<String>,
    /// Cette session peut changer cette photo.
    pub can_change_photo: bool,
    pub online: bool,
    /// D'après Jellyfin ; absent tant qu'il n'a pas répondu.
    #[serde(default)]
    #[ts(optional)]
    pub has_photo: Option<bool>,
    /// Un autre recouvrement de démarrage est ouvert, ou l'on regarde quelque chose.
    pub busy: bool,
    /// Les sujets déjà invités sur cet appareil (par la porte : lus par le cœur).
    #[serde(default)]
    pub invited: Vec<String>,
}

pub fn should_invite_to_avatars(context: &AvatarInviteContext) -> bool {
    let Some(subject_id) = context.subject_id.as_ref() else {
        return false;
    };
    context.eligible
        && context.can_change_photo
        && context.online
        && context.has_photo == Some(false)
        && !context.busy
        && !context.invited.contains(subject_id)
}

/// La liste lue dans le stockage ; une valeur absente ou abîmée vaut « personne ».
pub fn parse_invited_subjects(raw: Option<&str>) -> Vec<String> {
    serde_json::from_str::<Value>(raw.unwrap_or("[]"))
        .ok()
        .and_then(|parsed| {
            parsed
                .as_array()
                .map(|list| list.iter().filter_map(Value::as_str).map(str::to_owned).collect())
        })
        .unwrap_or_default()
}

/// La liste après l'invitation de `subject_id` : le plus récent en tête, sans doublon.
pub fn with_subject_invited(invited: &[String], subject_id: &str) -> Vec<String> {
    std::iter::once(subject_id.to_owned())
        .chain(invited.iter().filter(|id| id.as_str() != subject_id).cloned())
        .take(KEEP)
        .collect()
}

/// La liste sans `subject_id` : la galerie pourra lui être proposée de nouveau.
pub fn without_subject_invited(invited: &[String], subject_id: &str) -> Vec<String> {
    invited.iter().filter(|id| id.as_str() != subject_id).cloned().collect()
}

/// `Number.parseInt(text, 10)` : les blancs de tête sautés, un signe, puis les
/// chiffres de tête ; aucun chiffre : rien (`NaN`).
fn js_parse_int(text: &str) -> Option<i64> {
    let rest = text.trim_start_matches(is_js_whitespace);
    let (negative, digits) = match rest.as_bytes().first() {
        Some(b'-') => (true, &rest[1..]),
        Some(b'+') => (false, &rest[1..]),
        _ => (false, rest),
    };
    let length = digits.bytes().take_while(u8::is_ascii_digit).count();
    if length == 0 {
        return None;
    }
    let value = digits[..length].bytes().fold(0_i64, |total, digit| {
        total.saturating_mul(10).saturating_add(i64::from(digit - b'0'))
    });
    Some(if negative { -value } else { value })
}

/// Ce que donne le passage à un tour : les invités ont-ils été oubliés, et
/// ce qu'il faut écrire (rien : l'appareil y est déjà).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct AvatarInviteRound {
    /// Vrai si des sujets déjà invités ont été oubliés.
    pub forgot: bool,
    /// Les écritures à faire : `[clé, texte]`.
    #[serde(deserialize_with = "crate::wire::fixed")]
    pub writes: Vec<(&'static str, String)>,
}

/// Passe l'appareil au tour `round` s'il n'y est pas encore : un tour nouveau
/// oublie, une fois, les sujets déjà invités.
pub fn honor_avatar_invite_round(
    stored_round: Option<&str>,
    stored_invited: Option<&str>,
    round: i64,
) -> AvatarInviteRound {
    if js_parse_int(stored_round.unwrap_or("")).is_some_and(|stored| stored >= round) {
        return AvatarInviteRound {
            forgot: false,
            writes: Vec::new(),
        };
    }
    AvatarInviteRound {
        forgot: !parse_invited_subjects(stored_invited).is_empty(),
        writes: vec![
            (AVATAR_INVITE_SEEN_KEY, "[]".to_owned()),
            (AVATAR_INVITE_ROUND_KEY, round.to_string()),
        ],
    }
}

/// Un profil et sa photo (`PrimaryImageTag`).
#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct AvatarProfilePhoto {
    /// L'identifiant du profil (`id` d'une marque de profil, `userId` d'une liste).
    #[serde(alias = "userId")]
    pub id: String,
    pub image_tag: Option<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct AvatarInviteSubjectInput {
    pub account_id: Option<String>,
    #[serde(default)]
    #[ts(optional)]
    pub account_has_photo: Option<bool>,
    /// Le profil de la session de profil en cours ; rien en session personnelle.
    pub profile: Option<AvatarProfilePhoto>,
    /// Les profils lus chez le serveur (« Qui regarde ? »), s'il a répondu.
    #[serde(default)]
    #[ts(optional)]
    pub listed: Option<Vec<AvatarProfilePhoto>>,
    pub device_photo: bool,
}

/// QUI l'invitation habillerait, et s'il a déjà une photo.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct AvatarInviteSubject {
    pub subject_id: Option<String>,
    /// Absent tant que Jellyfin n'a pas répondu.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub has_photo: Option<bool>,
    pub can_change_photo: bool,
}

/// En session personnelle : le compte, sa photo d'après Jellyfin. En session
/// de profil : le PROFIL, sa photo d'après le serveur — la liste de « Qui
/// regarde ? » si elle a répondu, sinon la marque du profil.
pub fn avatar_invite_subject(input: &AvatarInviteSubjectInput) -> AvatarInviteSubject {
    let Some(profile) = input.profile.as_ref() else {
        return AvatarInviteSubject {
            subject_id: input.account_id.clone(),
            has_photo: input.account_has_photo,
            can_change_photo: true,
        };
    };
    let listed = input
        .listed
        .as_ref()
        .and_then(|listed| listed.iter().find(|candidate| same_user_id(&candidate.id, &profile.id)));
    let image_tag = listed.map_or(&profile.image_tag, |listed| &listed.image_tag);
    AvatarInviteSubject {
        subject_id: Some(profile.id.clone()),
        has_photo: Some(image_tag.is_some()),
        can_change_photo: input.device_photo,
    }
}
