//! Admin › Téléchargements › « Plafond de débit des téléchargements » (`AdminDownloadBandwidth.tsx`,
//! REC-22) : deux lignes — clients extérieurs, réseau local — chacune « Limiter » + débit en Mio/s ou
//! « Illimité » ; le « + » du réseau local ouvre les adresses à traiter comme locales (pastilles à
//! croix, champ d'ajout vérifié par le moteur) ; « Enregistrer » envoie TOUT, puis repart de la
//! réponse du serveur. Lecture, validation et écriture : le moteur (`admin.bandwidth*`).
use gpui::{
    AnyView, App, AppContext, Context, Div, Entity, FontWeight, InteractiveElement, IntoElement, ParentElement, Render,
    StatefulInteractiveElement, Styled, Window, div, prelude::FluentBuilder, px,
};
use tentacle_client::{AdminAnswer, AdminBandwidth, AdminCapDraft, AdminIntent};
use tentacle_gpui_kit::components::{Button, ButtonVariant, Field, InputState, toast};
use tentacle_gpui_kit::{Icon, engine, icon, t, theme};

use crate::kit::{self, Tone};
use crate::switch::switch;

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

    fn row(&self, label: String, external: bool, cx: &mut Context<Self>) -> Div {
        let p = theme::palette();
        let on = if external { self.external_on } else { self.internal_on };
        let field = if external { &self.external } else { &self.internal };
        div()
            .min_h(px(64.0))
            .flex()
            .flex_wrap()
            .items_center()
            .gap(px(12.0))
            .rounded(theme::RADIUS_XL)
            .bg(p.surface_2)
            .px(px(16.0))
            .py(px(12.0))
            .child(
                div()
                    .min_w_0()
                    .flex_1()
                    .text_size(px(14.0))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(p.text_primary)
                    .child(label),
            )
            .child(
                div()
                    .flex()
                    .flex_none()
                    .items_center()
                    .gap(px(8.0))
                    .child(
                        div()
                            .text_size(px(12.0))
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(p.text_tertiary)
                            .child(t!("admin:bandwidthLimit")),
                    )
                    .child(switch(
                        if external {
                            "bandwidth-external"
                        } else {
                            "bandwidth-internal"
                        },
                        on,
                        false,
                        true,
                        cx.listener(move |card, _, _, cx| {
                            if external {
                                card.external_on = !card.external_on;
                            } else {
                                card.internal_on = !card.internal_on;
                            }
                            card.invalid = false;
                            cx.notify();
                        }),
                    )),
            )
            .when(!external, |row| {
                row.child(
                    div()
                        .id("bandwidth-add-ip")
                        .size(px(32.0))
                        .flex()
                        .flex_none()
                        .items_center()
                        .justify_center()
                        .rounded(theme::RADIUS_PILL)
                        .bg(p.cta_secondary_bg)
                        .cursor_pointer()
                        .hover(|style| style.bg(theme::palette().cta_secondary_bg_hover))
                        .tooltip(tentacle_gpui_kit::components::tip(t!("admin:bandwidthAddIp")))
                        .child(icon(Icon::Plus, px(16.0), p.text_secondary))
                        .on_click(cx.listener(|card, _, _, cx| {
                            card.adding = !card.adding;
                            cx.notify();
                        })),
                )
            })
            .child(if on {
                div()
                    .flex()
                    .items_center()
                    .gap(px(8.0))
                    .child(div().w(px(112.0)).child(Field::new(field).invalid(self.invalid)))
                    .child(
                        div()
                            .text_size(px(12.0))
                            .text_color(p.text_tertiary)
                            .child(t!("admin:bandwidthUnit")),
                    )
            } else {
                div()
                    .text_size(px(12.0))
                    .text_color(p.text_tertiary)
                    .child(t!("admin:bandwidthUnlimited"))
            })
    }
}

impl Render for BandwidthCard {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let p = theme::palette();
        let mut body = div().flex().flex_col().gap(px(8.0)).child(
            // Dans CEF, la note fait partie de la phrase de la section (`span.mt-2.block.text-xs`,
            // `max-w-[70ch]`) : 8 sous elle, et les lignes 16 plus bas (`pt-4`).
            div()
                .mt(px(-8.0))
                .mb(px(8.0))
                .max_w(px(628.0))
                .text_size(px(12.0))
                .line_height(px(16.0))
                .text_color(p.text_tertiary)
                .child(t!("admin:bandwidthPoolsHelp")),
        );
        if self.failed {
            body = body.child(kit::notice(Tone::Error, None, t!("admin:bandwidthLoadError")));
        } else if let Some(saved) = self.saved.clone() {
            let (external, internal) = self.drafts(cx);
            let unchanged = external == saved.external && internal == saved.internal && self.ips == saved.internal_ips;
            body = body
                .child(self.row(t!("admin:bandwidthExternal"), true, cx))
                .child(self.row(t!("admin:bandwidthInternal"), false, cx))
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
        // `AdminSection scope="server"` : la pastille « Tout le serveur » à côté du titre.
        crate::form::scoped_section(
            t!("admin:bandwidthTitle"),
            Some(t!("admin:bandwidthIntro")),
            Vec::new(),
            body,
        )
    }
}
