//! Le DÉBUT et la BOUCLE du pilote : ce que l'app sait d'elle-même (installation, version,
//! identité), sa présentation au moteur, la période d'essai, puis la vie de l'app —
//! ordres du moteur, rapports du réseau et du disque, banc par fichiers.

use std::path::PathBuf;
use std::time::Duration;

use tentacle_client::Client;
use tentacle_core::app_update::kinds::InstallChannel;
use tentacle_core::app_update::release::current_label;
use tentacle_core::app_update::version::Version;
use tentacle_core::app_update::{AppUpdateAnswer, AppUpdateEvent, AppUpdateIntent, AppUpdatePlan};
use tentacle_core::door::Event;
use tentacle_updater::layout::platform_key;
use tokio::sync::mpsc::{UnboundedReceiver, unbounded_channel};

use super::channel::{Here, here};
use super::driver::{Driver, Report, Tick, later};
use super::feed::{configured, listing_from};
use super::install::{Installer, RESUME_ROUTE, hook_exit};

/// La nouvelle version se déclare en bonne santé 10 s après son ouverture.
const HEALTHY_AFTER: Duration = Duration::from_secs(10);
/// Ce que le pilote attend avant de se pencher sur l'installation : la première image passe d'abord
/// (la lecture de l'installation tourne hors du fil de l'interface). 1,5 s avant le 05/12 : avec le
/// premier relevé à 8 s, l'avis venait trop tard.
const START_DELAY: Duration = Duration::from_millis(300);

/// La version en service : celle du paquet (macOS, comme la coquille CEF), sinon celle
/// compilée. `TENTACLE_UPDATE_APP_VERSION` (compilation) l'emporte.
fn current_version(here: &Here) -> String {
    if let Some(version) = option_env!("TENTACLE_UPDATE_APP_VERSION") {
        return version.to_owned();
    }
    #[cfg(target_os = "macos")]
    if let Some(version) = here
        .bundle
        .as_deref()
        .and_then(tentacle_updater::verify::bundle_version)
    {
        return version;
    }
    let _ = here;
    crate::host::APP_VERSION.to_owned()
}

/// À lancer sur le fil de l'interface (`cx.spawn`), une fois le moteur démarré.
pub async fn drive(
    cx: gpui::AsyncApp,
    client: Client,
    data_dir: PathBuf,
    rt: tokio::runtime::Handle,
    args: Vec<String>,
) {
    // L'écran d'avant la relance est rendu par la coquille elle-même, avant la première image
    // (`resume_route`, lu dans `shell::start`).
    let _ = &args;
    let Some(feed) = configured() else {
        // Ni flux ni clé compilés : le moteur de mise à jour est ÉTEINT. On le dit au moteur
        // (la page « À propos » montre la version) et on s'arrête là — aucun processus, aucun
        // réseau, aucun minuteur : le démarrage n'y perd rien.
        let key = platform_key(std::env::consts::OS, tentacle_updater::layout::machine_arch(), "");
        let off = AppUpdateIntent::Start {
            current: option_env!("TENTACLE_UPDATE_APP_VERSION")
                .unwrap_or(crate::host::APP_VERSION)
                .to_owned(),
            current_build: super::build_number(),
            feed_channel: "stable".to_owned(),
            platform_key: key,
            install: InstallChannel::Manual {
                why: "disabled".to_owned(),
            },
            enabled: false,
            beta_offered: false,
        };
        let _ = client.ask(off).await;
        return;
    };
    // La première image d'abord : l'installation, la version et l'identité (plutil, codesign)
    // se lisent après, et hors du fil de l'interface.
    let compiled_channel = feed.channel.clone();
    let detect = rt.spawn(async move {
        tokio::time::sleep(START_DELAY).await;
        tokio::task::spawn_blocking(move || {
            let here = here(&compiled_channel);
            (current_version(&here), identity_of(&here), here)
        })
        .await
    });
    let Ok(Ok((current, identity, here))) = detect.await else {
        return;
    };
    // K-13 : le binaire du canal `dev` installé par l'App Store (la reprise d'un build testé) oublie
    // son flux de développement et lit la liste publique des boutiques, comme tout paquet de boutique.
    let feed = if here.public_listing {
        let listing = listing_from(
            option_env!("TENTACLE_UPDATE_MANAGED_BY"),
            option_env!("TENTACLE_UPDATE_LISTING"),
        );
        let Some(listing) = listing else { return };
        eprintln!("[update] installation de l'App Store : la liste des boutiques, jamais le flux dev");
        listing
    } else {
        feed
    };
    let state_dir = data_dir.join("update");
    let _ = std::fs::create_dir_all(&state_dir);
    let installer = here.install.clone().map(|install| Installer {
        install,
        helper: here.helper.clone(),
        state_dir: state_dir.clone(),
        // Les OPTIONS de ce lancement, sans le programme lui-même : repris tel quel, son chemin
        // (celui de l'ancienne copie) revenait en premier argument de l'app relancée, un de plus à
        // chaque mise à jour (vu au banc Linux, 03/12).
        args: args.iter().skip(1).cloned().collect(),
    });
    let (reports, inbox): (_, UnboundedReceiver<Report>) = unbounded_channel();
    let build = super::build_number();
    let start = AppUpdateIntent::Start {
        current: current.clone(),
        current_build: build,
        feed_channel: feed.channel.clone(),
        platform_key: here.platform_key.clone(),
        install: here.channel.clone(),
        enabled: true,
        beta_offered: feed.offers_beta(),
    };
    let Ok(started) = client.ask(start).await else {
        return;
    };
    // « Recevoir les versions bêta » : le moteur dit quel flux lire (le compilé, ou son frère).
    let feed = match started {
        AppUpdateAnswer::Start(plan) if plan.feed_channel != feed.channel => {
            feed.sibling(&plan.feed_channel).unwrap_or(feed)
        }
        _ => feed,
    };
    // Le NOM de la sortie en service, tel que le moteur nomme celles qu'il fait préparer : la
    // version, build compris sur le canal `dev` (« 1.50.0+1538123 ») — la période d'essai s'y fie.
    let current =
        Version::parse(&current).map_or(current.clone(), |version| current_label(&version, build, &feed.channel));
    super::trial::begin(&client, installer.as_ref(), &current).await;
    let Ok(http) = reqwest::Client::builder()
        .connect_timeout(Duration::from_secs(15))
        .build()
    else {
        return;
    };
    hook_exit();
    if installer.is_some() {
        later(&rt, &reports, HEALTHY_AFTER, Tick::Healthy);
    }
    // Le premier relevé du flux part TOUT DE SUITE (un petit JSON, sur l'exécuteur) : ni la santé
    // (`HEALTHY_AFTER`) ni l'accueil ne l'attendent — l'avis paraît dès que la mise à jour est connue.
    later(&rt, &reports, Duration::ZERO, Tick::Check);
    let driver = Driver {
        client,
        cx,
        rt,
        http,
        feed: std::sync::Arc::new(feed),
        installer,
        identity,
        state_dir,
        current,
        reports,
        plan: AppUpdatePlan::default(),
        staged: None,
        preparing: None,
        generation: 0,
        failures: 0,
    };
    run(driver, inbox).await;
}

