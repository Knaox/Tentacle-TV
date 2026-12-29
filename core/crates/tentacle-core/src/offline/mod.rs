//! LE HORS LIGNE — axe 3 : ce qui est gardé sur l'appareil, original et allégé, reprise, transferts.
//!
//! `account_photo` : le visage du compte, hors ligne ; `direct` : garder sans serveur Tentacle ; `engine` : le moteur (base
//! locale, file, transferts) ; `rights` et `rules` : les règles pures
//! d'`offline-core` ; `state` : ce que le domaine garde d'une intention à la
//! suivante (le moteur ouvert) ; `runtime` : le moteur relié au socle
//! (session, réseau, minuterie, aléa) ; `events` : ce qu'il dit à l'hôte ;
//! `intents` : la face du domaine sur la porte.

pub mod account_photo;
pub mod direct;
pub mod engine;
pub mod events;
mod features;
pub mod intents;
pub mod keeping;
pub mod local_server;
pub mod music_covers;
pub mod photo;
pub mod resume_snapshot;
pub mod rights;
pub mod rules;
pub mod runtime;
pub mod shelf;
pub mod state;

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::context::CoreContext;
use crate::door::Refusal;
pub use events::OfflineEvent;
pub use features::FEATURES;
use intents::catalog::{OfflineCatalogAnswer, OfflineCatalogIntent};
use intents::direct::{OfflineDirectAnswer, OfflineDirectIntent};
pub(crate) use intents::engine::{OfflineEngineAnswer, OfflineEngineIntent};
use intents::follow::{OfflineFollowAnswer, OfflineFollowIntent};
use intents::keep::{OfflineKeepAnswer, OfflineKeepIntent};
use intents::keep_sheet::{OfflineKeepSheetAnswer, OfflineKeepSheetIntent};
use intents::local::{OfflineLocalAnswer, OfflineLocalIntent};
use intents::music::{OfflineMusicAnswer, OfflineMusicIntent};
use intents::pages::{OfflinePageAnswer, OfflinePageIntent};
use intents::rights::{OfflineRightsAnswer, OfflineRightsIntent};
use intents::shelf::{OfflineShelfAnswer, OfflineShelfIntent};
use intents::sidecars::{OfflineSidecarAnswer, OfflineSidecarIntent};
use intents::store::{OfflineStoreAnswer, OfflineStoreIntent};
use intents::sync::{OfflineSyncAnswer, OfflineSyncIntent};
use intents::title::{OfflineTitleAnswer, OfflineTitleIntent};

/// Ce qu'un client demande à ce domaine, rangé par sujet (`intents/`) : les
/// droits en direct de Jellyfin, les droits et les variantes d'un titre, le
/// catalogue local, le MOTEUR (l'ouvrir, garder un titre, les gestes, les
/// listes, les rapports du pilote natif) et la LECTURE d'un titre gardé (sa
/// source, sa progression, la purge des titres vus), la RESYNCHRONISATION de
/// l'état de visionnage avec le serveur, et ce que la base locale RANGE à
/// côté des titres (photo de session, réglages), et les À-CÔTÉS d'un fichier
/// que le cœur va chercher lui-même (sous-titres), et la MUSIQUE gardée
/// d'Octave (même moteur), les règles de l'ÉCRAN des titres gardés, et ses PAGES entières. Le `type` suffit, unique dans tout le domaine.
#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(untagged)]
#[ts(export)]
pub enum OfflineIntent {
    Direct(Box<OfflineDirectIntent>),
    Rights(Box<OfflineRightsIntent>),
    Catalog(Box<OfflineCatalogIntent>),
    Engine(Box<OfflineEngineIntent>),
    Local(Box<OfflineLocalIntent>),
    Sync(Box<OfflineSyncIntent>),
    Store(Box<OfflineStoreIntent>),
    Sidecar(Box<OfflineSidecarIntent>),
    Keep(Box<OfflineKeepIntent>),
    Music(Box<OfflineMusicIntent>),
    Title(Box<OfflineTitleIntent>),
    Shelf(Box<OfflineShelfIntent>),
    Page(Box<OfflinePageIntent>),
    KeepSheet(Box<OfflineKeepSheetIntent>),
    Follow(Box<OfflineFollowIntent>),
}

