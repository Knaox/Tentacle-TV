//! L'ÉCRAN des mises à jour — une VUE : le moteur (`app_update/`) dit quoi afficher (rien, proposer,
//! insister, bloquer) et ce que fait le bouton ; le pilote (`update/`) exécute. Une couche de racine,
//! au-dessus des pages et du lecteur :
//!
//! - « Mise à jour annulée » passe avant un avis ; l'écran plein d'une OBLIGATOIRE passe avant tout ;
//! - l'avis d'une normale ne paraît qu'une fois par version (le moteur le retient : `Shown`) ;
//! - un avis (et « annulée ») ATTEND la fin d'une lecture (`viewFor` de la surcouche de CEF) ;
//!   l'écran bloquant n'attend pas.
//!
//! Le menu de débogage y montre un état factice (`demo`).
//!
//! Repris du bureau Rust d'avant (`screens-ensemble/app_update/`), dans la peau de la surcouche de
//! l'app CEF de référence. Rien ne paraît sans flux compilé (`enabled` faux).
pub mod demo;
mod mandatory;
mod notice;
mod server_notice;
mod skin;
mod words;

use gpui::{
    App, AppContext as _, Context, FocusHandle, IntoElement, ParentElement as _, Render, Styled as _, Subscription,
    Window, div,
};
use tentacle_client::{
    AppUpdateAction, AppUpdateAnswer, AppUpdateEvent, AppUpdateIntent, AppUpdatePrompt, AppUpdateView, Event,
};
use tentacle_gpui_kit::components::Switch;
use tentacle_gpui_kit::{engine, layers, route, settings_slot};

pub struct UpdateLayer {
    view: Option<AppUpdateView>,
    /// La version dont l'avis d'une normale a déjà été dit au moteur (`Shown`).
    shown: Option<String>,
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
        Self {
            view: None,
            shown: None,
            demo: None,
            demo_epoch: 0,
            focus: cx.focus_handle(),
            _events: engine::on_event(cx, |me, event, cx| {
                if let Event::AppUpdate(AppUpdateEvent::Changed { view }) = event {
                    me.view = Some(view.as_ref().clone());
                    cx.notify();
                }
            }),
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
    act(AppUpdateAction::Install { route }, cx);
}

impl Render for UpdateLayer {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let demo = self.demo.is_some();
        let Some(view) = self
            .demo
            .clone()
            .or_else(|| self.view.clone())
            .filter(|view| view.enabled)
        else {
            return div().into_any_element();
        };
        // Hors de l'écran bloquant, le focus qu'il tenait est rendu (la racine le reprend).
        if view.prompt != AppUpdatePrompt::Block && self.focus.is_focused(window) {
            window.blur(cx);
        }
        // Une lecture en cours (le lecteur, une musique d'Octave) : l'avis attend qu'elle finisse.
        let busy = route::current(cx).address().starts_with("/watch") || tentacle_gpui_kit::playback::music_playing();
        if !view.rolled_back.is_empty() && view.prompt != AppUpdatePrompt::Block {
            return if busy {
                div().into_any_element()
            } else {
                notice::rolled_back(&view.rolled_back)
            };
        }
        match view.prompt {
            AppUpdatePrompt::Block => {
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
            AppUpdatePrompt::None => div().into_any_element(),
        }
    }
}
