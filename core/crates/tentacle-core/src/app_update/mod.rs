//! LES MISES À JOUR DU BUREAU (bureau Rust seulement : l'ancien bureau Electron lit
//! `updates/store-versions.json`, non signé, sans niveau — on n'y touche pas).
//!
//! - `manifest` : la lecture du manifeste signé (trois niveaux, plancher, boutiques) ;
//! - `rule` : LA règle, pure — rien, proposer, insister, bloquer, et ce que fait le bouton ;
//! - `release` : le nom d'une sortie — sa version, et son build sur le canal `dev` ;
//! - `memory` : ce que l'appareil retient (normale vue, « Plus tard », versions revenues en
//!   arrière, rejeu) et le réglage « Ne plus m'informer » ;
//! - `session` : l'état d'un lancement, tenu par le moteur ;
//! - `view` : ce que les écrans affichent ;
//! - `notices` : les avis de l'administrateur d'un serveur, un seul à la fois (téléphone, tablette).
//!
//! Deux interlocuteurs : le PILOTE de la plateforme (`tentacle-gpui-shell` `update/` : réseau,
//! signature ed25519, téléchargement vérifié, remplacement) dit ce qu'il constate et reçoit
//! un PLAN ; les ÉCRANS lisent la vue et disent le geste de l'utilisateur. Le moteur ne
//! touche ni au réseau ni au disque pour une mise à jour.

pub mod beta;
mod gestures;
pub mod kinds;
pub mod manifest;
pub mod memory;
pub mod notices;
pub mod release;
pub mod rule;
pub mod server_notice;
mod server_notice_read;
mod session;
mod started;
pub mod store_listing;
pub mod store_origin;
#[cfg(test)]
mod tests;
pub mod version;
pub mod view;

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::context::CoreContext;
use crate::door::Refusal;
use rule::{InstallChannel, Phase};
use view::AppUpdateView;

/// Ce que le pilote a lu du flux.
#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(tag = "state", rename_all = "camelCase")]
#[ts(export, export_to = "appUpdate/")]
pub enum FeedTold {
    /// Enveloppe vérifiée (signature ed25519) : le TEXTE du manifeste, tel que signé.
    Verified { manifest: String },
    /// Enveloppe refusée — code d'une liste fermée de la plateforme.
    Refused {
        #[serde(deserialize_with = "crate::wire::fixed")]
        code: crate::wire::FixedStr,
    },
    /// Pas de réseau, flux injoignable.
    Unreachable,
    /// La liste PUBLIQUE des boutiques (`updates/store-versions.json`), lue telle quelle —
    /// installation de boutique seulement, sans flux signé compilé (`store_listing.rs`, I-17).
    Listing { listing: String },
}

/// Le geste de l'utilisateur.
#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(tag = "kind", rename_all = "camelCase")]
#[ts(export, export_to = "appUpdate/")]
pub enum AppUpdateAction {
    /// Le bouton : installer et relancer, ouvrir la boutique, ou la page qui dit comment.
    /// `route` : l'écran où l'on est (rouvert après la relance ; jamais une lecture).
    Install {
        #[serde(default)]
        route: String,
    },
    /// « Plus tard ».
    Later,
    /// L'avis d'une normale vient de paraître (une fois par version).
    Shown,
    /// « Rechercher une mise à jour » (Réglages › À propos).
    Check,
    /// « Nouveautés ».
    OpenNotes,
    /// « Installer la version App Store » : la fiche de la version stable (installation de test).
    OpenStable,
    /// L'annonce « Mise à jour annulée » a été lue.
    DismissRollback,
    /// Le réglage « Ne plus m'informer des mises à jour ».
    SetQuiet { on: bool },
    /// « Recevoir les versions bêta » : lire le flux `beta` au lieu du flux `stable` (`beta.rs`).
    SetBeta { on: bool },
}

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(tag = "type", rename_all = "camelCase", rename_all_fields = "camelCase")]
#[ts(export)]
pub enum AppUpdateIntent {
    /// Le pilote se présente, une fois par lancement. `enabled` : un flux et une clé sont compilés.
    Start {
        current: String,
        /// Le numéro de build compilé dans l'app (absent ou 0 : inconnu). Canal `dev` seulement.
        #[serde(default)]
        current_build: u64,
        feed_channel: String,
        platform_key: String,
        install: InstallChannel,
        enabled: bool,
        /// Le flux compilé a un frère (`stable` ↔ `beta`) : l'appareil peut choisir (`beta.rs`).
        #[serde(default)]
        beta_offered: bool,
    },
    /// Le pilote a contrôlé le flux.
    Feed {
        reading: FeedTold,
    },
    /// Le pilote avance (ou échoue) dans la préparation. `progress` : 0 à 1.
    Progress {
        phase: Phase,
        #[serde(default)]
        #[ts(optional)]
        progress: Option<f64>,
        #[serde(default)]
        retrying: bool,
    },
    /// La version posée n'a pas démarré : l'assistant est revenu à l'ancienne.
    RolledBack {
        version: String,
    },
    /// Une lecture commence ou finit (les avis attendent ; l'écran plein, non). `music` :
    /// c'est une ÉCOUTE (Octave), pas le lecteur vidéo — chacun tient son signal.
    SetPlaying {
        on: bool,
        #[serde(default)]
        music: bool,
    },
    View,
    Act {
        action: AppUpdateAction,
    },
    /// L'avis « serveur Tentacle à mettre à jour » (administrateurs), relu maintenant.
    ServerNotice,
    /// Les avis de l'administrateur (`notices`), relus pour la session en cours ; la suite par l'évènement `notices`.
    /// `min_server` : ce que cette app exige ; `silent` : ceux qu'elle ne montre jamais.
    NoticesFollow {
        min_server: String,
        #[serde(default)]
        silent: Vec<notices::AdminNoticeId>,
    },
    NoticeAct {
        gesture: notices::AdminNoticeGesture,
    },
}

