//! L'ÉCRAN des mises à jour — une VUE : le moteur (`app_update/`) dit quoi afficher (rien, proposer,
//! insister, bloquer) et ce que fait le bouton ; le pilote (`update/`) exécute. Une couche de racine,
//! au-dessus des pages et du lecteur :
//!
//! - « Mise à jour annulée » passe avant un avis ; l'écran plein d'une OBLIGATOIRE passe avant tout ;
//! - l'avis d'une normale ne paraît qu'une fois par version (le moteur le retient : `Shown`) ;
//! - un avis (et « annulée ») ATTEND la fin d'une lecture (`viewFor` de la surcouche de CEF) ;
//!   l'écran bloquant n'attend pas.
//!
//! Deux moments que le moteur ne dit pas, parce qu'ils ne décident de rien (ici, pour les trois
//! systèmes) :
//! - l'INSTALLATION se montre : copie déjà prête, « Mettre à jour » la posait et relançait l'app en
//!   moins d'une seconde, sans un mot — l'avis dit d'abord qu'il installe (`APPLY_SHOWN`) ;
//! - « Mise à jour installée », au premier lancement du paquet posé (`update/fresh.rs`).
//!
//! Le menu de débogage y montre un état factice (`demo`).
//!
//! Repris du bureau Rust d'avant (`screens-ensemble/app_update/`), dans la peau de la surcouche de
//! l'app CEF de référence. Rien ne paraît sans flux compilé (`enabled` faux).
pub mod demo;
mod installed;
mod mandatory;
mod notice;
mod server_notice;
pub(crate) mod settle;
mod skin;
mod words;

use std::time::Duration;

use gpui::{
    AnyElement, App, AppContext as _, Context, FocusHandle, IntoElement, ParentElement as _, Render, Styled as _,
    Subscription, Window, div,
};
use tentacle_client::{
    AppUpdateAction, AppUpdateAnswer, AppUpdateButton, AppUpdateEvent, AppUpdateIntent, AppUpdatePhase,
    AppUpdatePrompt, AppUpdateView, Event,
};
use tentacle_gpui_kit::components::Switch;
use tentacle_gpui_kit::{engine, layers, route, settings_slot};

/// Ce qu'on laisse VOIR de l'installation avant que l'app ne se relance : la copie est déjà
/// préparée et vérifiée, la poser prend moins d'une seconde.
const APPLY_SHOWN: Duration = Duration::from_millis(1200);

pub struct UpdateLayer {
    view: Option<AppUpdateView>,
    /// « Mettre à jour » vient d'être demandé, copie prête : l'avis montre l'installation.
    applying: bool,
    /// Ce lancement suit une mise à jour : à dire (une fois, dix secondes).
    installed: bool,
    /// La version dont l'avis d'une normale a déjà été dit au moteur (`Shown`).
    shown: Option<String>,
    /// Ce que le moteur sait des lectures : le lecteur, une écoute d'Octave (`SetPlaying`, chacun
    /// son signal) — c'est lui qui retient les avis pendant une lecture (relevé `coeur`, 4K).
    told_playing: (bool, bool),
    /// La version dont l'écran OBLIGATOIRE a déjà fermé la lecture, le PiP et la séance (`settle`).
    settled: Option<String>,
    /// L'état factice du menu de débogage, montré à la place du vrai.
    demo: Option<AppUpdateView>,
    demo_epoch: u64,
    focus: FocusHandle,
    _events: Subscription,
}

