//! Le HORS LIGNE du bureau SUR LE MOTEUR — une seule implémentation : la base, la
//! file, les reprises, les règles sont celles du cœur (`tentacle-core` `offline/`) ;
//! le bureau n'apporte que le PILOTE de transfert (tirer le média sur le disque) et
//! l'ouverture du moteur sur la base de l'installation d'avant.
//!
//! Fini les trois exemplaires (TypeScript d'Electron, C++ de la coquille CEF, Rust du
//! mobile) : la base `tentacle-local.db` du dossier de données (même fichier, même
//! schéma — `offline-core` → CEF → cœur) et le dossier `downloads/` sont repris tels
//! quels ; les titres gardés sous CEF restent gardés.
//!
//! Le moteur vit sur le fil de l'interface : le pilote y lit ses évènements et y rend
//! ses rapports ; les transferts eux-mêmes tournent sur l'exécuteur multi-fils de
//! l'app (`rt`), qui ne renvoie que des nombres (`Report`).
//!
//! Repris PAR COPIE du bureau Blitz abandonné (`ui/crates/tentacle-desktop/src/offline/`) ; sous
//! GPUI, la boucle unique (`tokio::select!`) devient deux tâches du fil de l'interface (la macro
//! demanderait `tokio-macros`, absent du verrou), et le verrou de veille du système n'est pas
//! encore repris (la machine peut s'endormir pendant un long transfert : écrit au rapport).

pub mod disk;
pub mod plan;
mod snapshot;
#[cfg(test)]
mod tests;
pub mod transfer;

use std::cell::RefCell;
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::time::Duration;

use gpui::AsyncApp;
use tentacle_client::Client;
use tentacle_core::door::{Event, Intent};
use tentacle_core::offline::OfflineIntent;
use tentacle_core::offline::events::OfflineEvent;
use tentacle_core::offline::intents::engine::OfflineEngineIntent;
use tentacle_core::offline::intents::engine_types::{OfflineDriverOutcome, OfflineEngineLimits};
use tokio::sync::{mpsc, watch};

use transfer::{Flags, Reports};

/// Ce qu'un transfert renvoie au fil de l'interface : des nombres, jamais un message
/// du moteur (ils ne quittent pas leur fil).
enum Report {
    Total(i64, i64),
    Bytes(i64, i64),
    Outcome(i64, OfflineDriverOutcome),
}

struct Channel(i64, mpsc::UnboundedSender<Report>);

impl Reports for Channel {
    fn total(&self, total_bytes: i64) {
        let _ = self.1.send(Report::Total(self.0, total_bytes));
    }

    fn bytes(&self, bytes: i64) {
        let _ = self.1.send(Report::Bytes(self.0, bytes));
    }
}

/// Ce que le bureau règle pour le moteur : deux transferts ensemble, l'échelle de
/// relances de la coquille CEF, et PAS de finalisation de l'Allégé (mpv lit le MP4
/// fragmenté tel quel, comme sous Electron et CEF).
pub fn limits() -> OfflineEngineLimits {
    OfflineEngineLimits {
        parallel: Some(2),
        music_parallel: Some(2),
        can_transfer: None,
        immediate_network_retries: Some(0),
        retry_delays_ms: Some(vec![5_000, 15_000, 60_000]),
        finalizes_light: Some(false),
        // Deux Gio laissés libres : le défaut du moteur.
        margin_bytes: None,
    }
}

fn engine(intent: OfflineEngineIntent) -> Intent {
    Intent::Offline(OfflineIntent::Engine(Box::new(intent)))
}

async fn open_engine(client: &Client, data_dir: &Path, media_root: &Path) -> bool {
    let intent = OfflineEngineIntent::EngineOpen {
        db_path: data_dir.join("tentacle-local.db").to_string_lossy().into_owned(),
        media_root: media_root.to_string_lossy().into_owned(),
        limits: Some(limits()),
    };
    client.ask_raw(engine(intent)).await.is_ok()
}