fn identity_of(here: &Here) -> (String, String) {
    #[cfg(target_os = "macos")]
    if let Some(app) = here.bundle.as_deref() {
        use tentacle_updater::verify::{bundle_identifier, signing_team};
        return (bundle_identifier(app).unwrap_or_default(), signing_team(app));
    }
    // Windows : pas d'identifiant de paquet ; l'éditeur qui signe l'exécutable en cours.
    #[cfg(windows)]
    if let Some(install) = here.install.as_ref() {
        return (
            String::new(),
            tentacle_updater::verify::signing_publisher(&install.executable_in(&install.app)),
        );
    }
    let _ = here;
    Default::default()
}

async fn run(mut driver: Driver, mut inbox: UnboundedReceiver<Report>) {
    let mut events = driver.client.events();
    // Le banc par fichiers (flux en boucle locale seulement) : un geste déposé se joue.
    let mut bench = tokio::time::interval(Duration::from_millis(250));
    let local = driver.feed.local;
    if let (true, Ok(AppUpdateAnswer::View(view))) = (local, driver.client.ask(AppUpdateIntent::View).await) {
        super::bench_files::write_view(&driver.state_dir, &view);
    }
    // Le premier de trois réveils (sans la macro `select!` de tokio, absente du verrou du bureau) :
    // chacune de ces attentes se laisse annuler sans rien perdre.
    let mut inbox_open = true;
    loop {
        let event = async { Wake::Event(events.next().await) };
        let report = async {
            if inbox_open {
                Wake::Report(inbox.recv().await)
            } else {
                std::future::pending().await
            }
        };
        let tick = async {
            if local {
                bench.tick().await;
                Wake::Bench
            } else {
                std::future::pending().await
            }
        };
        match smol::future::or(event, smol::future::or(report, tick)).await {
            Wake::Event(None) => return,
            Wake::Event(Some(Event::AppUpdate(AppUpdateEvent::Command { command }))) => driver.command(command).await,
            Wake::Event(Some(Event::AppUpdate(AppUpdateEvent::Changed { view }))) if local => {
                super::bench_files::write_view(&driver.state_dir, &view);
            }
            Wake::Event(Some(_)) => {}
            Wake::Report(Some(report)) => driver.report(report).await,
            Wake::Report(None) => inbox_open = false,
            Wake::Bench => {
                if let Some(action) = super::bench_files::take_action(&driver.state_dir) {
                    let _ = driver.client.ask(AppUpdateIntent::Act { action }).await;
                }
            }
        }
    }
}

/// Ce qui réveille la boucle du pilote.
enum Wake {
    Event(Option<Event>),
    Report(Option<Report>),
    Bench,
}

/// L'écran à rouvrir après une relance (`--resume-route=/chemin`), s'il y en a un.
pub fn resume_route(args: &[String]) -> Option<&str> {
    let route = args.iter().find_map(|arg| arg.strip_prefix(RESUME_ROUTE))?;
    (route.starts_with('/') && !route.starts_with("//")).then_some(route)
}
