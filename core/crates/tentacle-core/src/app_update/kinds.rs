//! Les MOTS de la règle des mises à jour : comment l'installation se met à jour, où en
//! est la préparation, ce que la plateforme a lu du flux, le verdict et son bouton.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::manifest::Manifest;

/// Comment cette installation se met à jour — décidé à la compilation et au lancement.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(tag = "kind", rename_all = "camelCase")]
#[ts(export, export_to = "appUpdate/")]
pub enum InstallChannel {
    /// Hors boutique : l'app se remplace elle-même.
    SelfReplace,
    /// Une boutique la met à jour (« mac-app-store », « microsoft-store ») : le bouton ouvre la fiche.
    Store { store: String },
    /// Un gestionnaire de paquets (« deb », « rpm », « pacman ») : l'écran dit comment.
    PackageManager { format: String },
    /// Hors boutique mais impossible ICI (« not-writable », « translocated », « read-only-volume »…).
    Manual { why: String },
}

/// Où en est la préparation (canal hors boutique).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, export_to = "appUpdate/")]
pub enum Phase {
    #[default]
    Idle,
    Downloading,
    Verifying,
    Staging,
    Ready,
    Applying,
    Failed,
}

/// L'état de l'appareil que la règle lit.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Device {
    pub phase: Phase,
    /// Un essai a déjà échoué pour cette version (réseau, archive refusée).
    pub retrying: bool,
    /// Une lecture est en cours (film, épisode, Octave).
    pub playing: bool,
}

/// Ce que la plateforme a lu du flux.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum FeedReading {
    #[default]
    NotChecked,
    /// Pas de réseau, flux injoignable.
    Unreachable,
    /// Enveloppe ou manifeste refusés (code d'une liste fermée).
    Refused(&'static str),
    Verified(Box<Manifest>),
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, export_to = "appUpdate/")]
pub enum Prompt {
    #[default]
    None,
    Propose,
    Insist,
    Block,
}

/// Ce que fait le bouton.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, export_to = "appUpdate/")]
pub enum ButtonAction {
    #[default]
    None,
    /// Télécharger, vérifier, remplacer, relancer.
    Install,
    /// Ouvrir la fiche de la boutique (et le dire).
    OpenStore,
    /// Dire comment installer (gestionnaire de paquets, page de téléchargement).
    Explain,
}
