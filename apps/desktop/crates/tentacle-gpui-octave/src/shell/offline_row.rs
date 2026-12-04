//! « Hors ligne », troisième ligne du cartouche du mode (Octave hors ligne, vague 4J, J-7) : l'état dit
//! sans bandeau, à sa place — sous « Mode musique » et « Films et séries » —, à la teinte d'avertissement
//! de la puce de la barre de Tentacle (`offline_nav.rs`). Le survol dit ce qui reste (la musique gardée) ;
//! le bouton à droite est la sortie : « Repasser en ligne » (mode manuel), « Réessayer » (serveur muet).
//! Seulement quand le moteur dit Octave hors ligne (`modeScope`).

use gpui::{AnyElement, App, div, prelude::*, px};
use tentacle_gpui_kit::icons::{Icon, icon};
use tentacle_gpui_kit::theme::{self, WEIGHT_SEMIBOLD};
use tentacle_gpui_kit::{bench, components, connectivity, t};

use crate::data::scope;
use crate::theme as oc;

pub fn offline_row(cx: &App) -> Option<AnyElement> {
    if !scope::current(cx).offline {
        return None;
    }
    let p = theme::palette();
    let oc = oc::palette();
    let manual = connectivity::manual(cx);
    let (hint, action) = if manual {
        ("musicOffline:mode.on", "downloads:offlineGoOnline")
    } else {
        ("musicOffline:mode.forced", "downloads:offlineRetry")
    };
    let button = div()
        .id("octave-offline-exit")
        .relative()
        .children(bench::probe("octave-offline-exit"))
        .flex()
        .flex_none()
        .size(px(28.0))
        .items_center()
        .justify_center()
        .rounded_full()
        .cursor_pointer()
        .hover(move |style| style.bg(oc.selected))
        .tooltip(components::tip(t!(action)))
        // « Réessayer » (K-2) : l'anneau d'attente à la place de l'icône tant que le moteur cherche.
        .child(if connectivity::retrying(cx) {
            components::spinner("octave-offline-wait", px(16.0), p.text_secondary).into_any_element()
        } else {
            icon(Icon::WifiHigh, px(16.0), p.text_secondary).into_any_element()
        })
        .on_click(move |_, _, cx| {
            cx.stop_propagation();
            if manual {
                connectivity::set_manual(false, cx);
            } else {
                connectivity::retry(cx);
            }
        });
    Some(
        div()
            .id("octave-offline-row")
            .relative()
            .children(bench::probe("octave-offline-row"))
            .flex()
            .w_full()
            .min_h(px(36.0))
            .items_center()
            .gap(px(10.0))
            .rounded(oc::RADIUS_NAV)
            .pl_2()
            .pr_1()
            .bg(p.status_warning_bg)
            .tooltip(components::tip(t!(hint)))
            .child(icon(Icon::WifiSlashFill, px(18.0), p.status_warning_fg))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .truncate()
                    .text_sm()
                    .font_weight(WEIGHT_SEMIBOLD)
                    .text_color(p.status_warning_fg)
                    .child(t!("musicOffline:mode.pill")),
            )
            .child(button)
            .into_any_element(),
    )
}