/// Pose la couche (une fois, moteur démarré).
pub fn install(cx: &mut App) {
    if !engine::is_installed(cx) {
        return;
    }
    let layer = cx.new(UpdateLayer::new);
    cx.set_global(demo::Handle(layer.downgrade()));
    // Au-dessus de tout, menu de débogage compris : la surcouche de la coquille de CEF couvre la
    // page entière (un écran bloquant rend tout inerte, ce menu aussi).
    layers::register(cx, layers::TOAST + 80, move |_, _| {
        Some(layer.clone().into_any_element())
    });
    // L'avis « serveur Tentacle à mettre à jour » (H-23), dans la même peau.
    server_notice::install(cx);
    // H-21 : l'interrupteur « Ne plus m'informer des mises à jour » de Réglages › Cet appareil. Allumé :
    // seules les importantes et les obligatoires s'annoncent (règle du moteur, `app_update/rule.rs`).
    // Montré dès que le moteur répond : tout paquet livré a son flux, et l'app d'essai (sans flux) doit
    // pouvoir le régler.
    let weak = cx.global::<demo::Handle>().0.clone();
    settings_slot::provide(cx, "appUpdateQuiet.trailing", move |_, cx| {
        let view = weak.upgrade()?.read(cx).view.clone()?;
        let quiet = view.quiet;
        Some(
            div()
                .relative()
                .children(tentacle_gpui_kit::bench::probe("appUpdateQuiet"))
                .child(
                    Switch::new("appUpdateQuiet", quiet)
                        .on_change(|on, _, cx| act(AppUpdateAction::SetQuiet { on }, cx)),
                )
                .into_any_element(),
        )
    });
}

impl UpdateLayer {
    fn new(cx: &mut Context<Self>) -> Self {
        let client = engine::client(cx);
        cx.spawn(async move |me, cx| {
            if let Ok(AppUpdateAnswer::View(first)) = client.ask(AppUpdateIntent::View).await {
                me.update(cx, |me, cx| {
                    me.view = Some(*first);
                    cx.notify();
                })
                .ok();
            }
        })
        .detach();
        installed::watch(cx);
        Self {
            view: None,
            applying: false,
            installed: false,
            shown: None,
            told_playing: (false, false),
            settled: None,
            demo: None,
            demo_epoch: 0,
            focus: cx.focus_handle(),
            _events: engine::on_event(cx, |me, event, cx| {
                if let Event::AppUpdate(AppUpdateEvent::Changed { view }) = event {
                    // La pose n'a pas eu lieu (assistant refusé, copie perdue) : l'avis reprend.
                    if matches!(view.phase, AppUpdatePhase::Failed | AppUpdatePhase::Idle) {
                        me.applying = false;
                    }
                    me.view = Some(view.as_ref().clone());
                    cx.notify();
                }
            }),
        }
    }

    /// La copie est préparée : « Mettre à jour » n'a plus qu'à la poser.
    fn ready_to_apply(&self) -> bool {
        self.demo.is_none()
            && self.view.as_ref().is_some_and(|view| {
                view.action == AppUpdateButton::Install && view.phase == AppUpdatePhase::Ready && !view.installing
            })
    }

    fn set_installed(&mut self, on: bool, cx: &mut Context<Self>) {
        self.installed = on;
        cx.notify();
    }

    /// « Mise à jour installée », s'il y a lieu ; jamais par-dessus une lecture.
    fn installed_notice(&self, busy: bool) -> AnyElement {
        if self.installed && !busy {
            notice::installed(crate::host::APP_VERSION, crate::update::build_number())
        } else {
            div().into_any_element()
        }
    }
}

/// Dit le geste au moteur ; la vue revient par son évènement.
pub(super) fn act(action: AppUpdateAction, cx: &mut App) {
    if demo::end(cx) {
        return;
    }
    tell(action, cx);
}

/// Le geste, dit au moteur SANS regarder la démonstration : le seul chemin permis depuis le rendu de
/// la couche — `demo::end` la relit, et GPUI refuse de relire une entité pendant qu'elle se rend
/// (l'app paniquait à l'instant où le premier avis paraissait ; banc `update-bench/linux.sh`, 03/12).
fn tell(action: AppUpdateAction, cx: &mut App) {
    let client = engine::client(cx);
    cx.spawn(async move |_| {
        let _ = client.ask(AppUpdateIntent::Act { action }).await;
    })
    .detach();
}

/// Dit au moteur qu'une lecture commence ou finit (le lecteur vidéo, ou une écoute : `music`).
fn tell_playing(on: bool, music: bool, cx: &mut App) {
    let client = engine::client(cx);
    cx.spawn(async move |_| {
        let _ = client.ask(AppUpdateIntent::SetPlaying { on, music }).await;
    })
    .detach();
}

