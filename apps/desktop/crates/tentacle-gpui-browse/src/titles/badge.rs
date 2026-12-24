//! LA PASTILLE d'un titre hors bibliothèque, posée sur son affiche : les mots de l'extension (« Demandé », « En
//! partie »), au ton qu'elle a choisi. Sur une image, les tons sont vifs dans les deux schémas : c'est l'image qui
//! commande le contraste.
use gpui::{Div, Rgba, div, prelude::*, px};
use tentacle_client::{ExtBadge, ExtTone};
use tentacle_gpui_kit::cards::markers::ON_MEDIA_PILL;
use tentacle_gpui_kit::cards::outside::OutsideBadge;
use tentacle_gpui_kit::{i18n, theme};

fn ink(tone: ExtTone) -> Rgba {
    match tone {
        ExtTone::Neutral => theme::hex(0xFFFFFF),
        ExtTone::Info => theme::hex(0x7DD3FC),
        ExtTone::Success => theme::hex(0x6EE7B7),
        ExtTone::Warning => theme::hex(0xFCD34D),
    }
}

pub fn badge_of(badge: &ExtBadge) -> OutsideBadge {
    OutsideBadge {
        label: badge.label.clone(),
        ink: ink(badge.tone),
    }
}

/// « À la demande » d'une recommandation absente, ou l'état que l'extension en donne (« Demandé »).
pub fn on_demand_badge(state: Option<&ExtBadge>) -> OutsideBadge {
    state.map_or_else(
        || OutsideBadge {
            label: i18n::tr("reco:onDemandBadge"),
            ink: ink(ExtTone::Neutral),
        },
        badge_of,
    )
}

/// La même pastille, hors d'une carte (une ligne de ⌘K).
pub fn media_badge(badge: &ExtBadge) -> Div {
    div()
        .flex()
        .flex_none()
        .items_center()
        .h(px(22.0))
        .px(px(8.0))
        .rounded(px(7.0))
        .bg(ON_MEDIA_PILL)
        .text_size(px(12.0))
        .line_height(px(14.0))
        .font_weight(theme::WEIGHT_SEMIBOLD)
        .text_color(ink(badge.tone))
        .child(badge.label.clone())
}
