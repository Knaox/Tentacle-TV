//! « Qui peut joindre Tentacle ? » (`ExposureModes`), en tête de « En savoir plus » : privé ou public,
//! deux cartes, le réglage en cours dit EN TOUTES LETTRES (« Réglage actuel »), jamais par la seule
//! couleur. Public dès qu'un lien public est réglé. L'adresse publique de la box se dit si le
//! serveur l'a vue (dernier test d'ouverture), sinon en mots. Pas encore : les deux petits schémas
//! de CEF (des SVG à texte : à composer en éléments).
use gpui::{Div, FontWeight, ParentElement, Styled, div, prelude::FluentBuilder, px};
use serde_json::Value;
use tentacle_gpui_kit::t;
use tentacle_gpui_kit::theme::{self, TextScaleExt};

use crate::kit::{self, Tone};

/// Public : un lien public est réglé (`state.publicUrl`).
pub(super) fn is_public(state: &Value) -> bool {
    state
        .get("publicUrl")
        .and_then(Value::as_str)
        .is_some_and(|url| !url.trim().is_empty())
}

/// L'adresse publique vue par le serveur (dernier test d'ouverture), s'il la connaît.
fn public_ip(state: &Value) -> Option<String> {
    ["/lastCheck/publicIp", "/lastCheck/ip", "/publicIp"]
        .iter()
        .find_map(|pointer| state.pointer(pointer).and_then(Value::as_str))
        .filter(|ip| !ip.is_empty())
        .map(str::to_owned)
}

pub(super) fn modes(state: &Value) -> Div {
    let p = theme::palette();
    let current_public = is_public(state);
    let ip = public_ip(state);
    let card = |public: bool| {
        let active = public == current_public;
        let (title, body) = if public {
            (
                t!("remoteAccess:modePublicTitle"),
                match &ip {
                    Some(ip) => t!("remoteAccess:modePublicBody", ip = ip.clone()),
                    None => t!("remoteAccess:modePublicBodyUnknown"),
                },
            )
        } else {
            (t!("remoteAccess:modePrivateTitle"), t!("remoteAccess:modePrivateBody"))
        };
        tentacle_gpui_kit::components::panel()
            .flex_1()
            .min_w_0()
            .p(px(16.0))
            .when(active, |card| card.bg(p.accent_soft).border_2().border_color(p.accent))
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .gap(px(8.0))
                    .child(
                        div()
                            .text_size(px(14.0))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(p.text_primary)
                            .child(title),
                    )
                    .when(active, |row| {
                        row.child(kit::pill(Tone::Brand, t!("remoteAccess:modeCurrent"), true))
                    }),
            )
            .child(
                div()
                    .mt(px(4.0))
                    .text_size(px(14.0))
                    .line_height(px(22.75))
                    .text_color(p.text_secondary)
                    .child(body),
            )
    };
    div()
        .flex()
        .flex_col()
        .gap(px(12.0))
        .child(
            div()
                .text_scale(theme::HEADING_3)
                .text_color(p.text_primary)
                .child(t!("remoteAccess:modesTitle")),
        )
        .child(div().flex().gap(px(12.0)).child(card(false)).child(card(true)))
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::is_public;

    #[test]
    fn a_public_link_makes_the_server_public() {
        assert!(is_public(&json!({ "publicUrl": "https://tentacle.example.com" })));
        assert!(!is_public(&json!({ "publicUrl": " " })));
        assert!(!is_public(&json!({})));
    }
}
