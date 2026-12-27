//! Le HORS LIGNE du bureau SUR LE MOTEUR — une seule implémentation : la base, la file, les reprises, les
//! règles et les transferts eux-mêmes sont ceux du cœur (`tentacle-core` `offline/`, tirés par
//! `tentacle-core-native` sur un fil à eux). Le bureau n'apporte que l'ouverture du moteur sur la base de
//! l'installation d'avant, et la mesure de son disque (`disk`).
//!
//! La base `tentacle-local.db` du dossier de données (même fichier, même schéma — `offline-core` → CEF →
//! cœur) et le dossier `downloads/` sont repris tels quels ; les titres gardés sous CEF restent gardés.
//!
//! Pas repris : le verrou de veille du système (la machine peut s'endormir pendant un long transfert).

pub mod disk;

use std::path::{Path, PathBuf};

use gpui::AsyncApp;
use tentacle_client::Client;
use tentacle_core::door::{Event, Intent};
use tentacle_core::offline::OfflineIntent;
use tentacle_core::offline::intents::engine::OfflineEngineIntent;
use tentacle_core::offline::intents::engine_types::OfflineEngineLimits;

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
        // Le moteur tire lui-même : personne ici n'écoute ses demandes.
        pulls: Some(true),
    }
}

async fn open_engine(client: &Client, data_dir: &Path, media_root: &Path) -> bool {
    let intent = OfflineEngineIntent::EngineOpen {
        db_path: data_dir.join("tentacle-local.db").to_string_lossy().into_owned(),
        media_root: media_root.to_string_lossy().into_owned(),
        limits: Some(limits()),
    };
    client
        .ask_raw(Intent::Offline(OfflineIntent::Engine(Box::new(intent))))
        .await
        .is_ok()
}

/// Ouvre le moteur sur la base de l'appareil, dès qu'une session existe (`no_session` sinon : nouvel essai à
/// chaque évènement de session).
pub fn drive(client: Client, data_dir: PathBuf, cx: &mut AsyncApp) {
    // Le dossier des médias : celui choisi dans les réglages, sinon `<données>/downloads`.
    let media_root = cx.update(|cx| crate::settings::startup_root(&data_dir, cx));
    disk::set_media_root(media_root.clone());
    cx.spawn(async move |cx| {
        let mut events = client.events();
        let mut opened = open_engine(&client, &data_dir, &media_root).await;
        cx.update(crate::queue::refresh);
        while !opened && let Some(event) = events.next().await {
            if matches!(event, Event::Session(_)) {
                opened = open_engine(&client, &data_dir, &media_root).await;
                cx.update(crate::queue::refresh);
            }
        }
    })
    .detach();
}
