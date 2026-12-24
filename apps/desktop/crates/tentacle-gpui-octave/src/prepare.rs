//! Octave PRÊT AVANT LE CLIC (F-8, vague 4F) — `mode/OctaveModeSwitch.tsx`, `useOctaveAvailability.ts` : chez CEF,
//! le cache gardé d'Octave est relu dès le survol de la bascule et l'on ne change de page qu'ensuite (« jamais
//! d'écran vide ») ; la bascule n'existe que pour un compte qui a de la musique. Ici :
//!
//! - **dès la séance connue**, UNE question au moteur (« y a-t-il de la musique ? ») ; s'il y en a, AU REPOS
//!   (l'accueil de Tentacle posé), l'accueil d'Octave, ses playlists, sa phrase et les adresses de ses premières
//!   pochettes sont demandés d'avance, sous les clés des vues (`data/queries.rs`). Le premier clic les trouve :
//!   mesuré à plus d'une seconde d'attente sans cela (60 ms d'aller-retour, plafond de la transition) ;
//! - **la bascule de la barre** se montre quand le MOTEUR le dit (`modeStay` › `switchShown` : la réponse du
//!   serveur ; panne, hors ligne ou lancement : le miroir de l'appareil) — rien de musical dans Tentacle pour un
//!   compte sans musique (D-15). Le miroir ne retient que ce qu'un serveur a ÉTABLI (`mirrorNote`).
//!
//! Aucune règle ici : les faits sont relevés, le moteur tranche.

use std::time::Duration;

use gpui::{App, AppContext, AsyncApp, Context, Entity, Global, Subscription, Task, WeakEntity};
use serde_json::{Value, json};
use tentacle_client::{Client, MusicCall, Provider, SessionMode, SessionView};
use tentacle_gpui_kit::{activity, connectivity, device, engine, session};

use crate::data::first_screen::first_screen_art;
use crate::data::models::Playlist;
use crate::data::music::Home;
use crate::data::{art, door, music, queries};

/// Le miroir de la disponibilité d'Octave (`{ owner, available }`). Clé d'appareil : ne se renomme jamais.
const MIRROR_KEY: &str = "tentacle_octave_launch";
/// Le repos : plus aucune demande en vol depuis ce temps (l'accueil de Tentacle passe avant).
const CALM: Duration = Duration::from_millis(300);
const CALM_STEP: Duration = Duration::from_millis(50);
/// Au plus cette attente du repos ; ensuite on demande quand même.
const CALM_WAIT: Duration = Duration::from_secs(4);
/// Une panne (réseau, serveur muet) se redemande : après 5 s, 30 s, puis 2 min — et c'est tout.
const RETRIES: [Duration; 3] = [
    Duration::from_secs(5),
    Duration::from_secs(30),
    Duration::from_secs(120),
];

mod at_launch;
pub use at_launch::before_window;

pub struct Prepare {
    /// La séance pour laquelle tout ceci vaut.
    session: Option<SessionView>,
    /// La bascule de la barre se montre (dit par le moteur).
    shown: bool,
    /// L'appareil est hors ligne (le dernier état vu) : seul son CHANGEMENT relance.
    offline: bool,
    task: Option<Task<()>>,
    _session: Subscription,
    _connectivity: Subscription,
}

struct Kept(Entity<Prepare>);

impl Global for Kept {}

/// À l'installation de la zone : la préparation suit la séance.
pub fn install(cx: &mut App) {
    let prepare = cx.new(|cx| Prepare {
        session: None,
        shown: false,
        offline: connectivity::offline(cx),
        task: None,
        _session: session::observe(cx, |prepare: &mut Prepare, cx| prepare.follow(cx)),
        // Le retour du réseau (ou le hors ligne) change ce que le moteur dit de la bascule.
        _connectivity: connectivity::observe(cx, |prepare: &mut Prepare, cx| {
            let offline = connectivity::offline(cx);
            if offline != prepare.offline {
                prepare.offline = offline;
                prepare.restart(cx);
            }
        }),
    });
    prepare.update(cx, |prepare, cx| prepare.follow(cx));
    cx.set_global(Kept(prepare));
}