/// Ce que ce domaine répond — une variante par intention, du MÊME `type`.
#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(untagged)]
#[ts(export)]
pub enum OfflineAnswer {
    Direct(Box<OfflineDirectAnswer>),
    Rights(Box<OfflineRightsAnswer>),
    Catalog(Box<OfflineCatalogAnswer>),
    Engine(Box<OfflineEngineAnswer>),
    Local(Box<OfflineLocalAnswer>),
    Sync(Box<OfflineSyncAnswer>),
    Store(Box<OfflineStoreAnswer>),
    Sidecar(Box<OfflineSidecarAnswer>),
    Keep(Box<OfflineKeepAnswer>),
    Music(Box<OfflineMusicAnswer>),
    Title(Box<OfflineTitleAnswer>),
    Shelf(Box<OfflineShelfAnswer>),
    Page(Box<OfflinePageAnswer>),
    KeepSheet(Box<OfflineKeepSheetAnswer>),
    Follow(Box<OfflineFollowAnswer>),
}

pub async fn handle(context: &CoreContext, intent: OfflineIntent) -> Result<OfflineAnswer, Refusal> {
    Ok(match intent {
        OfflineIntent::Direct(intent) => OfflineAnswer::Direct(Box::new(intents::direct::handle(*intent)?)),
        OfflineIntent::Rights(intent) => OfflineAnswer::Rights(Box::new(intents::rights::handle(*intent)?)),
        // « Reprendre » hors ligne suit l'INSTANTANÉ de l'en ligne (I-12) : lu dans la base.
        OfflineIntent::Catalog(intent) => OfflineAnswer::Catalog(Box::new(match *intent {
            OfflineCatalogIntent::Highlights {
                entries,
                pick: intents::catalog::OfflineHighlight::Resume,
                max,
            } => OfflineCatalogAnswer::Highlights(resume_snapshot::pick(context, &entries, max)),
            other => intents::catalog::handle(other)?,
        })),
        // Le réseau du moteur part en tâche de fond : seul le stockage de
        // l'app est attendu ici (à qui appartient le hors ligne).
        OfflineIntent::Engine(intent) => {
            OfflineAnswer::Engine(Box::new(intents::engine_handle::handle(context, *intent).await?))
        }
        OfflineIntent::Local(intent) => {
            OfflineAnswer::Local(Box::new(intents::local_handle::handle(context, *intent).await?))
        }
        // Le réseau de la resynchronisation est attendu : la réponse dit ce qu'elle a fait.
        OfflineIntent::Sync(intent) => OfflineAnswer::Sync(Box::new(intents::sync::handle(context, *intent).await?)),
        OfflineIntent::Store(intent) => OfflineAnswer::Store(Box::new(intents::store::handle(context, *intent).await?)),
        OfflineIntent::Sidecar(intent) => {
            OfflineAnswer::Sidecar(Box::new(intents::sidecars::handle(context, *intent).await?))
        }
        OfflineIntent::Keep(intent) => OfflineAnswer::Keep(Box::new(intents::keep::handle(context, *intent).await?)),
        OfflineIntent::Music(intent) => {
            OfflineAnswer::Music(Box::new(intents::music_handle::handle(context, *intent).await?))
        }
        // Garder un titre : lu chez Jellyfin, mis en file (session `apercus`).
        OfflineIntent::Title(intent) => OfflineAnswer::Title(Box::new(intents::title::handle(context, *intent).await?)),
        // Les règles de l'écran des titres gardés (sélection, lignes, boutons, retrait).
        OfflineIntent::Shelf(intent) => OfflineAnswer::Shelf(Box::new(intents::shelf::handle(*intent))),
        // Une page entière, et ce que l'appareil dit à ses transferts.
        OfflineIntent::Page(intent) => OfflineAnswer::Page(Box::new(intents::pages::handle(context, *intent).await?)),
        OfflineIntent::KeepSheet(intent) => {
            OfflineAnswer::KeepSheet(Box::new(intents::keep_sheet::handle(context, *intent).await?))
        }
        // Le suivi d'un lot hors de l'app : ses mots, et le sort de chaque dessin.
        OfflineIntent::Follow(intent) => OfflineAnswer::Follow(Box::new(intents::follow::handle(context, *intent))),
    })
}

#[cfg(test)]
mod door_device_tests;
#[cfg(test)]
mod door_engine_tests;
#[cfg(test)]
mod door_local_tests;
#[cfg(test)]
mod door_music_tests;
#[cfg(test)]
mod door_rules_tests;
#[cfg(test)]
mod door_tests;
