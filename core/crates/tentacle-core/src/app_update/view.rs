//! Ce que les ÉCRANS lisent des mises à jour du bureau : le verdict de la règle, de
//! quoi l'écrire (version, nouveautés, raison), où en est la préparation, et l'état du
//! contrôle manuel de Réglages › À propos. Aucune décision ici : la règle a tranché.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::manifest::{Level, Localized, Manifest};
use super::rule::{ButtonAction, FeedReading, InstallChannel, Phase, Prompt, Verdict};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, export_to = "appUpdate/")]
pub struct AppUpdateView {
    /// Le moteur de mise à jour existe-t-il dans ce paquet (flux et clé compilés) ?
    pub enabled: bool,
    /// La version en service (build compris sur le canal `dev`).
    pub current: String,
    pub prompt: Prompt,
    pub level: Level,
    pub action: ButtonAction,
    /// Comment cette installation se met à jour (ce que l'écran explique).
    pub install: InstallChannel,
    /// La version proposée (build compris sur le canal `dev` : « 1.50.0+1538123 ») ; vide : aucune.
    pub version: String,
    pub notes: Localized,
    /// Obligatoire : pourquoi on ne peut pas continuer (texte du manifeste signé).
    pub reason: Localized,
    /// Une page de nouveautés existe (le bouton « Nouveautés »).
    pub has_notes_page: bool,
    pub phase: Phase,
    /// 0 à 1 ; `null` : inconnue.
    pub progress: Option<f64>,
    pub retrying: bool,
    /// « Mettre à jour » a été demandé : l'app se relancera dès que la copie est prête.
    pub installing: bool,
    pub can_postpone: bool,
    /// L'avis offre « Installer la version App Store » (installation de test d'Apple : le
    /// retour à la version stable). Absent d'une vue d'avant : faux.
    #[serde(default)]
    pub stable_exit: bool,
    /// Une version plus récente existe pour cet appareil (Réglages › À propos).
    pub available: bool,
    /// Le contrôle manuel : `disabled` · `idle` · `checking` · `offline` · `refused` ·
    /// `upToDate` · `available` · `rolledBack`.
    #[serde(deserialize_with = "crate::wire::fixed")]
    pub check: crate::wire::FixedStr,
    /// La version qui n'a pas démarré (« Mise à jour annulée ») ; vide : rien à dire.
    pub rolled_back: String,
    /// « Ne plus m'informer des mises à jour ».
    pub quiet: bool,
    /// Le choix « Recevoir les versions bêta » est offert à cette installation (`beta.rs`).
    #[serde(default)]
    pub beta_offered: bool,
    /// Le flux lu est celui des versions bêta.
    #[serde(default)]
    pub beta: bool,
    /// Le code de la règle (journaux, bancs).
    #[serde(deserialize_with = "crate::wire::fixed")]
    pub code: crate::wire::FixedStr,
}

/// Ce que la vue lit de la session, en plus du verdict.
pub struct ViewInput<'a> {
    pub enabled: bool,
    pub current: String,
    pub install: &'a InstallChannel,
    pub feed: &'a FeedReading,
    pub verdict: &'a Verdict,
    pub phase: Phase,
    pub progress: Option<f64>,
    pub retrying: bool,
    pub installing: bool,
    pub checking: bool,
    /// Le dernier contrôle a échoué (réseau, flux refusé) — même si un manifeste d'avant reste connu.
    pub last_check: &'static str,
    pub rolled_back: &'a str,
    pub quiet: bool,
    pub beta_offered: bool,
    pub beta: bool,
}

fn check_of(input: &ViewInput<'_>) -> &'static str {
    if !input.enabled {
        return "disabled";
    }
    if input.checking {
        return "checking";
    }
    if input.verdict.available {
        return "available";
    }
    match (input.last_check, input.feed) {
        ("offline", _) | (_, FeedReading::Unreachable) => "offline",
        ("refused", _) | (_, FeedReading::Refused(_)) => "refused",
        (_, FeedReading::NotChecked) => "idle",
        (_, FeedReading::Verified(_)) if input.verdict.reason == "rolled-back" => "rolledBack",
        (_, FeedReading::Verified(_)) => "upToDate",
    }
}

pub fn view_of(input: &ViewInput<'_>) -> AppUpdateView {
    let verdict = input.verdict;
    let manifest: Option<&Manifest> = match input.feed {
        FeedReading::Verified(manifest) if verdict.available => Some(manifest),
        _ => None,
    };
    AppUpdateView {
        enabled: input.enabled,
        current: input.current.clone(),
        prompt: verdict.prompt,
        level: verdict.level,
        action: verdict.action,
        install: input.install.clone(),
        version: verdict.release.clone(),
        notes: manifest.map(|m| m.notes.clone()).unwrap_or_default(),
        reason: manifest.map(|m| m.reason.clone()).unwrap_or_default(),
        has_notes_page: manifest.is_some_and(|m| !m.notes_url.is_empty()),
        phase: input.phase,
        progress: input.progress.map(|value| value.clamp(0.0, 1.0)),
        retrying: input.retrying,
        installing: input.installing && verdict.action == ButtonAction::Install,
        can_postpone: verdict.can_postpone,
        stable_exit: verdict.stable_exit,
        available: verdict.available,
        check: check_of(input),
        rolled_back: input.rolled_back.to_owned(),
        quiet: input.quiet,
        beta_offered: input.beta_offered,
        beta: input.beta,
        code: verdict.reason,
    }
}
