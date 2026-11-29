//! LA PASTILLE d'un titre hors bibliothèque (`ExternalBadge`, posée sur une affiche) : les mots
//! de l'extension (« Demandé », « En partie »), au ton qu'elle a choisi.
//!
//! Sur une image la pastille suit ses propres jetons (`--media-badge-*` de `surfaces.css`) : la
//! même plaque sombre dans les deux thèmes, l'encre vive du ton — les paires des surfaces sont
//! illisibles sur une affiche en thème clair.
use gpui::{Div, Rgba, div, prelude::*, px};
use tentacle_client::{ExtBadge, ExtTone};
use tentacle_gpui_kit::cards::frame::Scale;
use tentacle_gpui_kit::theme;

/// `rgba(var(--scrim-media-rgb), 0.72)`.
const PLATE: Rgba = theme::hex_alpha(0x000000, 0.72);

fn ink(tone: ExtTone) -> Rgba {
    match tone {
        ExtTone::Neutral => theme::palette().on_media_primary,
        ExtTone::Info => theme::hex(0x60A5FA),
        ExtTone::Success => theme::hex(0x34D399),
        ExtTone::Warning => theme::hex(0xFBBF24),
    }
}

/// `inline-flex h-5 items-center rounded-chip px-1.5 text-[11px] font-semibold leading-none`.
pub fn media_badge(badge: &ExtBadge) -> Div {
    div()
        .flex()
        .flex_none()
        .items_center()
        .h(px(20.0))
        .px(px(6.0))
        .rounded(theme::RADIUS_SM)
        .bg(PLATE)
        .text_size(px(11.0))
        .line_height(px(11.0))
        .font_weight(theme::WEIGHT_SEMIBOLD)
        .text_color(ink(badge.tone))
        .child(badge.label.clone())
}

/// « À la demande » d'une recommandation absente (`RecoCard`) — ou l'état que l'extension en donne
/// (« Demandé ») : `absolute left-2 top-2 max-w-full rounded-chip bg-[rgba(11,11,12,0.72)] px-2
/// py-1 text-[10px] font-semibold uppercase leading-tight text-on-media-primary`, sur deux lignes
/// plutôt que tronquée.
pub fn on_demand_badge(s: Scale, label: String) -> Div {
    div()
        .absolute()
        .left(s.px(8.0))
        .top(s.px(8.0))
        .right(s.px(8.0))
        .flex()
        .child(
            div()
                .max_w_full()
                .px(s.px(8.0))
                .py(s.px(4.0))
                .rounded(theme::RADIUS_SM)
                .bg(theme::hex_alpha(0x0B0B0C, 0.72))
                .text_size(s.px(10.0))
                .line_height(s.px(12.5))
                .font_weight(theme::WEIGHT_SEMIBOLD)
                .text_color(theme::palette().on_media_primary)
                .child(label.to_uppercase()),
        )
}
