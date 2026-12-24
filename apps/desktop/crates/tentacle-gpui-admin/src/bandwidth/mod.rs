//! Admin › Téléchargements › « Plafond de débit des téléchargements » (`AdminDownloadBandwidth.tsx`,
//! REC-22) : deux lignes — clients extérieurs, réseau local — chacune « Limiter » + débit en Mio/s ou
//! « Illimité » ; le « + » du réseau local ouvre les adresses à traiter comme locales (pastilles à
//! croix, champ d'ajout vérifié par le moteur) ; « Enregistrer » envoie TOUT, puis repart de la
//! réponse du serveur. Lecture, validation et écriture : le moteur (`admin.bandwidth*`).
use gpui::{
    AnyView, App, AppContext, Context, Entity, IntoElement, ParentElement, Render, Styled, Window, div,
    prelude::FluentBuilder, px,
};
use tentacle_client::{AdminAnswer, AdminBandwidth, AdminCapDraft, AdminIntent};
use tentacle_gpui_kit::components::{Button, ButtonSize, ButtonVariant, InputState, toast};
use tentacle_gpui_kit::{engine, t, theme};

use crate::kit::{self, Tone};
use crate::pan;

mod cap;
mod ips;

pub struct BandwidthCard {
    saved: Option<AdminBandwidth>,
    failed: bool,
    external_on: bool,
    internal_on: bool,
    external: Entity<InputState>,
    internal: Entity<InputState>,
    ips: Vec<String>,
    adding: bool,
    ip_draft: Entity<InputState>,
    ip_invalid: bool,
    invalid: bool,
    saving: bool,
}

pub fn card(window: &mut Window, cx: &mut App) -> AnyView {
    cx.new(|cx| {
        let card = BandwidthCard {
            saved: None,
            failed: false,
            external_on: false,
            internal_on: false,
            external: cx.new(|cx| InputState::new(window, cx)),
            internal: cx.new(|cx| InputState::new(window, cx)),
            ips: Vec::new(),
            adding: false,
            ip_draft: cx.new(|cx| InputState::new(window, cx).placeholder(t!("admin:bandwidthIpPlaceholder"))),
            ip_invalid: false,
            invalid: false,
            saving: false,
        };
        let client = engine::client(cx);
        cx.spawn_in(window, async move |card, cx| {
            let answer = client.ask(AdminIntent::Bandwidth).await;
            let _ = card.update_in(cx, |card: &mut BandwidthCard, window, cx| match answer {
                Ok(AdminAnswer::Bandwidth(view)) => card.apply(view, window, cx),
                _ => {
                    card.failed = true;
                    cx.notify();
                }
            });
        })
        .detach();
        card
    })
    .into()
}

impl BandwidthCard {
    /// Le brouillon repart de ce que le serveur confirme.
    fn apply(&mut self, view: AdminBandwidth, window: &mut Window, cx: &mut Context<Self>) {
        self.external_on = view.external.enabled;
        self.internal_on = view.internal.enabled;
        self.external
            .update(cx, |state, cx| state.set_value(&view.external.mib, window, cx));
        self.internal
            .update(cx, |state, cx| state.set_value(&view.internal.mib, window, cx));
        self.ips = view.internal_ips.clone();
        self.invalid = false;
        self.saved = Some(view);
        cx.notify();
    }

    fn drafts(&self, cx: &App) -> (AdminCapDraft, AdminCapDraft) {
        let draft = |enabled: bool, state: &Entity<InputState>| AdminCapDraft {
            enabled,
            mib: state.read(cx).value().trim().to_owned(),
        };
        (
            draft(self.external_on, &self.external),
            draft(self.internal_on, &self.internal),
        )
    }

    fn save(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.saving {
            return;
        }
        let (external, internal) = self.drafts(cx);
        let intent = AdminIntent::BandwidthSave {
            external,
            internal,
            internal_ips: self.ips.clone(),
        };
        self.saving = true;
        let client = engine::client(cx);
        cx.spawn_in(window, async move |card, cx| {
            let answer = client.ask(intent).await;
            let _ = card.update_in(cx, |card: &mut BandwidthCard, window, cx| {
                card.saving = false;
                match answer {
                    Ok(AdminAnswer::BandwidthSave(view)) => {
                        card.apply(view, window, cx);
                        toast::show(cx, t!("admin:bandwidthSaved"));
                    }
                    Err(refused) if refused.code == "bandwidth_invalid" => card.invalid = true,
                    _ => toast::failed(cx, t!("admin:saveFailed")),
                }
                cx.notify();
            });
        })
        .detach();
        cx.notify();
    }

    /// « Ajouter » : l'adresse vérifiée par le moteur (IP ou plage IPv4), sans doublon.
    fn add_ip(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let entry = self.ip_draft.read(cx).value().trim().to_owned();
        let client = engine::client(cx);
        cx.spawn_in(window, async move |card, cx| {
            let ok = matches!(
                client.ask(AdminIntent::BandwidthIpCheck { entry: entry.clone() }).await,
                Ok(AdminAnswer::BandwidthIpCheck(true))
            );
            let _ = card.update_in(cx, |card: &mut BandwidthCard, window, cx| {
                card.ip_invalid = !ok;
                if ok {
                    if !card.ips.contains(&entry) {
                        card.ips.push(entry);
                    }
                    card.adding = false;
                    card.ip_draft.update(cx, |state, cx| state.set_value("", window, cx));
                }
                cx.notify();
            });
        })
        .detach();
    }
}

impl Render for BandwidthCard {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let p = theme::palette();
        let mut body = div();
        if self.failed {
            body = body.child(kit::notice(Tone::Error, None, t!("admin:bandwidthLoadError")).mt(px(12.0)));
        } else if let Some(saved) = self.saved.clone() {
            let (external, internal) = self.drafts(cx);
            let unchanged = external == saved.external && internal == saved.internal && self.ips == saved.internal_ips;
            body = body
                .child(pan::lines([
                    self.row(t!("admin:bandwidthExternal"), true, cx).into_any_element(),
                    self.row(t!("admin:bandwidthInternal"), false, cx).into_any_element(),
                ]))
                .children(ips::ips(self, cx))
                .child(
                    div()
                        .pt(px(8.0))
                        .flex()
                        .flex_wrap()
                        .items_center()
                        .gap(px(12.0))
                        .child(
                            Button::new(
                                "bandwidth-save",
                                if self.saving {
                                    "…".to_owned()
                                } else {
                                    t!("admin:save")
                                },
                            )
                            .size(ButtonSize::Small)
                            .variant(ButtonVariant::Solid)
                            .disabled(unchanged || self.saving)
                            .on_click(cx.listener(|card, _, window, cx| card.save(window, cx))),
                        )
                        .when(self.invalid, |line| {
                            line.child(
                                div()
                                    .text_size(px(12.0))
                                    .text_color(p.status_error_fg)
                                    .child(t!("admin:bandwidthInvalid")),
                            )
                        }),
                );
        }
        pan::pan()
            .child(pan::pan_title(
                t!("admin:bandwidthTitle"),
                Some(kit::server_scope().into_any_element()),
            ))
            .child(pan::hint(t!("admin:bandwidthIntro")).max_w(px(640.0)))
            .child(pan::hint(t!("admin:bandwidthPoolsHelp")).mt(px(4.0)).max_w(px(640.0)))
            .child(body)
    }
}