/// Le pilote, pour la vie de l'app : deux tâches du fil de l'interface. Il ouvre le moteur sur
/// la base de l'appareil — dès qu'une session existe (`no_session` sinon : nouvel essai à chaque
/// évènement de session).
pub fn drive(client: Client, data_dir: PathBuf, rt: tokio::runtime::Handle, cx: &mut AsyncApp) {
    let http = reqwest::Client::builder()
        .connect_timeout(Duration::from_secs(15))
        .build()
        .ok();
    let (reports, mut inbox) = mpsc::unbounded_channel::<Report>();
    let in_flight: Rc<RefCell<HashMap<i64, watch::Sender<Flags>>>> = Rc::default();
    // Le dossier des médias : celui choisi dans les réglages, sinon `<données>/downloads`.
    let media_root = cx.update(|cx| crate::settings::startup_root(&data_dir, cx));
    disk::set_media_root(media_root.clone());
    // Les rapports des transferts, rendus au moteur.
    {
        let client = client.clone();
        let in_flight = in_flight.clone();
        cx.spawn(async move |_| {
            while let Some(report) = inbox.recv().await {
                let intent = match report {
                    Report::Total(file_id, total_bytes) => OfflineEngineIntent::DriverTotal { file_id, total_bytes },
                    Report::Bytes(file_id, bytes) => OfflineEngineIntent::DriverBytes { file_id, bytes },
                    Report::Outcome(file_id, outcome) => {
                        in_flight.borrow_mut().remove(&file_id);
                        OfflineEngineIntent::DriverOutcome { file_id, outcome }
                    }
                };
                let _ = client.ask_raw(engine(intent)).await;
            }
        })
        .detach();
    }
    // Les évènements du moteur : ouvrir, lancer un transfert, le suspendre ou l'annuler.
    cx.spawn(async move |cx| {
        let mut events = client.events();
        let mut opened = open_engine(&client, &data_dir, &media_root).await;
        cx.update(crate::queue::refresh);
        while let Some(event) = events.next().await {
            match event {
                Event::Session(_) if !opened => {
                    opened = open_engine(&client, &data_dir, &media_root).await;
                    cx.update(crate::queue::refresh);
                }
                Event::Offline(OfflineEvent::Transfer { file_id, request }) => {
                    let Some(http) = http.clone() else {
                        let outcome = OfflineDriverOutcome::Threw;
                        let _ = client
                            .ask_raw(engine(OfflineEngineIntent::DriverOutcome { file_id, outcome }))
                            .await;
                        continue;
                    };
                    let (flags, receiver) = watch::channel(Flags::default());
                    in_flight.borrow_mut().insert(file_id, flags);
                    let reports = reports.clone();
                    // Le média D'ABORD, puis les images du titre (`worker.ts` : l'ordre compte).
                    let images = images_of(&client, &request, &media_root).await;
                    let snapshot_http = http.clone();
                    rt.spawn(async move {
                        let outcome =
                            transfer::run(&http, &request, receiver, &Channel(file_id, reports.clone())).await;
                        let _ = reports.send(Report::Outcome(file_id, outcome));
                    });
                    if let Some((headers, root, item_id, wanted)) = images {
                        rt.spawn(snapshot::take(snapshot_http, headers, root, item_id, wanted));
                    }
                }
                Event::Offline(OfflineEvent::Signal { file_id, flags }) => {
                    if let Some(sender) = in_flight.borrow().get(&file_id) {
                        let _ = sender.send(Flags {
                            pause: flags.pause,
                            cancel: flags.cancel,
                        });
                    }
                }
                _ => {}
            }
        }
    })
    .detach();
}

/// Ce que la photo du titre doit prendre, si elle n'est pas déjà là : la série d'un épisode vient de
/// la base du moteur (`StateForItem`).
async fn images_of(
    client: &Client,
    request: &tentacle_core::offline::events::OfflineTransferRequest,
    media_root: &Path,
) -> Option<(Vec<(String, String)>, PathBuf, String, Vec<(String, String)>)> {
    // Le dossier des médias EN SERVICE (celui choisi par l'utilisateur, `settings`).
    let root = media_root.to_path_buf();
    let item_id = snapshot::item_of(&request.part_path)?;
    if snapshot::taken(&root, &item_id) {
        return None;
    }
    let base = snapshot::base_of(&request.url)?;
    let (series_id, season_id) = match client
        .ask_raw(engine(OfflineEngineIntent::StateForItem {
            item_id: item_id.clone(),
        }))
        .await
    {
        Ok(tentacle_core::door::Answer::Offline(tentacle_core::offline::OfflineAnswer::Engine(answer))) => {
            match *answer {
                tentacle_core::offline::intents::engine::OfflineEngineAnswer::StateForItem(Some(entry)) => {
                    (entry.series_id, entry.season_id)
                }
                _ => (None, None),
            }
        }
        _ => (None, None),
    };
    let headers = request
        .headers
        .iter()
        .map(|(name, value)| (name.clone(), value.clone()))
        .collect();
    let wanted = snapshot::plan(&base, &item_id, series_id.as_deref(), season_id.as_deref());
    Some((headers, root, item_id, wanted))
}