/// Le bouton principal : installer et relancer, ouvrir la boutique, ou dire comment — avec l'écran
/// où l'on est, rouvert après la relance (jamais une lecture).
pub(super) fn press(cx: &mut App) {
    if demo::restart(cx) {
        return;
    }
    let here = route::current(cx).address();
    let route = if here.starts_with("/watch/") {
        String::new()
    } else {
        here
    };
    let install = AppUpdateAction::Install { route };
    let layer = cx.try_global::<demo::Handle>().and_then(|handle| handle.0.upgrade());
    let Some(layer) = layer.filter(|layer| layer.read(cx).applying || layer.read(cx).ready_to_apply()) else {
        // Rien de prêt (ou un autre bouton : boutique, page) : le moteur montre lui-même où il en est.
        return act(install, cx);
    };
    if layer.read(cx).applying {
        return;
    }
    // Copie prête : la pose est immédiate. L'avis la MONTRE d'abord, puis le moteur la joue.
    eprintln!("[update] installation annoncée (copie prête)");
    layer.update(cx, |layer, cx| {
        layer.applying = true;
        cx.notify();
    });
    cx.spawn(async move |cx| {
        cx.background_executor().timer(APPLY_SHOWN).await;
        cx.update(|cx| act(install, cx));
    })
    .detach();
}

impl Render for UpdateLayer {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let demo = self.demo.is_some();
        // Une lecture en cours (le lecteur, une musique d'Octave) : un avis attend qu'elle finisse.
        let (watching, listening) = (
            route::current(cx).address().starts_with("/watch"),
            tentacle_gpui_kit::playback::music_playing(),
        );
        let busy = watching || listening;
        // Chaque signal ne part qu'à son changement : le moteur tient sa règle (`waiting-playback`).
        let (told_watching, told_listening) = self.told_playing;
        if watching != told_watching {
            tell_playing(watching, false, cx);
        }
        if listening != told_listening {
            tell_playing(listening, true, cx);
        }
        self.told_playing = (watching, listening);
        // Une lecture qui (re)commence : sous l'écran obligatoire, elle se refermera.
        let started = (watching && !told_watching) || (listening && !told_listening);
        let Some(mut view) = self
            .demo
            .clone()
            .or_else(|| self.view.clone())
            .filter(|view| view.enabled)
        else {
            return self.installed_notice(busy);
        };
        if self.applying && !demo {
            // L'installation demandée, copie prête : l'avis la dit, sans échappatoire.
            (view.installing, view.phase, view.can_postpone) = (true, AppUpdatePhase::Applying, false);
        }
        // Hors de l'écran bloquant, le focus qu'il tenait est rendu (la racine le reprend).
        if view.prompt != AppUpdatePrompt::Block && self.focus.is_focused(window) {
            window.blur(cx);
        }
        if !view.rolled_back.is_empty() && view.prompt != AppUpdatePrompt::Block {
            return if busy {
                div().into_any_element()
            } else {
                notice::rolled_back(&view.rolled_back)
            };
        }
        match view.prompt {
            AppUpdatePrompt::Block => {
                // 05/12 : la lecture en cours se ferme proprement, le PiP aussi, la séance se quitte —
                // seul l'écran obligatoire reste (une fois par version, et à toute lecture relancée).
                if !demo && (self.settled.as_deref() != Some(view.version.as_str()) || started) {
                    self.settled = Some(view.version.clone());
                    settle::on_block(engine::client(cx), cx);
                }
                // Le focus entre dans le panneau et n'en sort plus.
                if !self.focus.is_focused(window) {
                    window.focus(&self.focus, cx);
                }
                mandatory::mandatory(&view, &self.focus)
            }
            AppUpdatePrompt::Propose | AppUpdatePrompt::Insist if busy && !view.installing => div().into_any_element(),
            AppUpdatePrompt::Propose | AppUpdatePrompt::Insist => {
                if !demo
                    && view.prompt == AppUpdatePrompt::Propose
                    && self.shown.as_deref() != Some(view.version.as_str())
                {
                    self.shown = Some(view.version.clone());
                    // Pas `act` : on est DANS le rendu de la couche, et ce n'est pas une démonstration.
                    tell(AppUpdateAction::Shown, cx);
                }
                notice::update_notice(&view)
            }
            AppUpdatePrompt::None => self.installed_notice(busy),
        }
    }
}
