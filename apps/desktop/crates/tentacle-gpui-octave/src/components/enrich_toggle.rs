//! La bascule ENRICHIR d'une playlist (M-18, vague 4M) : une pilule à libellé visible (« Enrichir » et son
//! interrupteur ; l'aide en infobulle), puis « Autres suggestions » (icône, infobulle) quand elle est allumée, et
//! « Recherche de suggestions… » pendant un tirage. Affichée SEULEMENT si le serveur sait enrichir (`octave.enrich`)
//! ET que son état dit `offered` (une extension fournit des suggestions à ce compte) — jamais par un nom
//! d'extension. L'état vient du serveur (`data::enrich_gestures`) ; cette vue ne décide rien.

use gpui::{AnyElement, App, SharedString, div, prelude::*, px};
use tentacle_gpui_kit::components::{Switch, tip};
use tentacle_gpui_kit::icons::{Icon, icon};
use tentacle_gpui_kit::t;
use tentacle_gpui_kit::theme::WEIGHT_SEMIBOLD;

use crate::data::{enrich, enrich_gestures};
use crate::theme as oc;

pub fn enrich_toggle(playlist: &str, cx: &App) -> Option<AnyElement> {
    if !enrich::offered(cx) {
        return None;
    }
    let state = enrich_gestures::state(playlist, cx).filter(|state| state.offered)?;
    let oc = oc::palette();
    let p = oc.base;
    let mut hint = t!("music:suggestions.enrich.hint");
    if let Some(count) = state.keep_after_plays {
        hint = format!("{hint} {}", t!("music:suggestions.enrich.keptAfter", count = count));
    }
    let (switch_id, refresh_id) = (playlist.to_owned(), playlist.to_owned());
    let pill = div()
        .id(SharedString::from(format!("octave-enrich-{playlist}")))
        .flex()
        .h(px(36.0))
        .items_center()
        .gap_2()
        .pl_3()
        .pr_2()
        .rounded_full()
        .bg(p.fill_subtle)
        .tooltip(tip(hint))
        .child(icon(Icon::SparkleFill, px(16.0), oc.accent))
        .child(
            div()
                .text_size(px(13.5))
                .font_weight(WEIGHT_SEMIBOLD)
                .text_color(p.text_primary)
                .child(t!("music:suggestions.enrich.label")),
        )
        .child(
            Switch::new(
                SharedString::from(format!("octave-enrich-switch-{playlist}")),
                state.enabled,
            )
            .on_change(move |on, _, cx| enrich_gestures::set(&switch_id, on, cx)),
        );
    let refresh = (state.enabled && !state.preparing).then(|| {
        div()
            .id(SharedString::from(format!("octave-enrich-refresh-{playlist}")))
            .flex()
            .size(px(36.0))
            .items_center()
            .justify_center()
            .rounded_full()
            .cursor_pointer()
            .hover(move |style| style.bg(oc.hover))
            .tooltip(tip(t!("music:suggestions.enrich.refresh")))
            .child(icon(Icon::ArrowsClockwise, px(18.0), p.text_secondary))
            .on_click(move |_, _, cx| enrich_gestures::refresh(&refresh_id, cx))
    });
    let preparing = state.preparing.then(|| {
        div()
            .text_xs()
            .text_color(p.text_tertiary)
            .child(t!("music:suggestions.enrich.preparing"))
    });
    Some(
        div()
            .flex()
            .items_center()
            .gap_2()
            .child(pill)
            .children(refresh)
            .children(preparing)
            .into_any_element(),
    )
}
