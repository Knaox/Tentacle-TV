//! Le dessin de « Mes appareils » (`mine`) : un signe, un nom, ce qu'on sait de lui, « Déconnecter ».
use gpui::{Context, Div, ParentElement, SharedString, Styled, div, prelude::*, px};
use tentacle_client::{AccountActionIntent, AccountsIntent, PairedDevice};
use tentacle_gpui_kit::components::{
    Button, ButtonSize, ButtonVariant, ConfirmSpec, TitleSize, confirm_dialog, modal, panel, title,
};
use tentacle_gpui_kit::engine::{self, Loadable};
use tentacle_gpui_kit::icons::icon;
use tentacle_gpui_kit::{t, theme};

use super::PairPage;
use super::mine::{Mine, glyph, together};

/// Ce qu'on sait d'un appareil, en une ligne.
fn known(device: &Mine) -> String {
    let kind = t!(&format!("quickConnect:kinds.{}", device.kind()));
    let when = match device {
        Mine::Session(session) => super::expiry::iso_ms(&session.created_at)
            .map(|ms| t!("quickConnect:connectedOn", date = crate::settings::local_date(ms))),
        Mine::Television(device) => device
            .last_seen_ms
            .map(|ms| t!("pairing:lastActive", date = crate::settings::local_date(ms))),
    };
    let from = match device {
        Mine::Session(session) if session.origin == "remote" => Some(t!("quickConnect:origin.remote")),
        _ => None,
    };
    [Some(kind), when, from]
        .into_iter()
        .flatten()
        .collect::<Vec<_>>()
        .join(" · ")
}

impl PairPage {
    /// La section ; rien en direct (Jellyfin ne tient pas cette liste).
    pub(super) fn my_devices(&self, cx: &mut Context<Self>) -> Option<Div> {
        if self.direct {
            return None;
        }
        let p = theme::palette();
        let sessions = self.rapid.as_ref().map(|rapid| rapid.read(cx).sessions.state().clone());
        let (sessions, lost) = match sessions {
            None => (Vec::new(), false),
            Some(Loadable::Ready(sessions)) => (sessions, false),
            Some(Loadable::Failed(_)) => (Vec::new(), true),
            Some(_) => return None,
        };
        let (televisions, lost) = match self.devices.state() {
            Loadable::Ready(devices) => (devices.clone(), lost),
            Loadable::Failed(_) => (Vec::new(), true),
            _ => return None,
        };
        let mine = together(sessions, televisions);
        let say = |text: String, ink| {
            div()
                .py(px(18.0))
                .text_size(px(15.0))
                .line_height(px(22.0))
                .text_color(ink)
                .child(text)
        };
        let count = mine.len();
        let rows = mine
            .into_iter()
            .enumerate()
            .map(|(index, device)| self.my_device(device, index, cx));
        let rows: Vec<Div> = rows.collect();
        let body = panel()
            .px(px(20.0))
            .children(rows)
            .when(lost, |body| {
                body.child(say(t!("mue:connect.listLost"), p.status_error_fg))
            })
            .when(count == 0 && !lost, |body| {
                body.child(say(t!("mue:connect.none"), p.text_tertiary))
            });
        Some(
            div()
                .flex()
                .flex_col()
                .gap(px(14.0))
                .child(title(t!("mue:connect.mine"), TitleSize::D3))
                .child(body),
        )
    }

    fn my_device(&self, device: Mine, index: usize, cx: &mut Context<Self>) -> Div {
        let p = theme::palette();
        let line = known(&device);
        let name = device.name().to_owned();
        let sign = glyph(device.kind());
        let out = Button::new(
            SharedString::from(format!("pair.mine.out-{index}")),
            t!("quickConnect:disconnect"),
        )
        .variant(ButtonVariant::Soft)
        .size(ButtonSize::Small)
        .on_click(cx.listener(move |page, _, _, cx| page.disconnect(&device, cx)));
        div()
            .py(px(14.0))
            .when(index > 0, |row| row.border_t_1().border_color(p.border_subtle))
            .flex()
            .items_center()
            .gap(px(16.0))
            .child(
                div()
                    .size(px(46.0))
                    .flex()
                    .flex_none()
                    .items_center()
                    .justify_center()
                    .rounded(px(14.0))
                    .bg(p.fill_soft)
                    .child(icon(sign, px(23.0), p.text_primary)),
            )
            .child(
                div()
                    .min_w_0()
                    .flex_1()
                    .child(
                        div()
                            .truncate()
                            .text_size(px(16.0))
                            .line_height(px(22.0))
                            .font_weight(theme::WEIGHT_SEMIBOLD)
                            .text_color(p.text_primary)
                            .child(name),
                    )
                    .child(
                        div()
                            .truncate()
                            .text_size(px(14.0))
                            .line_height(px(20.0))
                            .text_color(p.text_tertiary)
                            .child(line),
                    ),
            )
            .child(out)
    }

    fn disconnect(&mut self, device: &Mine, cx: &mut Context<Self>) {
        match device {
            Mine::Session(session) => {
                if let Some(rapid) = self.rapid.clone() {
                    rapid.update(cx, |rapid, cx| rapid.confirm_revoke(session, cx));
                }
            }
            Mine::Television(device) => self.disconnect_television(device, cx),
        }
    }

    fn disconnect_television(&mut self, device: &PairedDevice, cx: &mut Context<Self>) {
        let (page, id) = (cx.entity().downgrade(), device.id.clone());
        let spec = ConfirmSpec {
            title: device.name.clone().into(),
            message: t!("quickConnect:disconnectConfirm").into(),
            confirm: t!("quickConnect:disconnect").into(),
            cancel: t!("common:cancel").into(),
            danger: true,
        };
        confirm_dialog(cx, spec, move |dialog, _, cx| {
            dialog.update(cx, |dialog, cx| dialog.set_pending(true, cx)).ok();
            let (client, id, page) = (engine::client(cx), id.clone(), page.clone());
            cx.spawn(async move |cx| {
                let revoke = AccountActionIntent::RevokeDevice { id };
                let _ = client.ask(AccountsIntent::Action(revoke)).await;
                cx.update(|cx| {
                    modal::close(cx);
                    // Un refus se lit dans la liste relue : l'appareil y est encore.
                    page.update(cx, |page, cx| page.reload_devices(cx)).ok();
                });
            })
            .detach();
        });
    }
}
