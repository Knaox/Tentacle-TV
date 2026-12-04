//! La MUSIQUE gardée (Octave) dans la base du moteur hors ligne — la couche
//! base de `core/musicKeep.ts` et `core/musicLibrary.ts` (offline-core) :
//! identifiants et chemins (`keys`), pochette d'un autre hôte (`art_url`),
//! mise en file d'un lot (`keep`), version d'un fichier remplacé (`version`),
//! titres et collections d'un compte (`library`). Mêmes tables (`files`, `claims`, `music_meta`,
//! `music_collections`, palier v11), même file, même contrôle d'espace.

pub mod art_url;
pub mod keep;
pub mod keys;
pub mod library;
pub mod version;

#[cfg(test)]
mod tests;