/// La bascule Tentacle → Octave se montre-t-elle ?
pub fn switch_shown(cx: &App) -> bool {
    cx.try_global::<Kept>().is_some_and(|kept| kept.0.read(cx).shown)
}

impl Prepare {
    /// La séance du kit a changé : seule une AUTRE séance (compte, serveur) relance tout — sa photo, ses
    /// fonctions ou sa séance de profil changent sans que la musique change.
    fn follow(&mut self, cx: &mut Context<Self>) {
        let now = session::view(cx);
        if now == self.session {
            return;
        }
        self.session = now;
        self.set_shown(false, cx);
        self.restart(cx);
    }

    fn restart(&mut self, cx: &mut Context<Self>) {
        self.task = None;
        let Some(view) = self.session.clone() else { return };
        if !engine::is_installed(cx) {
            return;
        }
        let client = engine::client(cx);
        let owner = owner_of(&view);
        self.task = Some(cx.spawn(async move |this, cx| run(this, client, owner, cx).await));
    }

    fn set_shown(&mut self, shown: bool, cx: &mut Context<Self>) {
        if self.shown != shown {
            self.shown = shown;
            // La barre du haut lit `switch_shown` à son rendu : elle se redessine.
            cx.refresh_windows();
        }
    }
}

/// Ce que l'appareil sait de la séance, pour la règle du moteur.
struct Facts {
    fresh: Value,
    failed: bool,
    config_known: bool,
    mirror_available: bool,
}

/// `/api/config` a-t-il RÉPONDU ? En direct, Jellyfin répond lui-même. Avec un serveur : il rend la musique
/// (il l'a donc déclarée), ou au moins une fonction (son registre n'est pas vide) — sinon on ne sait pas, et une
/// absence n'est jamais ÉTABLIE sur une panne.
fn config_known(status: &Value, cx: &App) -> bool {
    let Some(view) = session::view(cx) else { return false };
    if view.mode == SessionMode::Direct || !status["provider"].is_null() {
        return true;
    }
    session::features(cx).is_some_and(|view| {
        view.settled
            && view
                .features
                .iter()
                .any(|feature| feature.available && feature.provider == Some(Provider::Tentacle))
    })
}

/// L'identité de la séance (`<serveur>|<compte>`), celle du miroir.
fn owner_of(view: &SessionView) -> String {
    format!("{}|{}", view.server_url, view.user_id)
}

/// Le serveur n'a pas encore répondu : ce que dit le miroir de l'appareil.
async fn waiting(client: &Client, owner: &str) -> Facts {
    let unknown = json!({ "available": false, "settled": false });
    let launch = door::ask(
        client,
        json!({ "type": "modeLaunch", "owner": owner, "fresh": unknown }),
    )
    .await;
    let mirror_available =
        launch.is_ok_and(|told| told["mirror"]["owner"] == owner && told["mirror"]["available"] == true);
    Facts {
        fresh: unknown,
        failed: false,
        config_known: false,
        mirror_available,
    }
}

/// Ce que le moteur dit de la bascule d'après ces faits (`modeStay`).
async fn switch_shown_for(client: &Client, facts: &Facts, offline: bool) -> Option<Value> {
    let ask = json!({ "type": "modeStay", "fresh": facts.fresh, "failed": facts.failed,
        "configKnown": facts.config_known, "offline": offline, "mirrorAvailable": facts.mirror_available });
    door::ask(client, ask).await.ok()
}

/// Demande au moteur ce que devient la bascule, l'applique, et tient le miroir.
async fn judge(this: &WeakEntity<Prepare>, client: &Client, owner: &str, facts: Facts, cx: &mut AsyncApp) {
    let offline = cx.update(|cx| connectivity::offline(cx));
    let Some(told) = switch_shown_for(client, &facts, offline).await else {
        return;
    };
    let shown = told["switchShown"] == true;
    let note = told["mirrorNote"].as_bool();
    let owner = owner.to_owned();
    let _ = this.update(cx, |prepare, cx| {
        if let Some(available) = note {
            device::set(
                MIRROR_KEY,
                &json!({ "owner": owner, "available": available }).to_string(),
                cx,
            );
        }
        prepare.set_shown(shown, cx);
    });
}

