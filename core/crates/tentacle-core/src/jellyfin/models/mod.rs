//! Les MODÈLES de Jellyfin que tous les domaines partagent — axe 2.
//!
//! Le pendant de `packages/shared/src/types/media.ts` : un titre
//! (`MediaItem`), ses données d'utilisateur (`UserItemData`), ses sources et
//! ses flux (`MediaSource`, `MediaStream`), une bibliothèque (`LibraryView`).
//!
//! Trois règles, les mêmes pour tous :
//! - les NOMS sont ceux de l'API de Jellyfin (`PascalCase`) et ne se renomment
//!   pas : ils traversent le réseau et la porte ;
//! - la lecture est TOLÉRANTE (`lenient`) : un champ absent, `null` ou du
//!   mauvais type vaut `None`, jamais un titre perdu ;
//! - rien d'absent n'est réécrit : un titre rendu à un client a la forme qu'il
//!   avait en sortant de Jellyfin, réduite aux champs connus d'ici.
//!
//! Un domaine qui a besoin d'un champ de plus l'AJOUTE au modèle (facultatif,
//! même nom que l'API) : il ne se fait pas son propre titre.

mod item;
pub(crate) mod lenient;
mod media;
mod parts;
mod user_data;

pub use item::MediaItem;
pub use media::{MediaSource, MediaStream, TextOrNumber, TranscodeReasons};
pub use parts::{
    ChapterInfo, ExternalUrl, LatestAdditions, Person, RemoteTrailer, Studio, TrickplayInfo, TrickplayManifest,
};
pub use user_data::{LibraryView, UserItemData};

#[cfg(test)]
mod tests;
