//! Les téléviseurs et appareils jumelés au compte, et leur révocation (`UserDevicesSection.tsx`).
//! Révoquer déconnecte l'appareil sur-le-champ (le serveur coupe aussi sa connexion ouverte) : la
//! confirmation le dit avant, pas après.
use gpui::{App, AppContext, Context, Div, FontWeight, ParentElement, SharedString, Styled, div, prelude::*, px};
use tentacle_client::{AdminAnswer, AdminCallMethod, AdminIntent, AdminUserDeviceLine};
use tentacle_gpui_kit::components::{Button, ButtonSize, ButtonVariant, modal, toast};
use tentacle_gpui_kit::{Icon, engine, icon, t, theme};

use super::UserSheet;
use super::parts::{section, sheet_list};

/// « Vu il y a 3 jours · Jumelé le 16 nov. 2026 » — chaque moitié seulement si elle est connue.
fn seen_line(device: &AdminUserDeviceLine) -> String {
    let seen = device
        .seen
        .as_ref()
        .map(|time| t!("admin:userDeviceSeen", time = time.clone()));
    let paired = device
        .paired_on
        .as_ref()
        .map(|date| t!("admin:pairedOn", date = date.clone()));
    [seen, paired].into_iter().flatten().collect::<Vec<_>>().join(" · ")
}

impl UserSheet {
    pub(super) fn devices_section(&self, cx: &mut Context<Self>) -> Div {
        let p = theme::palette();
        let quiet = |key: &str| div().text_size(px(14.0)).text_color(p.text_tertiary).child(t!(key));
        let body = match &self.devices {
            None => quiet("admin:userDevicesError"),
            Some(devices) if devices.is_empty() => quiet("admin:userNoDevices"),
            Some(devices) => devices.iter().enumerate().fold(sheet_list(), |list, (index, device)| {
                let target = device.clone();
                list.child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(12.0))
                        .px(px(16.0))
                        .py(px(12.0))
                        .when(index > 0, |line| line.border_t_1().border_color(p.border_subtle))
                        .child(icon(Icon::Devices, px(16.0), p.text_tertiary))
                        .child(
                            div()
                                .min_w_0()
                                .flex_1()
                                .child(
                                    div()
                                        .truncate()
                                        .text_size(px(14.0))
                                        .font_weight(FontWeight::MEDIUM)
                                        .text_color(p.text_primary)
                                        .child(device.name.clone()),
                                )
                                .child(
                                    div()
                                        .truncate()
                                        .text_size(px(12.0))
                                        .text_color(p.text_tertiary)
                                        .child(seen_line(device)),
                                ),
                        )
                        .child(
                            div().flex_none().child(
                                Button::new(
                                    SharedString::from(format!("user-device-revoke-{index}")),
                                    t!("admin:revoke"),
                                )
                                .variant(ButtonVariant::Danger)
                                .size(ButtonSize::Small)
                                .on_click(cx.listener(move |sheet, _, _, cx| sheet.confirm_revoke(target.clone(), cx))),
                            ),
                        ),
                )
            }),
        };
        section(t!("admin:pairedDevices"), false).child(body)
    }

    fn confirm_revoke(&mut self, device: AdminUserDeviceLine, cx: &mut Context<Self>) {
        let weak = cx.entity().downgrade();
        modal::open(cx, 400.0, move |_, cx| {
            let id = device.id.clone();
            let weak = weak.clone();
            cx.new(|_| crate::confirm::Confirm {
                title: t!("admin:userRevokeTitle", device = device.name.clone()),
                body: t!("admin:userRevokeMessage"),
                confirm: t!("admin:revoke"),
                on_confirm: Box::new(move |cx: &mut App| {
                    let id = id.clone();
                    let _ = weak.update(cx, |sheet, cx| sheet.revoke(id, cx));
                }),
            })
            .into()
        });
    }

    /// `DELETE /api/pair/devices/:id` ; révoqué, l'appareil sort de la fiche.
    fn revoke(&mut self, id: String, cx: &mut Context<Self>) {
        let safe: String = id
            .chars()
            .filter(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_'))
            .collect();
        let intent = AdminIntent::Call {
            method: AdminCallMethod::Delete,
            path: format!("/api/pair/devices/{safe}"),
            body: None,
        };
        let client = engine::client(cx);
        cx.spawn(async move |sheet, cx| {
            let answer = client.ask(intent).await;
            let _ = sheet.update(cx, |sheet, cx| match answer {
                Ok(AdminAnswer::Call(_)) => {
                    if let Some(devices) = sheet.devices.as_mut() {
                        devices.retain(|device| device.id != id);
                    }
                    toast::show(cx, t!("admin:userDeviceRevoked"));
                    cx.notify();
                }
                _ => toast::failed(cx, t!("admin:userDeviceRevokeError")),
            });
        })
        .detach();
    }
}