/// Attend le repos de l'app (l'accueil de Tentacle a fini ses demandes), borné.
async fn calm(cx: &mut AsyncApp) {
    let (mut quiet, mut waited) = (Duration::ZERO, Duration::ZERO);
    while quiet < CALM && waited < CALM_WAIT {
        cx.background_executor().timer(CALM_STEP).await;
        waited += CALM_STEP;
        quiet = if activity::in_flight() == 0 {
            quiet + CALM_STEP
        } else {
            Duration::ZERO
        };
    }
}

async fn run(this: WeakEntity<Prepare>, client: Client, owner: String, cx: &mut AsyncApp) {
    // 1. Le miroir : pour qui avait de la musique au dernier passage, la bascule paraît dès le lancement.
    let waiting = waiting(&client, &owner).await;
    let mirror_available = waiting.mirror_available;
    judge(&this, &client, &owner, waiting, cx).await;
    // 2. La question, tout de suite (une ou deux lectures légères) — redemandée sur une panne, jamais prise pour
    //    une absence. Ce qui pèse (l'accueil d'Octave) attend le REPOS : l'accueil de Tentacle passe avant.
    let mut retries = RETRIES.iter();
    loop {
        let status = music::music(&client, MusicCall::Status).await;
        let facts = match &status {
            Ok(status) => Facts {
                fresh: json!({ "available": status["available"] == true, "settled": true }),
                failed: false,
                config_known: cx.update(|cx| config_known(status, cx)),
                mirror_available,
            },
            Err(_) => Facts {
                fresh: json!({ "available": false, "settled": false }),
                failed: true,
                config_known: false,
                mirror_available,
            },
        };
        let (settled, available) = (facts.config_known, facts.fresh["available"] == true);
        judge(&this, &client, &owner, facts, cx).await;
        if available {
            calm(cx).await;
            warm(cx).await;
        }
        // Établi (ou trois essais sans réponse : la prochaine séance, le retour du réseau redemanderont).
        let Some(wait) = retries.next().filter(|_| !settled && !available) else {
            return;
        };
        cx.background_executor().timer(*wait).await;
    }
}

/// Octave d'avance : l'accueil et les playlists dans le cache des réponses, la phrase d'accueil, puis les
/// adresses des pochettes du premier écran (un calcul du moteur, sans réseau).
async fn warm(cx: &mut AsyncApp) {
    let (home_tx, home_rx) = futures_channel::oneshot::channel::<Option<Home>>();
    let (lists_tx, lists_rx) = futures_channel::oneshot::channel::<Option<Vec<Playlist>>>();
    cx.update(|cx| {
        engine::prefetch(cx, queries::home_key(), queries::FRESH, move |client| async move {
            let answer = queries::home(client).await;
            let _ = home_tx.send(answer.as_ref().ok().cloned());
            answer
        });
        engine::prefetch(cx, queries::playlists_key(), queries::FRESH, move |client| async move {
            let answer = queries::playlists(client).await;
            let _ = lists_tx.send(answer.as_ref().ok().cloned());
            answer
        });
        crate::views::greeting_prepare(cx);
        // Les ambiances de l'extension de musique, s'il y en a une (aucune requête sinon).
        let lang = tentacle_gpui_kit::i18n::current_lang().code();
        let settled = queries::session_settled(cx);
        engine::prefetch(
            cx,
            queries::moods_key(lang, settled),
            queries::MOODS_FRESH,
            move |client| queries::moods(client, lang),
        );
    });
    // Un envoi abandonné (réponse déjà fraîche, demande déjà en vol) : rien à préparer de plus.
    let home = home_rx.await.ok().flatten();
    let playlists = lists_rx.await.ok().flatten().unwrap_or_default();
    if let Some(home) = home {
        cx.update(|cx| {
            for address in first_screen_art(&home, &playlists) {
                art::resolve(&address, cx);
            }
        });
    }
}
