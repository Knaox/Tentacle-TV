//! Compte et sécurité › « Appareils jumelés » : saisir un code, puis une ligne par appareil (son signe,
//! son nom, « Dernière activité : … »), ou « Aucun appareil jumelé. ». La révocation attend la boîte de
//! confirmation du kit.
use gpui::{AnyElement, IntoElement, ParentElement, Styled, div, prelude::*, px};
use tentacle_client::PairedDevice;
use tentacle_gpui_kit::engine::Loadable;
use tentacle_gpui_kit::{Icon, icon, route, t, theme};

use super::line::{line, line_hint, line_title};
use super::page::SettingsPage;

/// `toLocaleDateString()` : la date de l'appareil (« 16/11/2026 », « 11/16/2026 »), à son heure et dans la
/// langue de l'app — la règle du moteur (`text::when`, par le kit). La copie d'avant écrivait toujours
/// jj/mm/aaaa, même en anglais, et en temps universel (audit H-10).
pub(crate) fn local_date(ms: i64) -> String {
    tentacle_gpui_kit::when::when(ms as f64, tentacle_gpui_kit::when::WhenStyle::Numeric)
}

/// Ce qui se relit une fois l'appareil révoqué (la liste de la page qui le montrait).
pub(crate) type AfterRevoke = std::rc::Rc<dyn Fn(&mut gpui::App)>;

/// Le signe d'un appareil : la télé, sauf si son nom dit autre chose.
fn device_glyph(name: &str) -> Icon {
    let name = name.to_lowercase();
    let says = |words: &[&str]| words.iter().any(|word| name.contains(word));
    if says(&["iphone", "ipad", "téléphone", "phone", "mobile", "tablet"]) {
        Icon::DeviceMobile
    } else if says(&["mac", "windows", "linux", "bureau", "desktop", "pc"]) {
        Icon::Monitor
    } else {
        Icon::Television
    }
}

/// Une ligne d'appareil : son signe, son nom, « Dernière activité », « Révoquer ».
pub(crate) fn device_row(device: &PairedDevice, first: bool, after: AfterRevoke) -> gpui::Div {
    let p = theme::palette();
    let seen = device
        .last_seen_ms
        .map(|ms| line_hint(t!("pairing:lastActive", date = local_date(ms))));
    div()
        .py(px(14.0))
        .flex()
        .items_center()
        .gap(px(16.0))
        .when(!first, |row| row.border_t_1().border_color(p.border_subtle))
        .child(icon(device_glyph(&device.name), px(20.0), p.text_secondary))
        .child(
            div()
                .min_w_0()
                .flex_1()
                .child(line_title(device.name.clone()).truncate())
                .children(seen),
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
    .variant(ButtonVariant::Ghost)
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
    /// « Saisir un code » : la page du jumelage (« Connexion rapide » quand le serveur l'offre).
    fn pair_device_button(&self) -> AnyElement {
        use tentacle_gpui_kit::components::{Button, ButtonSize};
        Button::new("settings.pairDevice", t!("mueSettings:security.code"))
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
        // « Un appareil neuf affiche un code » : la saisie, toujours en tête.
        let code = line(
            t!(tentacle_gpui_kit::i18n::pair_entry_key("pairing:pairDevice", cx)),
            Some(t!("mueSettings:security.codeHint").into()),
            Some(self.pair_device_button()),
        );
        let note = |text: String, ink| line_hint(text).py(px(14.0)).text_color(ink);
        let body = match self.docs.devices.state() {
            Loadable::Loading => div(),
            Loadable::Failed(_) => div().child(note(t!("pairing:devicesLoadError"), p.status_error_fg)),
            Loadable::Ready(devices) if devices.is_empty() => {
                div().child(note(t!("pairing:noPairedDevices"), p.text_tertiary))
            }
            Loadable::Ready(devices) => div().children(
                devices
                    .iter()
                    .enumerate()
                    .map(|(index, device)| device_row(device, index == 0, after.clone())),
            ),
        };
        Some(
            div()
                .child(code)
                .child(body.border_t_1().border_color(p.border_subtle))
                .into_any_element(),
        )
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn a_day_reads_as_the_device_writes_it() {
        // Le 16/11/2026 à midi (UTC) : le même jour sous tout fuseau de -11 h à +11 h ; français, la langue d'office.
        assert_eq!(super::local_date(1_794_830_400_000), "16/11/2026");
    }
}
