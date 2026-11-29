//! Le RENDU de « Jumeler votre TV » (`PairDevice.tsx`, capture `comptes/jumelage`) : colonne de 896
//! (`max-w-4xl`, `px-12 pt-6`), l'en-tête (Retour, 30 / 650, la phrase 14), le panneau (`ui-panel`
//! p-8 : les cases de 56 × 64 à 12 d'écart, police à chasse fixe 24 / 700 ; l'erreur ; « Jumeler
//! la TV » `btn btn-solid`), la note (12, quaternaire), puis « Appareils jumelés ».
use gpui::{Context, Div, IntoElement, ParentElement, Render, Styled, Window, div, prelude::*, px};
use tentacle_gpui_kit::components::{Button, ButtonVariant, back_button};
use tentacle_gpui_kit::engine::Loadable;
use tentacle_gpui_kit::theme::{self, TextScale};
use tentacle_gpui_kit::{Icon, icon, route, t};

use super::{PairPage, Status};
use crate::text::tracked_line;

/// `text-[1.875rem] font-[650] leading-[1.15] tracking-[-0.02em]`.
const TITLE: TextScale = TextScale {
    size: px(30.0),
    line_height: px(34.5),
    weight: Some(theme::WEIGHT_650),
    display: true,
    tracking_em: -0.02,
};

/// `ui-panel` : la surface 1 aux coins de 20, liseré du haut (le kit).
fn panel() -> Div {
    tentacle_gpui_kit::components::panel()
}

impl PairPage {
    fn boxes(&self) -> Div {
        let p = theme::palette();
        let error = matches!(self.status, Status::Error(_));
        let cells = (0..self.length()).map(|index| {
            let character = self.code.chars().nth(index);
            let (fill, ring) = match (error, character.is_some()) {
                (true, _) => (p.status_error_bg, p.status_error_fg),
                (false, true) => (p.surface_3, p.border_strong),
                (false, false) => (p.surface_2, p.border_subtle),
            };
            div()
                .w(px(56.0))
                .h(px(64.0))
                .flex()
                .items_center()
                .justify_center()
                .rounded(theme::RADIUS_LG)
                .bg(fill)
                .border_1()
                .border_color(ring)
                .when(self.status == Status::Pairing, |cell| cell.opacity(0.5))
                .font_family(theme::FONT_MONO)
                .text_size(px(24.0))
                .font_weight(theme::WEIGHT_BOLD)
                .text_color(p.text_primary)
                .child(character.map(String::from).unwrap_or_default())
        });
        div().flex().justify_center().gap(px(12.0)).children(cells)
    }

    fn code_panel(&self, cx: &mut Context<Self>) -> Div {
        let p = theme::palette();
        if let Status::Success(said) = &self.status {
            return panel().p(px(32.0)).child(
                div()
                    .py(px(16.0))
                    .flex()
                    .flex_col()
                    .items_center()
                    .gap(px(12.0))
                    .child(icon(Icon::CheckCircleFill, px(48.0), p.status_success_fg))
                    .child(
                        div()
                            .text_size(px(18.0))
                            .font_weight(theme::WEIGHT_SEMIBOLD)
                            .text_color(p.status_success_fg)
                            .child(said.clone()),
                    ),
            );
        }
        let error = match &self.status {
            Status::Error(said) => Some(
                div()
                    .mt(px(16.0))
                    .text_center()
                    .text_size(px(14.0))
                    .text_color(p.status_error_fg)
                    .child(said.clone()),
            ),
            _ => None,
        };
        let button = if matches!(self.status, Status::Error(_)) {
            Button::new("pair.retry", t!("common:retry"))
                .variant(ButtonVariant::Solid)
                .on_click(cx.listener(|page, _, _, cx| page.reset(cx)))
        } else {
            let entry = super::entry(cx);
            let label = match (self.status == Status::Pairing, entry) {
                (true, Some(entry)) => t!(entry.busy_key),
                (false, Some(entry)) => t!(entry.submit_key),
                (true, None) => t!("pairing:pairing"),
                (false, None) => t!("pairing:pairTV"),
            };
            Button::new("pair.submit", label)
                .variant(ButtonVariant::Solid)
                .disabled(self.code.len() != self.length() || self.status != Status::Idle)
                .on_click(cx.listener(|page, _, _, cx| page.submit(cx)))
        };
        panel()
            .p(px(32.0))
            .child(self.boxes())
            .children(error)
            .child(div().mt(px(24.0)).flex().justify_center().child(button))
    }

