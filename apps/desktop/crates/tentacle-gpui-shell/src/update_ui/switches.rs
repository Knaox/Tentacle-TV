//! Les interrupteurs des mises à jour dans Réglages › Compte et sécurité, que la page des réglages place
//! par leur fente (`settings_slot`) :
//!
//! - « Ne plus m'informer des mises à jour » (H-21) : allumé, seules les importantes et les
//!   obligatoires s'annoncent (règle du moteur, `app_update/rule.rs`). Montré dès que le moteur
//!   répond : tout paquet livré a son flux, et l'app d'essai (sans flux) doit pouvoir le régler ;
//! - « Recevoir les versions bêta » (11/12) : lire le flux `beta` au lieu du flux `stable`
//!   (`app_update/beta.rs`), dans Compte et sécurité › Mises à jour (25/12). Montré seulement là où le
//!   moteur l'offre : un paquet dont le flux de livraison a un frère (Linux) — ni une boutique, ni le
//!   canal `dev`, ni un binaire sans flux. Un paquet deb, rpm ou pacman ne se remplace pas : la ligne le dit.

use gpui::{App, Entity, IntoElement as _, ParentElement as _, Styled as _, WeakEntity, div, px};
use tentacle_client::{AppUpdateAction, AppUpdateView, InstallChannel};
use tentacle_gpui_kit::components::Switch;
use tentacle_gpui_kit::{settings_slot, t, theme};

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
    let hint_layer = layer.clone();
    settings_slot::provide(cx, "appUpdateBeta", move |_, cx| {
        let view = view_of(&hint_layer, cx).filter(|view| view.enabled && view.beta_offered)?;
        let InstallChannel::PackageManager { format } = &view.install else {
            return None;
        };
        let hint = t!("about:updatesBetaPackage", format = format);
        let ink = theme::palette().text_tertiary;
        Some(
            div()
                .text_size(px(14.0))
                .line_height(px(20.0))
                .text_color(ink)
                .child(hint)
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
