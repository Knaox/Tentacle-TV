//! La PORTE des nouveautés (`useWhatsNewGate.ts`) : UNE décision par lancement, quand la session
//! est ouverte, l'app visible (rideau levé), hors lecteur et hors écrans d'entrée, aucune autre
//! modale ouverte. Le MOTEUR tranche (`whatsNewDecide` : version vue, capacités du serveur,
//! audience, traits de l'appareil) ; « en attente » (le serveur n'a pas encore dit ce qu'il sait
//! faire) se retente au changement suivant de la session. Fermer, par n'importe quel geste, marque
//! la version vue (`whatsNewSeen`). L'invitation de la galerie passe APRÈS (`decided`).
mod page;
mod parts;
mod past;
mod registry;
mod releases;
mod scene;
mod view;

use gpui::{App, AppContext, Context, Entity, Global, Subscription};
use tentacle_client::{LibraryAnswer, LibraryIntent, WhatsNewAnswer, WhatsNewDecision, WhatsNewIntent};
use tentacle_gpui_kit::components::modal;
use tentacle_gpui_kit::{engine, route, session};

#[derive(Default)]
struct Gate {
    decided: bool,
    asking: bool,
    open: bool,
}

impl Global for Gate {}

struct Watcher {
    _session: Subscription,
    _route: Subscription,
}

struct WatcherHandle(#[allow(dead_code)] Entity<Watcher>);

impl Global for WatcherHandle {}

pub fn install(cx: &mut App) {
    // « Du neuf » : les mêmes nouveautés, relues quand on veut, version après version.
    route::register(cx, "/whats-new", |_, _, window, cx| {
        cx.new(|cx| page::NewsPage::new(window, cx)).into()
    });
    cx.set_global(Gate::default());
    let watcher = cx.new(|cx: &mut Context<Watcher>| Watcher {
        _session: session::observe(cx, |_, cx| {
            // Le serveur vient de dire ce qu'il sait faire : une porte « en attente » se retente.
            if cx.global::<Gate>().decided {
                return;
            }
            cx.defer(consider);
        }),
        // L'app quitte « Qui regarde ? », la connexion ou le lecteur : la porte se repose la question.
        _route: route::observe(cx, |_, cx| {
            if !cx.global::<Gate>().decided {
                cx.defer(consider);
            }
        }),
    });
    cx.set_global(WatcherHandle(watcher));
}

/// La porte a tranché (écran montré puis fermé, ou rien à montrer) : ce qui doit passer après
/// (l'invitation de la galerie) peut se montrer.
pub fn decided(cx: &App) -> bool {
    cx.try_global::<Gate>().is_none_or(|gate| gate.decided && !gate.open)
}

/// Les écrans où la porte attend : l'entrée (connexion, « Qui regarde ? »), le lecteur.
fn waits_on(path: &str) -> bool {
    crate::guard::is_public(path)
        || path.starts_with("/who-is-watching")
        || path.starts_with("/watch")
        // Le lecteur des bandes-annonces (M-11) : un lecteur aussi.
        || path.starts_with("/trailer")
        || path.starts_with("/pair")
}

/// Les conditions sont-elles réunies ? Alors, une seule fois, la décision du moteur.
pub fn consider(cx: &mut App) {
    let Some(gate) = cx.try_global::<Gate>() else { return };
    if gate.decided || gate.asking || session::view(cx).is_none() {
        return;
    }
    // Jamais décidé hors ligne : la configuration du serveur manque (la version serait notée vue
    // sans que ses nouveautés aient été jugées).
    if tentacle_gpui_kit::connectivity::offline(cx) {
        return;
    }
    if waits_on(&route::current(cx).path)
        || modal::is_open(cx)
        || crate::profiles::curtain_down(cx)
        || crate::profiles::opening_pending()
    {
        return;
    }
    // L'affiche d'invitation de la Famille passe AVANT. Pas encore tranchée : on la relance — elle
    // aussi s'est écartée pendant le rideau de « Qui regarde ? », et seule la porte se repose la
    // question à sa levée (sinon les nouveautés attendaient pour toujours). Tranchée, elle revient ici.
    if !crate::family_invite::decided(cx) {
        crate::family_invite::consider(cx);
        return;
    }
    cx.global_mut::<Gate>().asking = true;
    let client = engine::client(cx);
    let traits = if tentacle_gpui_kit::glass::enabled() {
        vec!["liquidGlass".to_owned()]
    } else {
        Vec::new()
    };
    cx.spawn(async move |cx| {
        let intent = WhatsNewIntent::Decide {
            current: None,
            is_admin: None,
            traits,
        };
        let decision = match client.ask(LibraryIntent::WhatsNew(intent)).await {
            Ok(LibraryAnswer::WhatsNew(WhatsNewAnswer::Decide(decision))) => Some(*decision),
            _ => None,
        };
        cx.update(|cx| {
            cx.global_mut::<Gate>().asking = false;
            match decision {
                // Pas encore de réponse du serveur (ou refus) : la porte se retentera.
                None | Some(WhatsNewDecision::Pending) => {}
                Some(WhatsNewDecision::Nothing) => {
                    cx.global_mut::<Gate>().decided = true;
                    crate::profiles::offer::reconsider(cx);
                }
                Some(WhatsNewDecision::Show { selection }) => {
                    let gate = cx.global_mut::<Gate>();
                    gate.decided = true;
                    if selection.features.is_empty() {
                        return;
                    }
                    gate.open = true;
                    modal::open(cx, 980.0, move |window, cx| {
                        cx.new(|cx| view::WhatsNewView::at_launch(selection, window, cx)).into()
                    });
                }
            }
        });
    })
    .detach();
}

/// Première installation (l'étape du choix du serveur) : la version courante est notée si rien ne
/// l'est encore — le moteur n'écrit que sur une clé absente (`whatsNewFreshInstall`). Sans elle,
/// la porte lirait « jamais rien noté ».
pub fn record_fresh_install(cx: &mut App) {
    if !engine::is_installed(cx) {
        return;
    }
    let client = engine::client(cx);
    let intent = WhatsNewIntent::FreshInstall {
        version: crate::help::APP_VERSION.to_owned(),
    };
    cx.spawn(async move |_| {
        let _ = client.ask(LibraryIntent::WhatsNew(intent)).await;
    })
    .detach();
}

/// L'écran s'est refermé (quel que soit le geste) : la version courante est vue, puis ce qui
/// attendait la porte.
fn closed(cx: &mut App) {
    if cx.has_global::<Gate>() {
        cx.global_mut::<Gate>().open = false;
    }
    let client = engine::client(cx);
    cx.spawn(async move |cx| {
        let _ = client
            .ask(LibraryIntent::WhatsNew(WhatsNewIntent::Seen { version: None }))
            .await;
        cx.update(crate::profiles::offer::reconsider);
    })
    .detach();
}
