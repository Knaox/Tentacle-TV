//! La DÉMONSTRATION du menu de débogage (`debugUpdateDemo.ts`, `update-overlay-demo.js` de CEF) :
//! un état FACTICE montré à la place du vrai, sans rien demander au moteur. Ses boutons la
//! referment ; « Mettre à jour » joue l'installation trois secondes ; un écran bloquant (ou une
//! installation) se referme seul après six secondes. Le vrai état revient à la fin.
use std::time::Duration;

use gpui::{App, Context, Global, WeakEntity};
use tentacle_client::{
    AppUpdateButton, AppUpdateLevel, AppUpdateLocalized, AppUpdatePhase, AppUpdatePrompt, AppUpdateView, InstallChannel,
};
use tentacle_gpui_kit::route;

use super::UpdateLayer;

/// La couche posée (une fois le moteur démarré) : la démonstration passe par elle.
pub(super) struct Handle(pub(super) WeakEntity<UpdateLayer>);

impl Global for Handle {}

/// Les états que la démonstration sait montrer, dans l'ordre de la référence.
pub const CHOICES: &[(&str, &str)] = &[
    ("toast", "Notification"),
    ("testflight", "Build de test (TestFlight)"),
    ("ready", "Prête"),
    ("security", "Sécurité"),
    ("applying", "Installation"),
    ("rolledBack", "Annulée"),
    ("close", "Fermer"),
];

const VERSION: &str = "9.9.9";
const RESTART: Duration = Duration::from_secs(3);
const BLOCKING: Duration = Duration::from_secs(6);

fn base() -> AppUpdateView {
    AppUpdateView {
        enabled: true,
        current: env!("CARGO_PKG_VERSION").to_owned(),
        prompt: AppUpdatePrompt::Propose,
        level: AppUpdateLevel::Normal,
        action: AppUpdateButton::Install,
        install: InstallChannel::SelfReplace,
        version: VERSION.to_owned(),
        notes: AppUpdateLocalized {
            fr: "• Démonstration du menu de débogage\n• Aucune mise à jour ne sera installée\n• Les boutons referment cette démonstration".to_owned(),
            en: "• Debug menu demonstration\n• Nothing will be installed\n• The buttons close this demonstration".to_owned(),
        },
        reason: AppUpdateLocalized::default(),
        has_notes_page: false,
        phase: AppUpdatePhase::Idle,
        progress: None,
        retrying: false,
        installing: false,
        can_postpone: true,
        stable_exit: false,
        available: true,
        check: "ok",
        rolled_back: String::new(),
        quiet: false,
        beta_offered: false,
        beta: false,
        code: "",
    }
}

/// L'état factice d'un choix ; `None` pour « Fermer ».
fn snapshot(id: &str) -> Option<AppUpdateView> {
    let view = base();
    Some(match id {
        "close" => return None,
        // Un build de test d'Apple (K-13) : TestFlight en action principale, le retour à l'App Store.
        "testflight" => AppUpdateView {
            action: AppUpdateButton::OpenStore,
            install: InstallChannel::Store {
                store: tentacle_core::app_update::store_origin::TESTFLIGHT.to_owned(),
            },
            version: format!("{VERSION}+1538123"),
            stable_exit: true,
            ..view
        },
        "ready" => AppUpdateView {
            phase: AppUpdatePhase::Ready,
            ..view
        },
        "security" => AppUpdateView {
            prompt: AppUpdatePrompt::Block,
            level: AppUpdateLevel::Mandatory,
            phase: AppUpdatePhase::Downloading,
            progress: Some(0.6),
            installing: true,
            can_postpone: false,
            ..view
        },
        "applying" => installing(view),
        "rolledBack" => AppUpdateView {
            prompt: AppUpdatePrompt::None,
            rolled_back: VERSION.to_owned(),
            ..view
        },
        _ => AppUpdateView {
            phase: AppUpdatePhase::Downloading,
            progress: Some(0.42),
            ..view
        },
    })
}

fn installing(view: AppUpdateView) -> AppUpdateView {
    AppUpdateView {
        phase: AppUpdatePhase::Applying,
        installing: true,
        can_postpone: false,
        ..view
    }
}

fn layer(cx: &App) -> Option<WeakEntity<UpdateLayer>> {
    cx.try_global::<Handle>().map(|handle| handle.0.clone())
}

/// La démonstration est-elle montrée ?
pub fn active(cx: &App) -> bool {
    layer(cx)
        .and_then(|layer| layer.upgrade())
        .is_some_and(|layer| layer.read(cx).demo.is_some())
}

/// Pose (ou retire) l'état demandé ; la phrase que le menu affiche.
pub fn show(choice: Option<&str>, cx: &mut App) -> String {
    let Some(layer) = layer(cx) else {
        return "écran des mises à jour absent (moteur non démarré)".to_owned();
    };
    let id = choice.unwrap_or("toast");
    let next = snapshot(id);
    let label = CHOICES
        .iter()
        .find(|(key, _)| *key == id)
        .map_or(id, |(_, label)| label);
    let blocking = next
        .as_ref()
        .is_some_and(|view| view.prompt == AppUpdatePrompt::Block || view.installing);
    let shown = next.is_some();
    layer
        .update(cx, |me, cx| set(me, next, blocking.then_some(BLOCKING), cx))
        .ok();
    if !shown {
        return "démonstration de mise à jour refermée".to_owned();
    }
    let waits = !blocking
        && (route::current(cx).address().starts_with("/watch") || tentacle_gpui_kit::playback::music_playing());
    format!(
        "mise à jour : {label}{}{}",
        if waits {
            " — elle ATTEND la fin de la lecture pour paraître"
        } else {
            ""
        },
        if blocking {
            " — voile bloquant, refermé seul après 6 s"
        } else {
            ""
        }
    )
}

/// Un bouton de l'écran pendant la démonstration : elle se referme. `false` hors démonstration.
pub(super) fn end(cx: &mut App) -> bool {
    let Some(layer) = layer(cx).filter(|_| active(cx)) else {
        return false;
    };
    layer.update(cx, |me, cx| set(me, None, None, cx)).ok();
    true
}

/// « Mettre à jour » pendant la démonstration : l'installation se joue trois secondes.
pub(super) fn restart(cx: &mut App) -> bool {
    let Some(layer) = layer(cx).filter(|_| active(cx)) else {
        return false;
    };
    layer
        .update(cx, |me, cx| {
            let next = me.demo.clone().map(installing);
            set(me, next, Some(RESTART), cx);
        })
        .ok();
    true
}

/// Change l'état montré ; avec `close_after`, il se referme seul (sauf si un autre l'a remplacé).
fn set(
    me: &mut UpdateLayer,
    next: Option<AppUpdateView>,
    close_after: Option<Duration>,
    cx: &mut Context<UpdateLayer>,
) {
    me.demo = next;
    me.demo_epoch += 1;
    let epoch = me.demo_epoch;
    if let Some(after) = close_after {
        cx.spawn(async move |me, cx| {
            cx.background_executor().timer(after).await;
            me.update(cx, |me, cx| {
                if me.demo_epoch == epoch {
                    me.demo = None;
                    cx.notify();
                }
            })
            .ok();
        })
        .detach();
    }
    cx.notify();
}
