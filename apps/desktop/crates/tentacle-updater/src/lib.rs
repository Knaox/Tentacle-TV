//! LA MISE À JOUR DU BUREAU, côté SYSTÈME — ce qu'aucune règle ne décide :
//!
//! - `crypto`, `envelope` : l'enveloppe signée ed25519 du flux, l'empreinte des archives ;
//! - `layout` : où vit l'installation (paquet `.app`, AppImage, dossier par utilisateur),
//!   où se prépare la nouvelle copie et où attend l'ancienne ;
//! - `stage`, `verify` : extraire l'archive vérifiée À CÔTÉ de l'app et contrôler ce qu'elle
//!   contient (identité, version, architecture, signature) ;
//! - `swap` : l'échange atomique des deux copies, et le retour arrière ;
//! - `receipt` : le reçu d'une app de boutique d'Apple — l'environnement qu'il déclare (TestFlight
//!   ou App Store), lu sans dépendance ;
//! - `state` : la période d'essai (`probation.json`), écrite app fermée ;
//! - `spawn` : lancer un processus détaché (l'assistant, puis l'app relancée) ;
//! - `helper` : l'ASSISTANT de remplacement (`tentacle-update`), qui attend la fin de l'app,
//!   échange, relance, surveille la nouvelle version et revient à l'ancienne si elle meurt.
//!
//! La RÈGLE (quoi proposer, quand bloquer) est dans le moteur (`tentacle-core`
//! `app_update/`) ; le réseau et le pilote, dans `tentacle-gpui-shell` `update/`. Modèle :
//! `apps/desktop-cef/src/update/` et `docs/MISE-A-JOUR.md`.

pub mod authenticode;
pub mod crypto;
pub mod envelope;
pub mod helper;
pub mod layout;
pub mod receipt;
pub mod spawn;
pub mod stage;
pub mod state;
pub mod swap;
pub mod verify;

#[cfg(test)]
mod tests;
