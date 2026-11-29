//! « Les ports de la box » (`PortsStep`), dans « En savoir plus » : les redirections à créer — avec
//! un mandataire, 443 et 80 vers lui ; sans, le port de Tentacle ET celui de Jellyfin (facultatif
//! tant que la lecture directe hors de la maison est coupée). La règle est au moteur (`plan_ports`) ;
//! la cible est l'adresse locale réglée, si c'est une adresse du réseau de la maison.
//! Pas encore : le champ de l'adresse locale (`LanAddressField`) et le guide de la box.
use gpui::{Div, FontWeight, ParentElement, Styled, div, prelude::FluentBuilder, px};
use serde_json::Value;
use tentacle_client::{PortPlanInput, PortRule, is_private_ipv4, plan_ports};
use tentacle_gpui_kit::t;
use tentacle_gpui_kit::theme::{self, TextScaleExt};

/// L'adresse IPv4 du serveur sur le réseau de la maison, tirée de l'adresse locale réglée (`lanAddressOf`).
pub(super) fn lan_address_of(local_url: &str) -> Option<String> {
    let rest = local_url.trim().split_once("://").map(|(_, rest)| rest)?;
    let host = rest.split(['/', '?', '#']).next()?.split(':').next()?;
    is_private_ipv4(host).then(|| host.to_owned())
}

fn rules_of(state: &Value) -> Vec<PortRule> {
    let port = |pointer: &str| {
        state
            .pointer(pointer)
            .and_then(Value::as_u64)
            .and_then(|n| u32::try_from(n).ok())
    };
    plan_ports(&PortPlanInput {
        proxy: state
            .pointer("/settings/proxy")
            .and_then(Value::as_str)
            .unwrap_or("none")
            .to_owned(),
        host_port: port("/hostPort").unwrap_or(3000),
        jellyfin_host_port: port("/jellyfinHostPort"),
        direct_play_public: state.get("jellyfinPublicUrl").is_some_and(|url| !url.is_null()),
    })
}

pub(super) fn ports(state: &Value) -> Div {
    let p = theme::palette();
    let target = state
        .pointer("/settings/localUrl")
        .and_then(Value::as_str)
        .and_then(lan_address_of)
        .unwrap_or_else(|| t!("remoteAccess:targetUnknown"));
    let cell = |text: String, width: f32, mono: bool| {
        div()
            .w(px(width))
            .flex_shrink_0()
            .px(px(12.0))
            .when(mono, |cell| cell.font_family(theme::FONT_MONO))
            .child(text)
    };
    let header = div()
        .flex()
        .py(px(8.0))
        .bg(p.surface_3)
        .text_size(px(12.0))
        .font_weight(FontWeight::MEDIUM)
        .text_color(p.text_tertiary)
        .child(cell(t!("remoteAccess:colExternal"), 110.0, false))
        .child(cell(t!("remoteAccess:colInternal"), 110.0, false))
        .child(cell(t!("remoteAccess:colProtocol"), 90.0, false))
        .child(cell(t!("remoteAccess:colTarget"), 150.0, false))
        .child(div().flex_1().px(px(12.0)).child(t!("remoteAccess:colPurpose")));
    let rows = rules_of(state).into_iter().map(|rule| {
        div()
            .flex()
            .items_start()
            .py(px(10.0))
            .border_t_1()
            .border_color(p.border_subtle)
            .text_size(px(14.0))
            .text_color(p.text_primary)
            .child(cell(rule.external.to_string(), 110.0, true))
            .child(cell(rule.internal.to_string(), 110.0, true))
            .child(cell(rule.protocol.to_owned(), 90.0, false))
            .child(cell(target.clone(), 150.0, true))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .px(px(12.0))
                    .text_color(p.text_secondary)
                    .child(t!(&format!("remoteAccess:purpose_{}", rule.purpose)))
                    .when(rule.optional == Some(true), |cell| {
                        cell.child(
                            div()
                                .mt(px(2.0))
                                .text_size(px(12.0))
                                .text_color(p.text_tertiary)
                                .child(t!("remoteAccess:portOptional")),
                        )
                    }),
            )
    });
    tentacle_gpui_kit::components::panel()
        .p(px(20.0))
        .flex()
        .flex_col()
        .gap(px(12.0))
        .child(
            div()
                .text_scale(theme::HEADING_3)
                .text_color(p.text_primary)
                .child(t!("remoteAccess:portsSectionTitle")),
        )
        .child(
            div()
                .text_size(px(14.0))
                .line_height(px(22.75))
                .text_color(p.text_secondary)
                .child(t!("remoteAccess:portsSectionDescription")),
        )
        .child(
            div()
                .text_size(px(14.0))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(p.text_primary)
                .child(t!("remoteAccess:portsTitle")),
        )
        .child(
            div()
                .text_size(px(14.0))
                .line_height(px(22.75))
                .text_color(p.text_tertiary)
                .child(t!("remoteAccess:portsIntro")),
        )
        .child(
            div()
                .rounded(theme::RADIUS_LG)
                .overflow_hidden()
                .bg(p.surface_2)
                .child(header)
                .children(rows),
        )
}

#[cfg(test)]
mod tests {
    use super::lan_address_of;

    #[test]
    fn the_box_target_is_a_home_address_only() {
        assert_eq!(
            lan_address_of("http://192.168.1.20:3000"),
            Some("192.168.1.20".to_owned())
        );
        assert_eq!(lan_address_of("http://tentacle.local:3000"), None);
        assert_eq!(lan_address_of("https://8.8.8.8"), None);
        assert_eq!(lan_address_of("192.168.1.20"), None);
    }
}
