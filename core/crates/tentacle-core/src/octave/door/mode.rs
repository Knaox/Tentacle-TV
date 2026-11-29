//! Le mode Octave, tel qu'il traverse la porte. Les réglages de l'appareil
//! (`tentacle_octave_*`) se lisent par le stockage de l'hôte
//! (`context.services.store`) : le client ne les passe plus. Les réglages
//! eux-mêmes (lecture, écriture, clés) : `device_settings.rs`.

use serde::{Deserialize, Serialize};

use crate::context::CoreContext;
use crate::door::Refusal;
use ts_rs::TS;

use crate::octave::mode::launch::{
    OctaveLaunchMirror, launch_availability, launches_in_octave, parse_octave_launch_mirror,
};
use crate::octave::mode::page::{
    SavedOctavePage, parse_saved_octave_page, resume_path, resume_scroll, saved_page_valid,
};
use crate::octave::mode::paths::{OCTAVE_BASE_PATH, is_octave_tab_root, octave_path, octave_tab_of, octave_tab_root};
use crate::octave::mode::startup::{
    OctaveAvailabilityState, octave_landing, parse_octave_startup, startup_wants_octave, tentacle_page_ends_mode,
};
use crate::octave::mode::stay::{
    OctaveModeFacts, octave_absence_established, octave_mirror_note, octave_stay_verdict, octave_switch_shown,
};
use crate::octave::mode::{OCTAVE_LAUNCH_MIRROR_KEY, OCTAVE_MODE_KEY, OCTAVE_PAGE_KEY, OCTAVE_STARTUP_KEY};

/// Dans quel mode l'application s'ouvre, et où elle arrive.
#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, export_to = "octave/")]
pub struct ModeLaunchAsk {
    /// L'identité de la session gardée (`<serveur>|<compte>`) ; `null` sans session.
    #[serde(default)]
    pub owner: Option<String>,
    /// La disponibilité telle que le serveur la dit (rien d'établi au tout début).
    #[serde(default)]
    pub fresh: OctaveAvailabilityState,
}

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, export_to = "octave/")]
pub struct ModeLaunchTold {
    /// « last », « octave » ou « tentacle ».
    #[serde(deserialize_with = "crate::wire::fixed")]
    pub choice: crate::wire::FixedStr,
    /// Le mode VOULU, avant de savoir si Octave peut s'ouvrir.
    pub wants_octave: bool,
    pub mirror: Option<OctaveLaunchMirror>,
    /// L'application se lance dans Octave (compte connecté, Octave pas connu indisponible).
    pub launches_in_octave: bool,
    /// La disponibilité qui décide de la page d'arrivée (le serveur, sinon le miroir).
    pub availability: OctaveAvailabilityState,
    /// « octave », « tentacle », ou « pending » (on ne peint rien).
    #[serde(deserialize_with = "crate::wire::fixed")]
    pub landing: crate::wire::FixedStr,
}

/// Une clé du stockage de l'appareil ; un stockage qui ne répond pas est un refus.
pub(super) async fn stored(context: &CoreContext, key: &str) -> Result<Option<String>, Refusal> {
    context
        .services
        .store
        .get(key)
        .await
        .map_err(|error| Refusal(error.code()))
}

pub async fn mode_launch(context: &CoreContext, ask: &ModeLaunchAsk) -> Result<ModeLaunchTold, Refusal> {
    let startup = stored(context, OCTAVE_STARTUP_KEY).await?;
    // Le mode où l'on était en quittant : « 1 » pour Octave, la clé absente sinon.
    let last_was_octave = stored(context, OCTAVE_MODE_KEY).await?.as_deref() == Some("1");
    let raw_mirror = stored(context, OCTAVE_LAUNCH_MIRROR_KEY).await?;
    let choice = parse_octave_startup(startup.as_deref());
    let wants_octave = startup_wants_octave(choice, last_was_octave);
    let mirror = parse_octave_launch_mirror(raw_mirror.as_deref());
    let availability = launch_availability(ask.fresh, ask.owner.as_deref(), mirror.as_ref());
    Ok(ModeLaunchTold {
        choice,
        wants_octave,
        launches_in_octave: launches_in_octave(wants_octave, ask.owner.as_deref(), mirror.as_ref()),
        landing: octave_landing(wants_octave, availability),
        availability,
        mirror,
    })
}

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, export_to = "octave/")]
pub struct ModeStayTold {
    /// La porte d'un écran d'Octave ouvert : « open », « wait » ou « leave ».
    #[serde(deserialize_with = "crate::wire::fixed")]
    pub verdict: crate::wire::FixedStr,
    /// L'absence d'Octave est un FAIT dit par un serveur qui a répondu.
    pub absence_established: bool,
    /// Ce que le miroir du lancement peut retenir ; `null` : rien (une panne n'y entre jamais).
    pub mirror_note: Option<bool>,
    /// La bascule Tentacle → Octave se montre.
    pub switch_shown: bool,
}

