//! Ce qu'on DIT d'un membre, de l'accès d'un compte, et de qui écrit — les
//! mêmes mots partout. Pendants de `watchTogether/memberPresentation.ts`,
//! `watchTogether/typingLabel.ts` et `types/watchTogetherAccess.ts` (shared).

use serde::{Deserialize, Serialize};
use serde_json::Value;
use ts_rs::TS;

use super::model::WtMember;

/// L'état d'un membre (l'anneau de son avatar).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub enum WtMemberStatus {
    None,
    Watching,
    Buffering,
    Error,
    Offline,
}

pub fn member_status(member: &WtMember) -> WtMemberStatus {
    if !member.online {
        WtMemberStatus::Offline
    } else if member.playback_error {
        WtMemberStatus::Error
    } else if member.buffering {
        WtMemberStatus::Buffering
    } else if member.in_playback {
        WtMemberStatus::Watching
    } else {
        WtMemberStatus::None
    }
}

/// La clé du libellé d'état (espace i18n `watchTogether`).
pub fn member_status_label_key(member: &WtMember) -> &'static str {
    if member.playback_error {
        "cantPlay"
    } else if member.buffering {
        "bufferingStatus"
    } else if member.in_playback {
        "watching"
    } else if member.online {
        "online"
    } else {
        "offline"
    }
}

/// Les réactions à portée de main du chat.
pub const WT_QUICK_REACTIONS: [&str; 6] = ["😂", "❤️", "🔥", "😮", "👍", "😭"];

/// « X est en train d'écrire… » : la clé i18n et ses paramètres.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(tag = "key", content = "params")]
#[ts(export)]
pub enum WtTypingLabel {
    #[serde(rename = "typingOne")]
    One { name: String },
    #[serde(rename = "typingTwo")]
    Two { a: String, b: String },
    #[serde(rename = "typingMany")]
    Many { name: String, count: f64 },
}

/// Rien : personne n'écrit. L'ordre est celui d'arrivée (le premier nommé).
pub fn typing_label(usernames: &[String]) -> Option<WtTypingLabel> {
    match usernames {
        [] => None,
        [name] => Some(WtTypingLabel::One { name: name.clone() }),
        [a, b] => Some(WtTypingLabel::Two {
            a: a.clone(),
            b: b.clone(),
        }),
        [name, others @ ..] => Some(WtTypingLabel::Many {
            name: name.clone(),
            count: others.len() as f64,
        }),
    }
}

/// L'ACCÈS d'un compte à Watch Together — il suit le droit SyncPlay de sa
/// politique Jellyfin. Les valeurs traversent le réseau : jamais renommées.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub enum WtAccess {
    /// « Créer et rejoindre ».
    Full,
    /// « Rejoindre seulement ».
    JoinOnly,
    /// « Interdit » : aucune trace de Watch Together.
    None,
}

/// Le code d'un refus pour défaut d'accès (403, corps `{ code }`).
pub const WT_ACCESS_DENIED: &str = "access_denied";

/// `SyncPlayAccess` de Jellyfin → l'accès. Absent ou inconnu : le plus fermé.
pub fn access_from_sync_play(value: &Value) -> WtAccess {
    match value.as_str() {
        Some("CreateAndJoinGroups") => WtAccess::Full,
        Some("JoinGroups") => WtAccess::JoinOnly,
        _ => WtAccess::None,
    }
}

/// Créer un salon, et y inviter.
pub fn may_create(access: WtAccess) -> bool {
    access == WtAccess::Full
}

/// Recevoir une invitation, l'accepter, entrer dans un salon.
pub fn may_join(access: WtAccess) -> bool {
    access != WtAccess::None
}

#[cfg(test)]
mod tests {
    use serde::Deserialize;
    use serde_json::json;

    use super::*;
    use crate::parity;

    #[derive(Deserialize)]
    #[serde(rename_all = "camelCase")]
    struct Input {
        member: WtMember,
        typing: Vec<String>,
        sync_play_access: Value,
    }

    #[test]
    fn matches_the_typescript_rule_on_the_shared_cases() {
        let cases = parity::load::<Input, Value>("watch_together/presentation.cases.json");
        assert!(cases.len() >= 16, "le jeu de cas communs est trop mince");
        for case in cases {
            let access = access_from_sync_play(&case.input.sync_play_access);
            let got = json!({
                "status": member_status(&case.input.member),
                "labelKey": member_status_label_key(&case.input.member),
                "typing": typing_label(&case.input.typing),
                "access": access,
                "mayCreate": may_create(access),
                "mayJoin": may_join(access),
            });
            assert!(
                super::super::parity_eq(&got, &case.expected),
                "{} : {got} ≠ {}",
                case.name,
                case.expected
            );
        }
    }
}