    /// « Appareils jumelés » : MES appareils (`MyDevicesSection`), révocables.
    fn devices_section(&self, cx: &mut Context<Self>) -> Option<Div> {
        let p = theme::palette();
        // « Révoquer » confirmé (la boîte des réglages), puis la liste se relit.
        let page = cx.entity().downgrade();
        let after: crate::settings::AfterRevoke = std::rc::Rc::new(move |cx: &mut gpui::App| {
            page.update(cx, |page, cx| page.reload_devices(cx)).ok();
        });
        let body: Div = match self.devices.state() {
            Loadable::Ready(devices) if devices.is_empty() => div()
                .px(px(16.0))
                .py(px(14.0))
                .text_size(px(13.0))
                .text_color(p.text_tertiary)
                .child(t!("pairing:noPairedDevices")),
            Loadable::Ready(devices) => div().children(
                devices
                    .iter()
                    .enumerate()
                    .map(|(index, device)| crate::settings::device_row(device, index == 0, after.clone())),
            ),
            Loadable::Failed(_) => div()
                .px(px(16.0))
                .py(px(14.0))
                .text_size(px(13.0))
                .text_color(p.status_error_fg)
                .child(t!("pairing:devicesLoadError")),
            _ => return None,
        };
        Some(
            div()
                .mt(px(40.0))
                .child(
                    div()
                        .mb(px(8.0))
                        .px(px(4.0))
                        .text_size(px(11.0))
                        .font_weight(theme::WEIGHT_SEMIBOLD)
                        .text_color(p.text_tertiary)
                        .child(t!("pairing:pairedDevices").to_uppercase()),
                )
                // `MyDevicesSection` : `overflow-hidden rounded-tile bg-surface-2`.
                .child(
                    div()
                        .overflow_hidden()
                        .rounded(theme::RADIUS_XL)
                        .bg(p.surface_2)
                        .text_color(p.text_secondary)
                        .child(body),
                ),
        )
    }
}

impl Render for PairPage {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let p = theme::palette();
        let back = back_button("pair.back", false).on_click(|_, _, cx| {
            if !route::back(cx) {
                route::replace("/", cx);
            }
        });
        // Les mots de l'entrée viennent du moteur : « Jumeler votre TV », ou en direct la
        // « Connexion rapide » de Jellyfin, qui connecte n'importe quel appareil (F-19).
        let entry = super::entry(cx);
        let rapid = self.rapid.clone();
        let title = if rapid.is_some() {
            t!("quickConnect:title")
        } else {
            t!(entry.map_or("pairing:pairYourTV", |entry| entry.title_key))
        };
        let lead = entry
            .and_then(|entry| entry.lead_key)
            .filter(|_| rapid.is_none())
            .map(|key| t!(key));
        let subtitle = if rapid.is_some() {
            t!("quickConnect:approveIntro")
        } else {
            t!(entry.map_or("pairing:enterTVCode", |entry| entry.hint_key))
        };
        let expire = t!(entry.map_or("pairing:codeExpireNote", |entry| entry.expire_key));
        let header = div()
            .mb(px(28.0))
            .flex()
            .items_start()
            .gap(px(12.0))
            .child(div().ml(px(-4.0)).flex_none().child(back))
            .child(
                div()
                    .min_w_0()
                    .pt(px(2.0))
                    .child(tracked_line(title, TITLE, p.text_primary, window))
                    .children(lead.map(|lead| {
                        div()
                            .mt(px(6.0))
                            .text_size(px(14.0))
                            .line_height(px(22.75))
                            .text_color(p.text_primary)
                            .child(lead)
                    }))
                    .child(
                        div()
                            .mt(px(6.0))
                            .text_size(px(14.0))
                            .line_height(px(22.75))
                            .text_color(p.text_secondary)
                            .child(subtitle),
                    ),
            );
        // Avec un serveur : rien à jumeler tant que l'adresse n'est pas sue, ni sans adresse joignable.
        let locked = !self.direct && matches!(self.address.state(), Loadable::Ready(None));
        let waiting = !self.direct && matches!(self.address.state(), Loadable::Loading);
        let main = if let Some(rapid) = rapid {
            div().child(rapid)
        } else if locked {
            panel()
                .p(px(24.0))
                .text_size(px(14.0))
                .text_color(p.text_secondary)
                .child(t!("pairing:pairingUnavailable"))
        } else if waiting {
            panel().p(px(40.0))
        } else {
            div()
                .children(self.rapid_off.then(|| {
                    div()
                        .mb(px(16.0))
                        .text_size(px(14.0))
                        .text_color(p.text_tertiary)
                        .child(t!("quickConnect:refusals.rapid_disabled"))
                }))
                .child(self.code_panel(cx))
                .child(
                    div()
                        .mt(px(24.0))
                        .text_center()
                        .text_size(px(12.0))
                        .text_color(p.text_quaternary)
                        .child(expire),
                )
        };
        // Un ADMINISTRATEUR : tous les appareils et le code de provisionnement (`PairedDevicesSection`,
        // `ProvisioningCodeSection`) ; les autres : MES appareils.
        let devices = if self.admin {
            Some(
                div()
                    .mt(px(40.0))
                    .children(self.admin_devices(cx))
                    .children(self.provisioning.clone()),
            )
        } else {
            self.devices_section(cx)
        };
        div()
            .id("pair-page")
            .size_full()
            .overflow_y_scroll()
            .track_scroll(&tentacle_gpui_kit::page::scroll(cx))
            .track_focus(&self.focus)
            .on_key_down(cx.listener(|page, event, _, cx| page.key_down(event, cx)))
            .child(
                div()
                    .w_full()
                    .max_w(px(896.0 + 96.0))
                    .mx_auto()
                    .px(px(48.0))
                    .pt(theme::TOPNAV_HEIGHT + px(24.0))
                    .pb(px(48.0))
                    .child(header)
                    .child(main)
                    .children(devices),
            )
    }
}
