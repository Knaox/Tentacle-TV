//! « Sur ce serveur » (`GuideStatus.tsx`, REC-14) : le diagnostic des bandes-annonces, en tête du
//! guide — mal réglé (ambre) : les causes, dans l'ordre où les traiter ; bien réglé (vert) : un
//! titre sans bande-annonce n'en a simplement pas. Diagnostic inconnu, serveur trop ancien ou sans
//! serveur : rien, le guide se tait plutôt que de deviner. L'encadré est celui de l'administration
//! (`AdminNotice` : fond du ton, icône de 16, `rounded-tile px-4 py-3 text-sm leading-relaxed`).
//!
//! La lecture et la mise en mots viennent du moteur (`discovery/trailers` › `trailerReadiness`).
//! L'heure de la mesure (« Mesuré à… », administrateur seul) n'est pas dite : le résumé du moteur
//! ne la porte pas.
use gpui::{Div, ParentElement, Styled, div, px};
use tentacle_client::{
    Client, DiscoveryAnswer, DiscoveryIntent, DiscoveryTrailersAnswer, DiscoveryTrailersIntent, TrailerReadinessSummary,
};
use tentacle_gpui_kit::engine::Refused;
use tentacle_gpui_kit::{Icon, icon, t, theme};

/// Le diagnostic du serveur, décrit ; `None` : rien à dire.
pub(super) async fn read(client: Client) -> Result<Option<TrailerReadinessSummary>, Refused> {
    let intent = DiscoveryIntent::Trailers(DiscoveryTrailersIntent::TrailerReadiness {});
    match client.ask(intent).await? {
        DiscoveryAnswer::Trailers(DiscoveryTrailersAnswer::TrailerReadiness(summary)) => Ok(summary),
        _ => Err(Refused::internal()),
    }
}

/// Une cause en mots (`t(reason.key, reason.values)` : la part des titres pour « few-trailers »).
fn reason_text(key: &str, values: Option<&serde_json::Value>) -> String {
    let key = format!("trailerHelp:{key}");
    match values.and_then(|values| values["percent"].as_f64()) {
        Some(percent) => t!(&key, percent = percent as i64),
        None => t!(&key),
    }
}

/// L'encadré (`mt-8`), ou rien.
pub(super) fn status(summary: &TrailerReadinessSummary) -> Div {
    let p = theme::palette();
    let ready = summary.state == "ready";
    let (fill, ink, glyph) = if ready {
        (p.status_success_bg, p.status_success_fg, Icon::CheckCircle)
    } else {
        (p.status_warning_bg, p.status_warning_fg, Icon::Warning)
    };
    let reasons = (!summary.reasons.is_empty()).then(|| {
        div()
            .mt(px(6.0))
            .pl(px(16.0))
            .flex()
            .flex_col()
            .gap(px(2.0))
            .children(summary.reasons.iter().map(|reason| {
                div().flex().gap(px(8.0)).child(div().flex_none().child("•")).child(
                    div()
                        .min_w_0()
                        .flex_1()
                        .child(reason_text(reason.key, reason.values.as_ref())),
                )
            }))
    });
    div()
        .mt(px(32.0))
        .flex()
        .items_start()
        .gap(px(12.0))
        .rounded(theme::RADIUS_XL)
        .bg(fill)
        .px(px(16.0))
        .py(px(12.0))
        .text_size(px(14.0))
        .line_height(px(22.75))
        .child(div().mt(px(3.0)).flex_none().child(icon(glyph, px(16.0), ink)))
        .child(
            div()
                .min_w_0()
                .flex_1()
                .child(
                    div()
                        .font_weight(theme::WEIGHT_SEMIBOLD)
                        .text_color(ink)
                        .child(t!("trailerHelp:statusTitle")),
                )
                .child(
                    div()
                        .mt(px(2.0))
                        .text_color(p.text_secondary)
                        .child(t!(&format!("trailerHelp:{}", summary.message_key)))
                        .children(reasons),
                ),
        )
}