/// Le visage d'un avatar sans photo : sa couleur et son initiale (hors parité : l'ancien web
/// les calcule dans son composant, `WtAvatar`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct WtAvatarFace {
    #[serde(deserialize_with = "crate::wire::fixed")]
    pub color: crate::wire::FixedStr,
    pub initial: String,
    /// La photo du compte (`avatarUrl` : l'image Jellyfin, 64 de large) quand il en a une ; l'initiale
    /// reste dessous si elle ne vient pas.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub photo: Option<String>,
}

impl WtAvatarFace {
    pub fn of(name: &str) -> Self {
        Self {
            color: wt_avatar_color(name),
            initial: avatar_initial(name),
            photo: None,
        }
    }
}

/// L'adresse de la photo d'un compte (`avatarUrl` de `WatchTogetherRows.tsx`), s'il en a une. Le repère
/// (`tag`, le `PrimaryImageTag` que le serveur donne) entre dans l'adresse : une photo changée a une autre
/// adresse, que le cache des images ne confond pas avec l'ancienne (12/12). Sans repère (serveur d'avant) :
/// l'adresse d'avant.
pub fn member_photo(
    context: &crate::context::CoreContext,
    user_id: &str,
    has_avatar: bool,
    tag: Option<&str>,
) -> Option<String> {
    let jellyfin = context.jellyfin().ok().filter(|_| has_avatar)?;
    Some(jellyfin.url(
        &format!("/Users/{}/Images/Primary", crate::text::encode_uri_component(user_id)),
        &photo_query(tag),
    ))
}

/// Les paramètres de l'adresse d'une photo de membre (pur) : la taille, puis le repère s'il est connu.
pub fn photo_query(tag: Option<&str>) -> Vec<(&'static str, &str)> {
    let mut query = vec![("maxWidth", "64"), ("quality", "90")];
    if let Some(tag) = tag.filter(|tag| !tag.is_empty()) {
        query.push(("tag", tag));
    }
    query
}

/// Le visage d'un compte : l'initiale sur la couleur de son nom, et sa photo s'il en a une.
pub fn face_of(
    context: &crate::context::CoreContext,
    user_id: &str,
    name: &str,
    has_avatar: bool,
    tag: Option<&str>,
) -> WtAvatarFace {
    WtAvatarFace {
        photo: member_photo(context, user_id, has_avatar, tag),
        ..WtAvatarFace::of(name)
    }
}

/// Les couleurs des avatars sans photo (`wtAvatarColors.ts`).
pub const WT_AVATAR_COLORS: [&str; 6] = ["#7c3aed", "#db2777", "#4f46e5", "#9333ea", "#be185d", "#6d28d9"];

/// La couleur d'un avatar sans photo, tirée du nom (même hachage que l'ancien web, en UTF-16).
pub fn wt_avatar_color(name: &str) -> &'static str {
    let hash = name
        .encode_utf16()
        .fold(0_i32, |hash, unit| hash.wrapping_mul(31).wrapping_add(i32::from(unit)));
    let index = (i64::from(hash).unsigned_abs() % WT_AVATAR_COLORS.len() as u64) as usize;
    WT_AVATAR_COLORS[index]
}

/// L'initiale d'un avatar : la première lettre ou le premier chiffre, en capitale (`avatarInitial`).
pub fn avatar_initial(name: &str) -> String {
    let trimmed = name.trim();
    trimmed
        .chars()
        .find(|c| c.is_alphabetic() || c.is_ascii_digit())
        .or_else(|| trimmed.chars().next())
        .map_or_else(|| "?".to_owned(), |c| c.to_uppercase().collect())
}

#[cfg(test)]
mod avatar_tests {
    use super::*;

    #[test]
    fn la_couleur_et_l_initiale_d_un_avatar() {
        assert_eq!(wt_avatar_color("Knaoxtest"), wt_avatar_color("Knaoxtest"));
        assert!(WT_AVATAR_COLORS.contains(&wt_avatar_color("Knaoxtest2")));
        // « a » : 97 → 97 % 6 = 1.
        assert_eq!(wt_avatar_color("a"), WT_AVATAR_COLORS[1]);
        assert_eq!(avatar_initial("  élodie"), "É");
        assert_eq!(avatar_initial("_42"), "4");
        assert_eq!(avatar_initial(""), "?");
    }

    #[test]
    fn le_repere_de_la_photo_entre_dans_son_adresse() {
        let sized = vec![("maxWidth", "64"), ("quality", "90")];
        let mut tagged = sized.clone();
        tagged.push(("tag", "abc123"));
        assert_eq!(photo_query(Some("abc123")), tagged);
        // Un serveur d'avant ne dit aucun repère : l'adresse d'avant.
        assert_eq!(photo_query(None), sized);
        assert_eq!(photo_query(Some("")), sized);
    }
}
