//! QUAND la tenue à jour de la musique gardée passe — `autoSync.ts` et `syncRunner.ts`, tenus par le
//! moteur (vague 4K, K-4/K-5 ; relevé de l'audit `coeur` : le déclencheur était dans la vue) :
//!
//! - au DÉMARRAGE (l'hôte allume la tenue à jour, `offlineSyncAuto`) et à chaque RETOUR du réseau : un
//!   relevé complet — c'est là qu'un titre d'une playlist gardée qui manque sur l'appareil s'installe ;
//! - aux évènements `music:*` du serveur (`sync_pass::pass_of_music_event`) et aux gestes de l'appareil
//!   sur une playlist (`offlineSyncSignal`) : la playlist concernée, en rafale un seul passage 2 s après ;
//! - à chaque changement du moteur hors ligne (une fin de transfert) : la règle rejouée, sans rien
//!   demander — c'est là qu'une copie remplacée part.
//!
//! Un passage à la fois ; ce qui arrive pendant ce temps fusionne en UN passage suivant. Rien ne tourne
//! hors ligne, réglage coupé, ou pour un compte qui ne garde pas la bibliothèque (une session de profil).

use serde::{Deserialize, Serialize};
use serde_json::Value;
use ts_rs::TS;

use super::offline_sync::run_pass;
use super::queue::QueueEnv;
use crate::connectivity::{ConnectivityEvent, offline_now};
use crate::context::CoreContext;
use crate::door::Event;
use crate::library::live::server_channel;
use crate::octave::offline::rules::MusicOfflineSurface;
use crate::octave::offline::sync_pass::{SyncPass, merge_passes, pass_of_music_event};
use crate::offline::OfflineEvent;
use crate::offline::rules::connectivity::OfflineConnectivityState;

/// Une rafale de signaux (une playlist touchée trois fois) ne fait qu'un passage (`AUTOSYNC_SIGNAL_DELAY_MS`).
pub const SIGNAL_DELAY_MS: u64 = 2_000;
/// L'espace libre quand l'hôte ne le dit pas : le disque dira.
const UNKNOWN_FREE: i64 = i64::MAX / 4;

/// L'hôte allume (ou coupe) la tenue à jour, avec la portée de la musique gardée.
#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, export_to = "octave/")]
pub struct OfflineSyncAutoAsk {
    /// Le réglage de l'appareil (« Tenir à jour les playlists gardées »).
    pub on: bool,
    pub surface: MusicOfflineSurface,
    #[serde(default)]
    #[ts(optional)]
    pub free_bytes: Option<i64>,
}

#[derive(Default)]
struct AutoSync {
    on: bool,
    surface: Option<MusicOfflineSurface>,
    free_bytes: Option<i64>,
    /// Le relevé de l'ouverture est parti (il ne se refait qu'au retour du réseau, ou réglage rallumé).
    opened: bool,
    listening: bool,
    online: Option<bool>,
    running: bool,
    queued: Option<SyncPass>,
    timer: bool,
}

fn active(context: &CoreContext) -> bool {
    let (on, library) =
        context.read_state(|auto: &AutoSync| (auto.on, auto.surface.as_ref().is_some_and(|surface| surface.library)));
    on && library && !offline_now(context)
}

/// Allume (ou coupe) la tenue à jour ; la première fois allumée, le relevé complet part aussitôt — ou dès que le
/// réseau revient, si l'app s'ouvre hors ligne.
pub fn configure(context: &CoreContext, ask: OfflineSyncAutoAsk) {
    let online = !offline_now(context);
    let listen = context.with_state(|auto: &mut AutoSync| {
        let was_on = auto.on;
        auto.on = ask.on;
        auto.surface = Some(ask.surface);
        auto.free_bytes = ask.free_bytes;
        if !ask.on || !was_on {
            auto.opened = false;
        }
        // L'état du réseau d'ICI : le sondeur ne dit que ce qui change — une garde (vague 4L, L-10) pour qu'une
        // app lancée sans serveur relève tout quand il revient, sans compter sur un changement intermédiaire.
        auto.online.get_or_insert(online);
        !std::mem::replace(&mut auto.listening, true)
    });
    if listen {
        subscribe(context);
    }
    open_if_ready(context);
}

