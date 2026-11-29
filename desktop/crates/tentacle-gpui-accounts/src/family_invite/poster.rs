//! L'AFFICHE (`FamilyInvitationPoster.tsx`, 440) : le visage de l'hôte (64, le badge « famille »),
//! « X vous invite à rejoindre sa famille », la date de fin ; ce qu'accepter implique (son profil sur
//! les appareils de X, sans mot de passe sauf code PIN ; quitter à tout moment) ; « Accepter »,
//! puis « Refuser » et « Plus tard ». Fermer sans répondre vaut « Plus tard » (la remise de 24 h,
//! `snoozeInvite`). L'identifiant voyage dans le CORPS des requêtes, jamais dans une adresse.
use std::collections::BTreeMap;

use gpui::{AppContext, Context, IntoElement, ParentElement, Render, Styled, Window, div, px};
use serde_json::{Value, json};
use tentacle_client::{FamilyIntent, FamilyServerIntent};
use tentacle_gpui_kit::components::{Button, ButtonVariant, modal, toast};
use tentacle_gpui_kit::{Icon, engine, icon, t, theme};

pub struct Poster {
    id: String,
    owner: String,
    owner_id: String,
    expires: String,
    /// Répondue (acceptée, refusée) : la fermeture n'est plus « Plus tard ».
    answered: bool,
    pending: bool,
    error: Option<String>,
}

pub(super) fn open(invitation: Value, cx: &mut gpui::App) {
    modal::open(cx, 440.0, move |_, cx| {
        cx.new(|cx| {
            cx.on_release(|poster: &mut Poster, cx| {
                if !poster.answered {
                    // « Plus tard » : écartée tout de suite, même si l'appel échoue.
                    send_quietly("snoozeInvite", poster.id.clone(), cx);
                }
                super::closed(poster.id.clone(), cx);
            })
            .detach();
            let text = |key: &str| invitation[key].as_str().unwrap_or_default().to_owned();
            Poster {
                id: text("id"),
                owner: text("ownerName"),
                owner_id: text("ownerUserId"),
                expires: crate::settings::short_date(&text("expiresAt")),
                answered: false,
                pending: false,
                error: None,
            }
        })
        .into()
    });
}

fn call(name: &str, id: String) -> FamilyIntent {
    FamilyIntent::Server(Box::new(FamilyServerIntent::ServerCall {
        name: name.to_owned(),
        params: BTreeMap::new(),
        query: BTreeMap::new(),
        body: Some(json!({ "id": id })),
    }))
}

fn send_quietly(name: &'static str, id: String, cx: &mut gpui::App) {
    let client = engine::client(cx);
    cx.spawn(async move |_| {
        let _ = client.ask(call(name, id)).await;
    })
    .detach();
}

impl Poster {
    fn answer(&mut self, accept: bool, cx: &mut Context<Self>) {
        if self.pending {
            return;
        }
        self.pending = true;
        self.error = None;
        cx.notify();
        let client = engine::client(cx);
        let (name, id, owner) = (
            if accept { "acceptInvite" } else { "declineInvite" },
            self.id.clone(),
            self.owner.clone(),
        );
        cx.spawn(async move |poster, cx| {
            let done = client.ask(call(name, id)).await;
            let _ = poster.update(cx, |poster, cx| {
                poster.pending = false;
                match done {
                    Ok(_) => {
                        poster.answered = true;
                        let said = if accept {
                            t!("familyWeb:poster.accepted", owner = owner)
                        } else {
                            t!("familyWeb:poster.declined")
                        };
                        toast::show(cx, said);
                        modal::close(cx);
                        crate::profiles::offer::refresh(cx);
                    }
                    Err(refused) => poster.error = Some(crate::settings::refusal_text(&refused.code)),
                }
                cx.notify();
            });
        })
        .detach();
    }

