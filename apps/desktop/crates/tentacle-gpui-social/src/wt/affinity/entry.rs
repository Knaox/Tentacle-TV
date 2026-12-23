//! L'ENTRÉE de l'affinité, dans la salle. Seul, elle reste visible mais inactive, et dit pourquoi. Absente sans
//! affinité (pas de salle, ou en direct : SyncPlay n'en a pas).
use gpui::{App, Div, ParentElement, Styled, div, px};
use tentacle_client::WtAffinityView;
use tentacle_gpui_kit::components::{Button, ButtonVariant};
use tentacle_gpui_kit::{Icon, t, theme};

use super::{handle, said};

fn affinity_view(cx: &App) -> Option<WtAffinityView> {
    handle(cx)?.read(cx).view().cloned().filter(|view| view.available)
}

fn detail(view: &WtAffinityView) -> String {
    if view.alone {
        t!("watchTogether:affinityNeedTwo")
    } else if let Some(state) = &view.state {
        format!(
            "{} · {}",
            said::kind_label(state.kind),
            t!("watchTogether:affinityInProgress")
        )
    } else {
        t!("watchTogether:affinityFindHint")
    }
}

/// Le geste de la salle : chercher un titre ensemble, reprendre ou rejoindre la pile en cours.
pub fn hall_entry(cx: &App) -> Option<Div> {
    let view = affinity_view(cx)?;
    let p = theme::palette();
    let label = match &view.state {
        Some(_) if view.participant => t!("watchTogether:affinityResume"),
        Some(_) => t!("watchTogether:affinityJoin"),
        None => t!("watchTogether:affinityFind"),
    };
    Some(
        div()
            .mt(px(26.0))
            .flex()
            .items_center()
            .gap(px(14.0))
            .child(
                Button::new("affinity-entry", label)
                    .variant(ButtonVariant::Soft)
                    .icon(Icon::HandHeart)
                    .disabled(view.alone)
                    .on_click(|_, _, cx| super::open(cx)),
            )
            .child(
                div()
                    .min_w_0()
                    .max_w(px(360.0))
                    .text_size(px(14.0))
                    .line_height(px(20.0))
                    .text_color(p.text_tertiary)
                    .child(detail(&view)),
            ),
    )
}
