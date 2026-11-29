//! La troupe des avatars : les personnages qu'on peut prendre pour photo de
//! profil. Pendant de `avatars/avatarCatalog.ts` (shared).
//!
//! Choisir un personnage l'ENVOIE comme photo Jellyfin du compte, comme une
//! photo importée : il suit le compte, sans rien demander au serveur Tentacle
//! — aucune capacité, identique en direct. ⚠️ Les identifiants nomment des
//! fichiers et des clés de traduction : ils ne se renomment pas.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

/// Les trois collections, dans l'ordre de la galerie.
pub const AVATAR_COLLECTIONS: [&str; 3] = ["abyss", "cineclub", "creatures"];

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct AvatarCharacter {
    #[serde(deserialize_with = "crate::wire::fixed")]
    pub id: crate::wire::FixedStr,
    #[serde(deserialize_with = "crate::wire::fixed")]
    pub collection: crate::wire::FixedStr,
    /// La couleur de son fond imprimé : ce qu'on voit le temps que l'image arrive.
    #[serde(deserialize_with = "crate::wire::fixed")]
    pub tone: crate::wire::FixedStr,
    /// La façon dont il bouge quand on le survole : `float`, `wiggle`,
    /// `shiver`, `bounce`, `sway`, `doze`.
    #[serde(deserialize_with = "crate::wire::fixed")]
    pub temperament: crate::wire::FixedStr,
}

const fn character(
    id: &'static str,
    collection: &'static str,
    tone: &'static str,
    temperament: &'static str,
) -> AvatarCharacter {
    AvatarCharacter {
        id,
        collection,
        tone,
        temperament,
    }
}

pub const AVATAR_CHARACTERS: [AvatarCharacter; 36] = [
    character("huit", "abyss", "#65bfcd", "wiggle"),
    character("lanterne", "abyss", "#4c5e82", "sway"),
    character("jonas", "abyss", "#f5dc15", "float"),
    character("bulle", "abyss", "#7c629b", "shiver"),
    character("fine", "abyss", "#945770", "float"),
    character("machoire", "abyss", "#f56e38", "sway"),
    character("cape", "abyss", "#e9555d", "bounce"),
    character("plaid", "abyss", "#178483", "doze"),
    character("licorne", "abyss", "#b8a1cf", "float"),
    character("pince", "abyss", "#f5ae1d", "bounce"),
    character("valentin", "abyss", "#f44da0", "sway"),
    character("paulette", "abyss", "#86cdc0", "float"),
    character("mistigri", "cineclub", "#e8584a", "sway"),
    character("minuit", "cineclub", "#1178ad", "doze"),
    character("bambou", "cineclub", "#f5da13", "bounce"),
    character("goupil", "cineclub", "#14a35b", "wiggle"),
    character("caramel", "cineclub", "#7c568c", "bounce"),
    character("chargement", "cineclub", "#f5550a", "doze"),
    character("smoking", "cineclub", "#9f9a94", "sway"),
    character("coa", "cineclub", "#ea4f9e", "bounce"),
    character("biscuit", "cineclub", "#67bbc4", "shiver"),
    character("zapette", "cineclub", "#eb5735", "wiggle"),
    character("paillette", "cineclub", "#48577f", "wiggle"),
    character("encore", "cineclub", "#86ccc0", "doze"),
    character("comte", "creatures", "#874e67", "sway"),
    character("drap", "creatures", "#118281", "float"),
    character("bandelette", "creatures", "#f58919", "doze"),
    character("glorp", "creatures", "#465a80", "float"),
    character("frankie", "creatures", "#f46f37", "shiver"),
    character("flocon", "creatures", "#147baf", "bounce"),
    character("cassandre", "creatures", "#14a45d", "sway"),
    character("bip", "creatures", "#65bfce", "shiver"),
    character("braise", "creatures", "#7b619a", "wiggle"),
    character("orbite", "creatures", "#3a3535", "float"),
    character("pleinelune", "creatures", "#9a76ac", "sway"),
    character("somnambule", "creatures", "#b7a1ce", "doze"),
];

/// Les personnages d'une collection, dans l'ordre de la galerie.
pub fn avatars_of(collection: &str) -> Vec<AvatarCharacter> {
    AVATAR_CHARACTERS
        .into_iter()
        .filter(|avatar| avatar.collection == collection)
        .collect()
}

pub fn find_avatar(id: &str) -> Option<AvatarCharacter> {
    AVATAR_CHARACTERS.into_iter().find(|avatar| avatar.id == id)
}
