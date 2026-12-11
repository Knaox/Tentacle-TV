//! Les interrupteurs des mises à jour dans Réglages › Cet appareil, que la page des réglages place
//! par leur fente (`settings_slot`) :
//!
//! - « Ne plus m'informer des mises à jour » (H-21) : allumé, seules les importantes et les
//!   obligatoires s'annoncent (règle du moteur, `app_update/rule.rs`). Montré dès que le moteur
//!   répond : tout paquet livré a son flux, et l'app d'essai (sans flux) doit pouvoir le régler ;
//! - « Recevoir les versions bêta » (11/12) : lire le flux `beta` au lieu du flux `stable`
//!   (`app_update/beta.rs`). Montré seulement là où le moteur l'offre : un paquet dont le flux de
//!   livraison a un frère (Linux) — ni une boutique, ni le canal `dev`, ni un binaire sans flux.

use gpui::{App, Entity, IntoElement as _, ParentElement as _, Styled as _, WeakEntity, div};
use tentacle_client::{AppUpdateAction, AppUpdateView};
use tentacle_gpui_kit::components::Switch;
use tentacle_gpui_kit::settings_slot;

use super::{UpdateLayer, act};

/// La vue tenue par la couche, si elle vit encore.
fn view_of(layer: &WeakEntity<UpdateLayer>, cx: &App) -> Option<AppUpdateView> {
    let layer: Entity<UpdateLayer> = layer.upgrade()?;
    layer.read(cx).view.clone()
}

pub(super) fn provide(cx: &mut App, layer: WeakEntity<UpdateLayer>) {
    let quiet_layer = layer.clone();
    settings_slot::provide(cx, "appUpdateQuiet.trailing", move |_, cx| {
        let quiet = view_of(&quiet_layer, cx)?.quiet;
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
    settings_slot::provide(cx, "appUpdateBeta.trailing", move |_, cx| {
        let view = view_of(&layer, cx).filter(|view| view.enabled && view.beta_offered)?;
        Some(
            div()
                .relative()
                .children(tentacle_gpui_kit::bench::probe("appUpdateBeta"))
                .child(
                    Switch::new("appUpdateBeta", view.beta)
                        .on_change(|on, _, cx| act(AppUpdateAction::SetBeta { on }, cx)),
                )
                .into_any_element(),
        )
    });
}
