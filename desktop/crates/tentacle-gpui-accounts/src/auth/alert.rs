//! `AuthAlert.tsx` : un message d'état dans la carte — icône + texte, jamais la couleur seule.
//! `rounded-tile px-3.5 py-3 text-[13px] leading-relaxed`, l'icône de 17 décalée d'un point.
use gpui::{AnyElement, IntoElement, ParentElement, Styled, div, px};
use tentacle_gpui_kit::theme;
use tentacle_gpui_kit::{Icon, bench, icon};

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum AlertTone {
    Error,
    Success,
    Info,
}

/// L'alerte ; `body` : son contenu (une phrase, ou un titre et sa phrase).
pub fn auth_alert(tone: AlertTone, body: impl IntoElement) -> gpui::Div {
    let p = theme::palette();
    let (glyph, bg, ink) = match tone {
        AlertTone::Error => (Icon::WarningCircle, p.status_error_bg, p.status_error_fg),
        AlertTone::Success => (Icon::CheckCircle, p.status_success_bg, p.status_success_fg),
        AlertTone::Info => (Icon::Info, p.surface_2, p.text_secondary),
    };
    let probe: Option<AnyElement> = bench::probe(match tone {
        AlertTone::Error => "auth.alert.error",
        AlertTone::Success => "auth.alert.success",
        AlertTone::Info => "auth.alert.info",
    });
    div()
        .relative()
        .children(probe)
        .flex()
        .items_start()
        .gap(px(10.0))
        .rounded(theme::RADIUS_XL)
        .px(px(14.0))
        .py(px(12.0))
        .bg(bg)
        .text_color(ink)
        .text_size(px(13.0))
        // `leading-relaxed` : 1,625.
        .line_height(px(21.125))
        .child(div().mt(px(1.0)).child(icon(glyph, px(17.0), ink)))
        .child(div().flex_1().min_w_0().child(body))
}
