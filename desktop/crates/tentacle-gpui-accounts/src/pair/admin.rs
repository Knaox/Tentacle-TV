//! Un ADMINISTRATEUR sur « Jumeler votre TV » : TOUS les appareils jumelés du serveur
//! (`PairedDevicesSection.tsx`) — une carte `ui-panel p-6`, repliée par défaut (« Appareils
//! jumelés » 18 / 600, le compte en pastille, le chevron), une tuile par appareil (son nom, le
//! compte, « Dernière activité », « Jumelé le »), « Révoquer » confirmé. Le moteur :
//! `accounts/approveCode` › `allDevices`, `revokeAnyDevice` (la liste relue).
use gpui::{Context, Div, ParentElement, SharedString, Styled, div, prelude::*, px};
use tentacle_client::{
    AccountsAnswer, AccountsIntent, AdminPairedDevice, ApproveCodeAnswer, ApproveCodeIntent, Client,
};
use tentacle_gpui_kit::components::{Button, ButtonVariant, ConfirmSpec, confirm_dialog, modal};
use tentacle_gpui_kit::engine::{self, Loadable, Refused};
use tentacle_gpui_kit::{Icon, icon, t, theme};

use super::PairPage;

pub(super) async fn read_all_devices(client: Client) -> Result<Vec<AdminPairedDevice>, Refused> {
    match client
        .ask(AccountsIntent::Approve(ApproveCodeIntent::AllDevices))
        .await?
    {
        AccountsAnswer::Approve(ApproveCodeAnswer::AllDevices(devices)) => Ok(devices),
        _ => Err(Refused::internal()),
    }
}

impl PairPage {
    /// « Révoquer » confirmé, puis la liste rendue par le moteur.
    fn revoke_any(
        &self,
        id: String,
        cx: &mut Context<Self>,
    ) -> impl Fn(&gpui::ClickEvent, &mut gpui::Window, &mut gpui::App) + 'static {
        let page = cx.entity().downgrade();
        move |_, _, cx| {
            let (id, page) = (id.clone(), page.clone());
            let spec = ConfirmSpec {
                title: t!("admin:revoke").into(),
                message: t!("admin:revokeConfirm").into(),
                confirm: t!("admin:revoke").into(),
                cancel: t!("common:cancel").into(),
                danger: true,
            };
            confirm_dialog(cx, spec, move |dialog, _, cx| {
                dialog.update(cx, |dialog, cx| dialog.set_pending(true, cx)).ok();
                let (client, id, page) = (engine::client(cx), id.clone(), page.clone());
                cx.spawn(async move |cx| {
                    let answer = client
                        .ask(AccountsIntent::Approve(ApproveCodeIntent::RevokeAnyDevice { id }))
                        .await;
                    cx.update(|cx| {
                        modal::close(cx);
                        page.update(cx, |page, cx| match answer {
                            Ok(AccountsAnswer::Approve(ApproveCodeAnswer::AllDevices(devices))) => {
                                page.all_devices.set(devices);
                                cx.notify();
                            }
                            _ => page
                                .all_devices
                                .reload(cx, |page| &mut page.all_devices, read_all_devices),
                        })
                        .ok();
                    });
                })
                .detach();
            });
        }
    }

    fn admin_device(&self, device: &AdminPairedDevice, cx: &mut Context<Self>) -> Div {
        let p = theme::palette();
        let last = device.last_seen_ms.map_or_else(
            || t!("admin:lastActivityNever"),
            |ms| t!("admin:lastActivity", date = crate::settings::local_date(ms)),
        );
        let paired = device
            .created_ms
            .map(|ms| t!("admin:pairedOn", date = crate::settings::local_date(ms)));
        div()
            .flex()
            .items_center()
            .justify_between()
            .gap(px(12.0))
            .rounded(theme::RADIUS_XL)
            .bg(p.surface_2)
            .p(px(16.0))
            .child(
                div()
                    .min_w_0()
                    .child(
                        div()
                            .truncate()
                            .text_size(px(14.0))
                            .font_weight(theme::WEIGHT_SEMIBOLD)
                            .text_color(p.text_primary)
                            .child(device.name.clone()),
                    )
                    .child(
                        div()
                            .mt(px(4.0))
                            .flex()
                            .flex_wrap()
                            .gap(px(8.0))
                            .text_size(px(12.0))
                            .text_color(p.text_tertiary)
                            .child(device.username.clone())
                            .child(last)
                            .children(paired),
                    ),
            )
            .child(
                Button::new(
                    SharedString::from(format!("pair.admin.revoke.{}", device.id)),
                    t!("admin:revoke"),
                )
                .variant(ButtonVariant::Danger)
                .on_click(self.revoke_any(device.id.clone(), cx)),
            )
    }

    /// La carte ; rien tant que la liste n'est pas lue.
    pub(super) fn admin_devices(&self, cx: &mut Context<Self>) -> Option<Div> {
        let devices = match self.all_devices.state() {
            Loadable::Ready(devices) => devices.clone(),
            _ => return None,
        };
        let p = theme::palette();
        let open = self.devices_open;
        let head = div()
            .id("pair.admin.devices")
            .flex()
            .items_center()
            .justify_between()
            .gap(px(12.0))
            .cursor_pointer()
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(10.0))
                    .child(
                        div()
                            .text_size(px(18.0))
                            .font_weight(theme::WEIGHT_SEMIBOLD)
                            .text_color(p.text_primary)
                            .child(t!("admin:pairedDevices")),
                    )
                    .child(
                        div()
                            .min_w(px(24.0))
                            .px(px(8.0))
                            .py(px(2.0))
                            .flex()
                            .justify_center()
                            .rounded(theme::RADIUS_PILL)
                            .bg(p.fill_soft)
                            .text_size(px(12.0))
                            .font_weight(theme::WEIGHT_SEMIBOLD)
                            .text_color(p.text_secondary)
                            .child(devices.len().to_string()),
                    ),
            )
            .child(icon(
                if open { Icon::CaretUp } else { Icon::CaretDown },
                px(20.0),
                p.text_quaternary,
            ))
            .on_click(cx.listener(|page, _, _, cx| {
                page.devices_open = !page.devices_open;
                cx.notify();
            }));
        let body = open.then(|| {
            if devices.is_empty() {
                return div()
                    .mt(px(16.0))
                    .text_size(px(14.0))
                    .text_color(p.text_tertiary)
                    .child(t!("admin:noPairedDevices"));
            }
            div()
                .mt(px(16.0))
                .flex()
                .flex_col()
                .gap(px(12.0))
                .children(devices.iter().map(|device| self.admin_device(device, cx)))
        });
        Some(
            tentacle_gpui_kit::components::panel()
                .mb(px(32.0))
                .p(px(24.0))
                .child(head)
                .children(body),
        )
    }
}