pub fn mode_stay(facts: &OctaveModeFacts) -> ModeStayTold {
    ModeStayTold {
        verdict: octave_stay_verdict(facts),
        absence_established: octave_absence_established(facts),
        mirror_note: octave_mirror_note(facts),
        switch_shown: octave_switch_shown(facts),
    }
}

/// La page gardée en quittant, et où retomber.
#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, export_to = "octave/")]
pub struct ModePageAsk {
    #[serde(default)]
    pub owner: Option<String>,
    pub now: f64,
}

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, export_to = "octave/")]
pub struct ModePageTold {
    pub saved: Option<SavedOctavePage>,
    /// Elle vaut encore pour cette identité (même compte, récente, dans Octave).
    pub valid: bool,
    /// Où arriver au lancement : toujours l'accueil d'Octave.
    #[serde(deserialize_with = "crate::wire::fixed")]
    pub resume_path: crate::wire::FixedStr,
    /// Le défilement à rejouer : aucun.
    pub resume_scroll: Option<i64>,
}

pub async fn mode_page(context: &CoreContext, ask: &ModePageAsk) -> Result<ModePageTold, Refusal> {
    let saved = parse_saved_octave_page(stored(context, OCTAVE_PAGE_KEY).await?.as_deref());
    Ok(ModePageTold {
        valid: saved_page_valid(saved.as_ref(), ask.owner.as_deref(), ask.now, OCTAVE_BASE_PATH),
        saved,
        resume_path: resume_path(OCTAVE_BASE_PATH),
        resume_scroll: resume_scroll(),
    })
}

/// Une adresse d'Octave : l'onglet qu'elle allume, ou l'adresse d'une page.
#[derive(Clone, Debug, Default, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase", default)]
#[ts(export, export_to = "octave/")]
pub struct ModePathAsk {
    /// Une adresse affichée : quel onglet allume-t-elle ?
    #[ts(optional)]
    pub path: Option<String>,
    /// L'onglet d'où l'on vient (une page empilée le garde) ; absent : l'accueil.
    #[ts(optional)]
    pub previous: Option<String>,
    /// Une page à construire (« album », « playlist », « search »…).
    #[ts(optional)]
    pub page: Option<String>,
    /// Son identifiant (Jellyfin, ou clé `ext:…`).
    #[ts(optional)]
    pub id: Option<String>,
    /// Le mode est allumé et la page affichée est de Tentacle : s'éteint-il ?
    #[ts(optional)]
    pub mode_on: Option<bool>,
    #[ts(optional)]
    pub at_home: Option<bool>,
}

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, export_to = "octave/")]
pub struct ModePathTold {
    /// L'onglet allumé sur `path` ; `null` sans `path`.
    pub tab: Option<String>,
    /// `path` est la racine d'un onglet.
    pub tab_root: bool,
    /// La racine de cet onglet.
    #[serde(default, deserialize_with = "crate::wire::fixed")]
    pub tab_root_path: Option<crate::wire::FixedStr>,
    /// L'adresse de `page` ; `null` : page inconnue, identifiant manquant.
    pub built: Option<String>,
    /// Une page de Tentacle (pas l'accueil) s'affiche mode allumé : il s'éteint.
    pub ends_mode: bool,
}

pub fn mode_path(ask: &ModePathAsk) -> ModePathTold {
    let previous = ask.previous.as_deref().unwrap_or("home");
    let tab = ask.path.as_deref().map(|path| octave_tab_of(path, previous).to_owned());
    ModePathTold {
        tab_root: ask.path.as_deref().is_some_and(is_octave_tab_root),
        tab_root_path: tab.as_deref().and_then(octave_tab_root),
        tab,
        built: ask
            .page
            .as_deref()
            .and_then(|page| octave_path(page, ask.id.as_deref())),
        ends_mode: tentacle_page_ends_mode(ask.mode_on.unwrap_or(false), ask.at_home.unwrap_or(true)),
    }
}