    fn face(&self, cx: &gpui::App) -> gpui::Div {
        let p = theme::palette();
        let initial = self
            .owner
            .chars()
            .next()
            .map_or_else(|| "?".to_owned(), |first| first.to_uppercase().collect());
        let round = match crate::profiles::offer::photo_of(&self.owner_id, cx) {
            Some(url) => div()
                .size(px(64.0))
                .rounded(theme::RADIUS_PILL)
                .overflow_hidden()
                .child(
                    tentacle_gpui_kit::images::ImageBox::new("family-poster-face", Some(url))
                        .display_size(gpui::size(px(64.0), px(64.0)))
                        .rounded(px(32.0))
                        .eager(),
                ),
            None => div()
                .size(px(64.0))
                .flex()
                .items_center()
                .justify_center()
                .rounded(theme::RADIUS_PILL)
                .bg(p.accent_soft)
                .text_size(px(26.0))
                .font_weight(theme::WEIGHT_BOLD)
                .text_color(p.accent)
                .child(initial),
        };
        div().relative().child(round).child(
            div()
                .absolute()
                .right(px(-4.0))
                .bottom(px(-4.0))
                .size(px(28.0))
                .flex()
                .items_center()
                .justify_center()
                .rounded(theme::RADIUS_PILL)
                .border_2()
                .border_color(p.surface_modal)
                .bg(p.accent)
                .child(icon(Icon::Users, px(14.0), theme::hex(0xFFFFFF))),
        )
    }
}

fn point(glyph: Icon, text: String) -> gpui::Div {
    let p = theme::palette();
    div()
        .flex()
        .gap(px(12.0))
        .text_size(px(14.0))
        .line_height(px(22.75))
        .text_color(p.text_secondary)
        .child(div().mt(px(3.0)).flex_none().child(icon(glyph, px(18.0), p.accent)))
        .child(div().min_w_0().child(text))
}

impl Render for Poster {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let p = theme::palette();
        let owner = self.owner.clone();
        div()
            .p(px(28.0))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .items_center()
                    .child(self.face(cx))
                    .child(
                        div()
                            .mt(px(16.0))
                            .text_size(px(18.0))
                            .font_weight(theme::WEIGHT_SEMIBOLD)
                            .text_color(p.text_primary)
                            .text_center()
                            .child(t!("family:poster.title", owner = owner.clone())),
                    )
                    .child(
                        div()
                            .mt(px(4.0))
                            .text_size(px(12.0))
                            .text_color(p.text_tertiary)
                            .child(t!("familyWeb:poster.expires", date = self.expires.clone())),
                    ),
            )
            .child(
                div()
                    .mt(px(20.0))
                    .flex()
                    .flex_col()
                    .gap(px(12.0))
                    .rounded(theme::RADIUS_XL)
                    .bg(p.surface_2)
                    .p(px(16.0))
                    .child(point(Icon::Television, t!("family:poster.profile", owner = owner)))
                    .child(point(Icon::DoorOpen, t!("family:poster.leave"))),
            )
            .children(self.error.clone().map(|error| {
                div()
                    .mt(px(16.0))
                    .rounded(theme::RADIUS_MD)
                    .bg(p.status_error_bg)
                    .px(px(12.0))
                    .py(px(8.0))
                    .text_size(px(14.0))
                    .text_color(p.status_error_fg)
                    .child(error)
            }))
            .child(
                div()
                    .mt(px(24.0))
                    .flex()
                    .flex_col()
                    .gap(px(8.0))
                    .child(
                        Button::new("family-poster-accept", t!("family:poster.accept"))
                            .variant(ButtonVariant::Solid)
                            .full_width()
                            .disabled(self.pending)
                            .on_click(cx.listener(|poster, _, _, cx| poster.answer(true, cx))),
                    )
                    .child(
                        div()
                            .flex()
                            .gap(px(8.0))
                            .child(
                                div().flex_1().child(
                                    Button::new("family-poster-decline", t!("family:poster.decline"))
                                        .variant(ButtonVariant::Soft)
                                        .full_width()
                                        .disabled(self.pending)
                                        .on_click(cx.listener(|poster, _, _, cx| poster.answer(false, cx))),
                                ),
                            )
                            .child(
                                div().flex_1().child(
                                    Button::new("family-poster-later", t!("family:poster.later"))
                                        .variant(ButtonVariant::Ghost)
                                        .full_width()
                                        .disabled(self.pending)
                                        .on_click(|_, _, cx| modal::close(cx)),
                                ),
                            ),
                    ),
            )
    }
}
