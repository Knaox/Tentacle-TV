//! Le RENDU de « Jumeler votre TV » (`32-jumeler`) : le titre et sa phrase, le code en grandes cases
//! (`cells`), « Jumeler » et la durée du code ; dessous, les appareils jumelés. Avec un serveur qui
//! l'offre, la « Connexion rapide » prend la place du code (`rapid_view`), au même habit.
use gpui::{Context, Div, IntoElement, ParentElement, Pixels, Render, Styled, Window, div, prelude::*, px};
use tentacle_gpui_kit::components::{Button, ButtonSize, ButtonVariant, TitleSize, panel, title};
use tentacle_gpui_kit::engine::Loadable;
use tentacle_gpui_kit::{Icon, icon, page, t, theme};

use super::cells::{Mood, cells};
use super::{PairPage, Status};

/// `.narrow { max-width: 1180px }`, marges comprises.
const NARROW: f32 = 1180.0;

/// La place du contenu dans la page.
pub(super) fn room(window: &Window) -> Pixels {
    (page::width(window) - page::PAD_LEFT - page::PAD_RIGHT).min(px(NARROW))
}

/// La phrase à côté d'un geste (`.s`).
pub(super) fn beside(text: String) -> Div {
    div()
        .flex_1()
        .min_w(px(220.0))
        .text_size(px(15.0))
        .line_height(px(22.0))
        .text_color(theme::palette().text_tertiary)
        .child(text)
}

impl PairPage {
    fn code_entry(&self, expire: String, window: &Window, cx: &mut Context<Self>) -> Div {
        let p = theme::palette();
        if let Status::Success(said) = &self.status {
            return div()
                .flex()
                .items_center()
                .gap(px(16.0))
                .child(icon(Icon::CheckCircleFill, px(44.0), p.status_success_fg))
                .child(
                    title(said.clone(), TitleSize::D2)
                        .max_width(room(window) - px(60.0))
                        .lines(2),
                );
        }
        let mood = match self.status {
            Status::Error(_) => Mood::Wrong,
            Status::Pairing => Mood::Busy,
            _ => Mood::Typing,
        };
        let error = match &self.status {
            Status::Error(said) => Some(
                div()
                    .text_size(px(16.0))
                    .line_height(px(24.0))
                    .text_color(p.status_error_fg)
                    .child(said.clone()),
            ),
            _ => None,
        };
        let button = if matches!(self.status, Status::Error(_)) {
            Button::new("pair.retry", t!("common:retry")).on_click(cx.listener(|page, _, _, cx| page.reset(cx)))
        } else {
            let label = match (self.status == Status::Pairing, super::entry(cx)) {
                (true, Some(entry)) => t!(entry.busy_key),
                (false, Some(entry)) => t!(entry.submit_key),
                (true, None) => t!("pairing:pairing"),
                (false, None) => t!("pairing:pairTV"),
            };
            Button::new("pair.submit", label)
                .disabled(self.code.len() != self.length() || self.status != Status::Idle)
                .on_click(cx.listener(|page, _, _, cx| page.submit(cx)))
        };
        div()
            .flex()
            .flex_col()
            .gap(px(26.0))
            .child(cells(
                &self.code,
                self.length(),
                mood,
                room(window),
                window.viewport_size().width,
            ))
            .children(error)
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .gap(px(14.0))
                    .child(button.variant(ButtonVariant::Solid).size(ButtonSize::Large))
                    .child(beside(expire)),
            )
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
                .text_size(px(14.0))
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
                .text_size(px(14.0))
                .text_color(p.status_error_fg)
                .child(t!("pairing:devicesLoadError")),
            _ => return None,
        };
        Some(
            div()
                .mt(px(48.0))
                .child(title(t!("pairing:pairedDevices"), TitleSize::D3))
                .child(
                    panel()
                        .mt(px(14.0))
                        .px(px(6.0))
                        .overflow_hidden()
                        .text_color(p.text_secondary)
                        .child(body),
                ),
        )
    }
}

impl Render for PairPage {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let p = theme::palette();
        // Les mots de l'entrée viennent du moteur : « Jumeler votre TV », ou en direct la
        // « Connexion rapide » de Jellyfin, qui connecte n'importe quel appareil (F-19).
        let entry = super::entry(cx);
        let rapid = self.rapid.clone();
        let heading = if rapid.is_some() {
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
        let width = room(window);
        let header = div()
            .mb(px(40.0))
            .flex()
            .flex_col()
            .gap(px(12.0))
            .text_size(px(16.0))
            .line_height(px(24.0))
            .text_color(p.text_secondary)
            .child(title(heading, TitleSize::D1).max_width(width).color(p.text_primary))
            .children(lead.map(|lead| div().max_w(px(760.0)).text_color(p.text_primary).child(lead)))
            .child(div().max_w(px(760.0)).child(subtitle));
        // Avec un serveur : rien à jumeler tant que l'adresse n'est pas sue, ni sans adresse joignable.
        let locked = !self.direct && matches!(self.address.state(), Loadable::Ready(None));
        let waiting = !self.direct && matches!(self.address.state(), Loadable::Loading);
        let main = if let Some(rapid) = rapid {
            div().child(rapid)
        } else if locked {
            panel()
                .p(px(22.0))
                .text_size(px(16.0))
                .line_height(px(24.0))
                .text_color(p.text_secondary)
                .child(t!("pairing:pairingUnavailable"))
        } else if waiting {
            div().h(px(240.0))
        } else {
            div()
                .children(self.rapid_off.then(|| {
                    div()
                        .mb(px(18.0))
                        .text_size(px(15.0))
                        .line_height(px(22.0))
                        .text_color(p.text_tertiary)
                        .child(t!("quickConnect:refusals.rapid_disabled"))
                }))
                .child(self.code_entry(expire, window, cx))
        };
        // Un ADMINISTRATEUR : tous les appareils et le code de provisionnement ; les autres : MES
        // appareils.
        let devices = if self.admin {
            Some(
                div()
                    .mt(px(48.0))
                    .flex()
                    .flex_col()
                    .gap(px(14.0))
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
            .track_scroll(&page::scroll(cx))
            .track_focus(&self.focus)
            .on_key_down(cx.listener(|page, event, _, cx| page.key_down(event, cx)))
            .child(
                div()
                    .w(width + page::PAD_LEFT + page::PAD_RIGHT)
                    .pl(page::PAD_LEFT)
                    .pr(page::PAD_RIGHT)
                    .pt(page::TOP)
                    .pb(px(110.0))
                    .child(header)
                    .child(main)
                    .children(devices),
            )
    }
}
