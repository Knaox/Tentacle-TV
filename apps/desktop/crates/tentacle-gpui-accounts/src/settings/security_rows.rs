//! Compte et sécurité › « Appareils jumelés » (`MyDevicesSection.tsx`, intégré) : un encart
//! `--surface-2`, une ligne par appareil (la TV de 17, son nom, « Dernière activité : … »), ou
//! « Aucun appareil jumelé. ». La révocation attend la boîte de confirmation du kit. À droite,
//! « Jumeler un appareil » mène à `/pair-device` (`SettingsSecurity.tsx`, `SETTING_BUTTON`).
use gpui::{AnyElement, IntoElement, ParentElement, Styled, div, prelude::*, px};
use tentacle_client::PairedDevice;
use tentacle_gpui_kit::engine::Loadable;
use tentacle_gpui_kit::{Icon, icon, route, t, theme};

use super::page::SettingsPage;

/// `toLocaleDateString()` : la date de l'appareil, jour/mois/année.
pub(crate) fn local_date(ms: i64) -> String {
    let days = ms.div_euclid(86_400_000);
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = yoe + era * 400 + i64::from(month <= 2);
    format!("{day:02}/{month:02}/{year}")
}

/// Ce qui se relit une fois l'appareil révoqué (la liste de la page qui le montrait).
pub(crate) type AfterRevoke = std::rc::Rc<dyn Fn(&mut gpui::App)>;

/// Une ligne d'appareil (`SettingsRow` : la TV de 17, le nom, « Dernière activité », « Révoquer »).
pub(crate) fn device_row(device: &PairedDevice, first: bool, after: AfterRevoke) -> gpui::Div {
    let p = theme::palette();
    div()
        .flex()
        .items_center()
        .gap(px(12.0))
        .px(px(16.0))
        .py(px(14.0))
        .when(!first, |row| row.border_t_1().border_color(p.border_subtle))
        .child(icon(Icon::Television, px(17.0), p.text_tertiary))
        .child(
            div()
                .min_w_0()
                .flex_1()
                .child(
                    div()
                        .truncate()
                        .text_size(px(14.0))
                        .font_weight(theme::WEIGHT_MEDIUM)
                        .text_color(p.text_primary)
                        .child(device.name.clone()),
                )
                .children(device.last_seen_ms.map(|ms| {
                    div()
                        .mt(px(2.0))
                        .text_size(px(12.0))
                        .text_color(p.text_tertiary)
                        .child(t!("pairing:lastActive", date = local_date(ms)))
                })),
        )
        .child(revoke(device, after))
}

/// « Révoquer » (`btn btn-danger btn-sm`), confirmé : l'appareil devra être jumelé de nouveau — aussi
/// sur « Jumeler votre TV » (`MyDevicesSection` : la même boîte, `ConfirmDialog`).
fn revoke(device: &PairedDevice, after: AfterRevoke) -> impl IntoElement {
    use tentacle_client::{AccountActionIntent, AccountsIntent};
    use tentacle_gpui_kit::components::{Button, ButtonSize, ButtonVariant, ConfirmSpec, confirm_dialog, modal};
    let id = device.id.clone();
    Button::new(
        gpui::SharedString::from(format!("device-revoke-{id}")),
        t!("pairing:revoke"),
    )
    .variant(ButtonVariant::Danger)
    .size(ButtonSize::Small)
    .on_click(move |_, _, cx| {
        let (id, after) = (id.clone(), after.clone());
        let spec = ConfirmSpec {
            title: t!("pairing:revoke").into(),
            message: t!("pairing:revokeConfirm").into(),
            confirm: t!("pairing:revoke").into(),
            cancel: t!("common:cancel").into(),
            danger: true,
        };
        confirm_dialog(cx, spec, move |dialog, _, cx| {
            dialog.update(cx, |dialog, cx| dialog.set_pending(true, cx)).ok();
            let (client, id, after) = (tentacle_gpui_kit::engine::client(cx), id.clone(), after.clone());
            cx.spawn(async move |cx| {
                let _ = client
                    .ask(AccountsIntent::Action(AccountActionIntent::RevokeDevice { id }))
                    .await;
                cx.update(|cx| {
                    modal::close(cx);
                    after(cx);
                });
            })
            .detach();
        });
    })
}

impl SettingsPage {
    /// « Jumeler un appareil » (`<Link to="/pair-device" className={SETTING_BUTTON}>`).
    /// « Connexion rapide » quand le serveur l'offre : le moteur nomme l'entrée (H-8).
    pub(super) fn pair_device_button(&self, cx: &gpui::App) -> AnyElement {
        use tentacle_gpui_kit::components::{Button, ButtonSize, ButtonVariant};
        let label = t!(tentacle_gpui_kit::i18n::pair_entry_key("pairing:pairDevice", cx));
        Button::new("settings.pairDevice", label)
            .variant(ButtonVariant::Soft)
            .size(ButtonSize::Small)
            .on_click(|_, _, cx| route::navigate(crate::pair::PATH, cx))
            .into_any_element()
    }

    pub(super) fn reload_devices(&mut self, cx: &mut gpui::Context<Self>) {
        self.docs
            .devices
            .reload(cx, |page| &mut page.docs.devices, super::docs::read_devices);
    }

    /// La liste des appareils jumelés ; rien tant qu'elle n'est pas lue.
    pub(super) fn paired_devices(&self, cx: &mut gpui::Context<Self>) -> Option<AnyElement> {
        let page = cx.entity().downgrade();
        let after: AfterRevoke = std::rc::Rc::new(move |cx: &mut gpui::App| {
            page.update(cx, |page, cx| page.reload_devices(cx)).ok();
        });
        let p = theme::palette();
        let note = |text: String, ink| {
            div()
                .px(px(16.0))
                .py(px(14.0))
                .text_size(px(13.0))
                .text_color(ink)
                .child(text)
        };
        let body = match self.docs.devices.state() {
            Loadable::Loading => return None,
            Loadable::Failed(_) => note(t!("pairing:devicesLoadError"), p.status_error_fg).into_any_element(),
            Loadable::Ready(devices) if devices.is_empty() => {
                note(t!("pairing:noPairedDevices"), p.text_tertiary).into_any_element()
            }
            Loadable::Ready(devices) => div()
                .children(
                    devices
                        .iter()
                        .enumerate()
                        .map(|(index, device)| device_row(device, index == 0, after.clone())),
                )
                .into_any_element(),
        };
        Some(
            div()
                .overflow_hidden()
                .rounded(theme::RADIUS_XL)
                .bg(p.surface_2)
                .child(body)
                .into_any_element(),
        )
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn a_day_reads_as_the_device_writes_it() {
        assert_eq!(super::local_date(1_794_787_200_000), "16/11/2026");
    }
}