/// Ce que le pilote doit faire, à cet instant.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, export_to = "appUpdate/")]
pub struct AppUpdatePlan {
    /// L'archive à télécharger, vérifier et préparer ; absent : rien.
    pub prepare: Option<AppUpdateAsset>,
    /// Poser la copie préparée à la fermeture, sans bruit.
    pub install_on_quit: bool,
    /// Le canal du flux à lire (le compilé, ou le choix de l'appareil : `beta.rs`) ; vide : avant
    /// le démarrage.
    #[serde(default)]
    pub feed_channel: String,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, export_to = "appUpdate/")]
pub struct AppUpdateAsset {
    /// Le nom de la sortie (`release.rs`) : la version, build compris sur le canal `dev`.
    pub version: String,
    pub url: String,
    pub sha256: String,
    pub size: u64,
}

/// Un ordre du moteur au pilote (jamais lu par un écran).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(tag = "kind", rename_all = "camelCase")]
#[ts(export, export_to = "appUpdate/")]
pub enum AppUpdateCommand {
    /// Recontrôler le flux tout de suite.
    Check,
    /// Reprendre une préparation qui a échoué.
    Retry,
    /// Poser la copie prête et RELANCER l'app ; `route` : l'écran à rouvrir (vide : l'accueil).
    Apply { route: String },
    /// Ouvrir une page hors de l'app (fiche de boutique, téléchargement, nouveautés).
    Open { url: String },
    /// Lire désormais le flux de ce canal (« beta » ou « stable »), et le relire tout de suite.
    Channel { channel: String },
}

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(tag = "type", content = "data", rename_all = "camelCase")]
#[ts(export)]
pub enum AppUpdateAnswer {
    Start(AppUpdatePlan),
    Feed(AppUpdatePlan),
    Progress(AppUpdatePlan),
    RolledBack,
    SetPlaying,
    View(Box<AppUpdateView>),
    Act(Box<AppUpdateView>),
    ServerNotice(Option<Box<server_notice::ServerNotice>>),
    NoticesFollow(()),
    NoticeAct(()),
}

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(tag = "type", rename_all = "camelCase", rename_all_fields = "camelCase")]
#[ts(export)]
pub enum AppUpdateEvent {
    /// La vue a changé.
    Changed { view: Box<AppUpdateView> },
    /// Un ordre pour le pilote de la plateforme.
    Command { command: AppUpdateCommand },
    /// L'avis de l'administrateur à montrer a changé.
    Notices { view: notices::AdminNotices },
}

pub async fn handle(context: &CoreContext, intent: AppUpdateIntent) -> Result<AppUpdateAnswer, Refusal> {
    Ok(match intent {
        AppUpdateIntent::Start {
            current,
            current_build,
            feed_channel,
            platform_key,
            install,
            enabled,
            beta_offered,
        } => {
            let started = session::Started::new(&current, current_build, feed_channel, platform_key, install, enabled)
                .ok_or(Refusal("bad_version"))?
                .offering_beta(beta_offered);
            AppUpdateAnswer::Start(session::start(context, started).await)
        }
        AppUpdateIntent::Feed { reading } => AppUpdateAnswer::Feed(session::feed(context, reading).await),
        AppUpdateIntent::Progress {
            phase,
            progress,
            retrying,
        } => AppUpdateAnswer::Progress(session::progress(context, phase, progress, retrying)),
        AppUpdateIntent::RolledBack { version } => {
            session::rolled_back(context, &version).await;
            AppUpdateAnswer::RolledBack
        }
        AppUpdateIntent::SetPlaying { on, music } => {
            session::set_playing(context, on, music);
            AppUpdateAnswer::SetPlaying
        }
        AppUpdateIntent::View => AppUpdateAnswer::View(Box::new(session::view(context))),
        AppUpdateIntent::Act { action } => AppUpdateAnswer::Act(Box::new(gestures::act(context, action).await)),
        AppUpdateIntent::ServerNotice => {
            AppUpdateAnswer::ServerNotice(server_notice_read::read_server_notice(context).await.map(Box::new))
        }
        AppUpdateIntent::NoticesFollow { min_server, silent } => {
            notices::follow(context, min_server, silent);
            AppUpdateAnswer::NoticesFollow(())
        }
        AppUpdateIntent::NoticeAct { gesture } => {
            notices::act(context, gesture).await;
            AppUpdateAnswer::NoticeAct(())
        }
    })
}
