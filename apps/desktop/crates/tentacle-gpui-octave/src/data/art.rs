//! Les adresses AFFICHABLES des pochettes (`artworkSrcOf` du web) : le moteur les rend absolues,
//! le jeton seulement vers la session (`octave.artworkSources`). Une adresse inconnue est demandée
//! (par LOTS : toutes celles d'une image, en une demande) puis gardée ; l'image se redessine alors.
//! Aucune adresse n'est composée ici.
//!
//! D-48 (« parfois, plus aucune pochette, même en revenant ») : l'adresse gardée l'était POUR
//! TOUJOURS, quelle qu'elle soit. Trois façons de la garder fausse, toutes fermées ici
//! (`sources.rs`, essais) :
//! - une réponse d'une séance PRÉCÉDENTE (changer de profil pendant qu'un lot volait) arrivait
//!   après l'oubli et reposait l'ancien jeton : 401 sur chaque pochette ;
//! - une réponse rendue SANS séance prête (capacités du serveur pas encore lues) gardait le
//!   chemin relatif, que le chargeur ne sait pas joindre ;
//! - un lot refusé n'était jamais redemandé, et rien ne redessinait les vues.

mod sources;

use std::time::Duration;

use gpui::{App, AppContext, Context, Entity, Global, Subscription};
use serde_json::json;
use tentacle_gpui_kit::engine;

use super::door;
use sources::ArtSources;

impl Global for ArtSources {}

/// Ce que les vues observent : des adresses sont arrivées (une vue en cache ne se redessine que
/// sur SA notification, jamais sur un état global).
pub struct ArtArrived;

struct ArtTick(Entity<ArtArrived>);

impl Global for ArtTick {}

fn tick(cx: &mut App) -> Entity<ArtArrived> {
    if let Some(tick) = cx.try_global::<ArtTick>() {
        return tick.0.clone();
    }
    let tick = cx.new(|_| ArtArrived);
    cx.set_global(ArtTick(tick.clone()));
    tick
}

fn wake_views(cx: &mut App) {
    let tick = tick(cx);
    cx.notify(tick.entity_id());
}

/// La vue se redessine quand des adresses de pochettes arrivent.
pub fn observe<V: 'static>(cx: &mut Context<V>) -> Subscription {
    let tick = tick(cx);
    cx.observe(&tick, |_, _, cx| cx.notify())
}

/// L'adresse affichable de `url`, si elle est déjà connue ; sinon elle est demandée.
pub fn resolve(url: &str, cx: &mut App) -> Option<String> {
    let sources = cx.default_global::<ArtSources>();
    let (shown, schedule) = sources.resolve(url);
    if schedule {
        cx.defer(flush);
    }
    shown
}

/// La session change : les adresses gardées ne valent plus (autre serveur, autre jeton) — et un
/// lot encore en vol ne vaudra plus rien à son retour.
pub fn forget(cx: &mut App) {
    cx.default_global::<ArtSources>().forget();
    // Les vues redemandent leurs adresses pour la séance nouvelle.
    wake_views(cx);
}

fn flush(cx: &mut App) {
    if !engine::is_installed(cx) {
        cx.default_global::<ArtSources>().unschedule();
        return;
    }
    let Some((generation, urls)) = cx.default_global::<ArtSources>().take_batch() else {
        return;
    };
    let client = engine::client(cx);
    cx.spawn(async move |cx| {
        let answer = door::ask(&client, json!({ "type": "artworkSources", "urls": urls })).await;
        let shown = match answer {
            Ok(answer) => serde_json::from_value::<Vec<String>>(answer).ok(),
            Err(code) => {
                // Un code fermé seulement (jamais une adresse : elle peut porter un jeton).
                bench_note(&format!("lot de {} refusé ({code})", urls.len()));
                None
            }
        };
        cx.update(|cx| {
            let sources = cx.default_global::<ArtSources>();
            let outcome = match shown {
                Some(shown) => sources.accept(generation, &urls, shown),
                None => sources.refuse(generation, &urls),
            };
            if outcome.arrived {
                wake_views(cx);
            }
            if let Some(wait) = outcome.retry_in {
                bench_note(&format!("nouvel essai dans {} ms", wait.as_millis()));
                schedule_retry(wait, cx);
            }
        });
    })
    .detach();
}

/// Au banc seulement (canal ouvert) : ce que les lots deviennent, sur la sortie d'erreur.
fn bench_note(line: &str) {
    if std::env::var_os("TENTACLE_BENCH_PORT").is_some() {
        eprintln!("octave-banc pochettes : {line}");
    }
}

/// Un nouvel essai après `wait` (lot refusé, ou adresse pas encore affichable).
fn schedule_retry(wait: Duration, cx: &mut App) {
    cx.spawn(async move |cx| {
        cx.background_executor().timer(wait).await;
        cx.update(|cx| {
            cx.default_global::<ArtSources>().retry_fired();
            flush(cx);
        });
    })
    .detach();
}