/// Le relevé complet de l'ouverture, une fois, dès que la tenue à jour peut passer.
fn open_if_ready(context: &CoreContext) {
    let first = context.read_state(|auto: &AutoSync| !auto.opened);
    if first && active(context) {
        context.with_state(|auto: &mut AutoSync| auto.opened = true);
        now(context, SyncPass::Full);
    }
}

/// Un geste de l'appareil a changé cette playlist : relue après la rafale.
pub fn signal_playlist(context: &CoreContext, playlist_id: &str) {
    later(context, SyncPass::playlist(playlist_id));
}

/// L'avis d'un retrait est passé (`offline_removal`) : la playlist se relit maintenant. `false` : la tenue à jour est coupée,
/// ou il n'y a plus de réseau pour relire.
pub(super) fn reread_now(context: &CoreContext, playlist_id: &str) -> bool {
    let ready = active(context);
    if ready {
        now(context, SyncPass::playlist(playlist_id));
    }
    ready
}

fn subscribe(context: &CoreContext) {
    let listener = context.clone();
    server_channel::subscribe(context, move |message: &Value| {
        if let Some(pass) = pass_of_music_event(message) {
            later(&listener, pass);
        }
    });
    let listener = context.clone();
    context.events.subscribe_typed(move |event| match event {
        Event::Connectivity(ConnectivityEvent::Changed { view }) => {
            let online = view.state == OfflineConnectivityState::Online;
            let was = listener.with_state(|auto: &mut AutoSync| auto.online.replace(online));
            // Le retour du réseau : un relevé complet (la référence relève à la reconnexion) — et celui de
            // l'ouverture, s'il n'a pas encore pu partir.
            if online && was == Some(false) {
                let ready = active(&listener);
                listener.with_state(|auto: &mut AutoSync| auto.opened |= ready);
                now(&listener, SyncPass::Full);
            } else if online {
                open_if_ready(&listener);
            }
        }
        // Une fin de transfert, un retrait : la règle rejouée sur ce qui est su.
        Event::Offline(OfflineEvent::Changed) => later(&listener, SyncPass::Local),
        _ => {}
    });
}

fn later(context: &CoreContext, pass: SyncPass) {
    let arm = context.with_state(|auto: &mut AutoSync| {
        auto.queued = Some(merge_passes(auto.queued.take(), pass));
        !std::mem::replace(&mut auto.timer, true)
    });
    if !arm {
        return;
    }
    let task = context.clone();
    context.tasks.spawn(async move {
        task.timers.wait(SIGNAL_DELAY_MS).await;
        task.with_state(|auto: &mut AutoSync| auto.timer = false);
        drain(&task);
    });
}

fn now(context: &CoreContext, pass: SyncPass) {
    context.with_state(|auto: &mut AutoSync| auto.queued = Some(merge_passes(auto.queued.take(), pass)));
    drain(context);
}

/// Un passage à la fois : le suivant part quand le précédent est fini.
fn drain(context: &CoreContext) {
    let start = context.with_state(|auto: &mut AutoSync| {
        let go = !auto.running && auto.queued.is_some();
        auto.running |= go;
        go
    });
    if !start {
        return;
    }
    let task = context.clone();
    context.tasks.spawn(async move {
        loop {
            let next = task.with_state(|auto: &mut AutoSync| auto.queued.take());
            let Some(pass) = next else { break };
            if !active(&task) {
                continue;
            }
            let (surface, free) = task.read_state(|auto: &AutoSync| {
                (
                    auto.surface.clone().unwrap_or_default(),
                    auto.free_bytes.unwrap_or(UNKNOWN_FREE),
                )
            });
            run_pass(&task, &pass, &surface, free, QueueEnv::default()).await;
        }
        task.with_state(|auto: &mut AutoSync| auto.running = false);
    });
}
