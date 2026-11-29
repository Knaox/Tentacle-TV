//! Le MOTEUR en processus, sur le fil de l'interface (ses réponses portent des `Rc`) : l'hôte
//! natif (reqwest, tokio) et les services du bureau. Le fil a l'environnement tokio ENTRÉ.
use std::future::Future;
use std::pin::Pin;
use std::rc::Rc;
use std::task::{Context, Poll, Waker};

use gpui::{App, ForegroundExecutor};
use tentacle_client::bridge::{LocalTask, Spawner};
use tentacle_client::{
    CapabilitiesAnswer, CapabilitiesIntent, Client, FeaturesView, SessionAnswer, SessionIntent, SessionView, native,
};
use tentacle_gpui_kit::{engine, i18n, session};

use crate::launch::Launch;

/// Les tâches de fond du moteur, portées par l'exécuteur de l'interface de GPUI.
struct GpuiSpawner(ForegroundExecutor);

impl Spawner for GpuiSpawner {
    fn spawn(&self, task: LocalTask) {
        self.0.spawn(task).detach();
    }
}

/// Démarre le moteur sur le dossier de données du lancement et le pose dans le kit. Un refus se
/// journalise par son CODE : l'app s'ouvre quand même (ses pages disent le refus).
pub(crate) fn start(launch: &Launch, cx: &mut App) {
    let _ = std::fs::create_dir_all(&launch.data_dir);
    let bridge = crate::host::bridge(launch);
    // Les réglages de l'appareil se lisent dans le MÊME stockage que le moteur.
    tentacle_gpui_kit::device::install(Rc::new(crate::host::AppStorage(bridge.storage.clone())), cx);
    // AVANT le moteur : il reçoit la langue à sa configuration.
    apply_device_language(cx);
    let config =
        serde_json::json!({ "databasePath": launch.data_dir.join("tentacle-core.db").to_string_lossy() }).to_string();
    let spawner = Rc::new(GpuiSpawner(cx.foreground_executor().clone()));
    // Arrière-plan (banc) : sans la sonde du réseau local — elle ouvre un port d'écoute, et le
    // pare-feu de macOS demanderait à l'écran si ce binaire peut recevoir des connexions.
    let started = if launch.background {
        native::start_without_lan_probe(&config, spawner, bridge)
    } else {
        native::start(&config, spawner, bridge)
    };
    match started {
        Ok(client) => {
            engine::install(client.clone(), cx);
            restore_session(client, cx);
        }
        Err(refused) => log::error!("[moteur] démarrage refusé : {}", refused.code),
    }
}

/// Ce que le moteur relit au démarrage : la session d'avant, puis les fonctions du serveur.
struct Boot {
    session: Option<SessionView>,
    features: Option<FeaturesView>,
}

async fn boot(client: Client, language: String) -> Boot {
    let configure = SessionIntent::Configure {
        server_url: None,
        language: Some(language),
        // Le délai d'une tentative du bureau (12 s, comme la référence).
        request_timeout_ms: Some(12_000),
        offline: None,
    };
    // Un refus ici n'arrête rien : l'écran de connexion le dira.
    let _ = client.ask(configure).await;
    let session = match client.ask(SessionIntent::Restore).await {
        Ok(SessionAnswer::Restore(view)) => view,
        _ => None,
    };
    let features = match client.ask(CapabilitiesIntent::Features).await {
        Ok(CapabilitiesAnswer::Features(view)) => Some(view),
        _ => None,
    };
    Boot { session, features }
}

fn apply(boot: Boot, cx: &mut App) {
    session::set_status(boot.session, cx);
    session::set_features(boot.features, cx);
}

/// La session se relit SANS ATTENDRE quand le moteur répond d'un trait (la première image montre
/// déjà la bonne page) ; sinon elle arrive par une tâche, et les vues se réveillent.
fn restore_session(client: Client, cx: &mut App) {
    let mut starting: Pin<Box<dyn Future<Output = Boot>>> =
        Box::pin(boot(client, i18n::current_lang().code().to_owned()));
    let mut context = Context::from_waker(Waker::noop());
    match starting.as_mut().poll(&mut context) {
        Poll::Ready(boot) => apply(boot, cx),
        Poll::Pending => cx
            .spawn(async move |cx| {
                let boot = starting.await;
                cx.update(|cx| apply(boot, cx));
            })
            .detach(),
    }
}

/// La langue de l'interface est celle de L'APPAREIL (`tentacle_language`, la clé que lit le
/// démarrage de la référence : `main.tsx`) ; jamais réglée : le français. Le document « language »
/// du COMPTE ne se relit PAS ici : la référence l'ENVOIE au serveur, elle ne le lui reprend pas —
/// le relire faisait passer l'interface en anglais dès qu'une séance existait (défaut S-R10).
fn apply_device_language(cx: &mut App) {
    if let Some(tag) = tentacle_gpui_kit::device::get("tentacle_language", cx) {
        i18n::set_lang(i18n::Lang::from_tag(&tag), cx);
    }
}
