//! « Ajouter un profil invité » (`GuestDialog.tsx`) : le rond de 56 qui prend l'initiale et la
//! couleur choisies, le prénom (20 caractères au plus), les huit couleurs en ronds de 40 ;
//! « Annuler », « Créer le profil ». Le serveur crée le compte caché (`family/serverCall` ›
//! `createGuest`) ; la famille se relit ensuite.
use std::collections::BTreeMap;

use gpui::{
    AppContext, Context, Entity, IntoElement, ParentElement, Render, SharedString, Styled, Window, div, prelude::*, px,
};
use serde_json::json;
use tentacle_client::{DirectFamilyIntent, FamilyIntent, FamilyServerIntent, profile_color_stops};
use tentacle_gpui_kit::components::{Button, ButtonVariant, InputState, modal, toast};
use tentacle_gpui_kit::{Icon, engine, i18n, icon, t, theme};

use super::family_direct::FamilyTarget;
use crate::auth::AuthField;
use crate::profiles::stop_color;

const COLORS: [&str; 8] = ["violet", "pink", "blue", "teal", "green", "amber", "orange", "red"];
/// `FAMILY_GUEST_NAME_MAX`.
const NAME_MAX: usize = 20;

pub struct GuestDialog {
    /// La famille où créer l'invité : celle du serveur (la page la relit) ou celle gardée chez
    /// Jellyfin (D-26 : le volet prend la vue rendue).
    target: FamilyTarget,
    name: Entity<InputState>,
    color: &'static str,
    error: Option<SharedString>,
    pending: bool,
}

fn round(color: &str, side: f32) -> gpui::Div {
    let stops = profile_color_stops(color);
    div()
        .size(px(side))
        .flex_none()
        .flex()
        .items_center()
        .justify_center()
        .rounded(theme::RADIUS_PILL)
        .bg(gpui::linear_gradient(
            135.0,
            gpui::linear_color_stop(stop_color(stops[0]), 0.0),
            gpui::linear_color_stop(stop_color(stops[1]), 1.0),
        ))
        .text_color(gpui::white())
}

impl GuestDialog {
    pub fn open(target: FamilyTarget, cx: &mut gpui::App) {
        modal::open(cx, 480.0, move |window, cx| {
            cx.new(|cx| Self {
                target,
                name: cx.new(|cx| InputState::new(window, cx).placeholder(t!("familyWeb:guest.namePlaceholder"))),
                color: "violet",
                error: None,
                pending: false,
            })
            .into()
        });
    }

    fn cleaned(&self, cx: &gpui::App) -> String {
        self.name.read(cx).value().trim().chars().take(NAME_MAX).collect()
    }

    fn create(&mut self, cx: &mut Context<Self>) {
        let name = self.cleaned(cx);
        if name.is_empty() || self.pending {
            return;
        }
        self.pending = true;
        self.error = None;
        cx.notify();
        let (client, color, target) = (engine::client(cx), self.color, self.target.clone());
        cx.spawn(async move |dialog, cx| {
            let done = match target {
                FamilyTarget::Server(_) => {
                    let intent = FamilyServerIntent::ServerCall {
                        name: "createGuest".to_owned(),
                        params: BTreeMap::new(),
                        query: BTreeMap::new(),
                        body: Some(json!({ "name": name, "color": color })),
                    };
                    client.ask(FamilyIntent::Server(Box::new(intent))).await.map(|_| None)
                }
                FamilyTarget::Direct(_) => {
                    let intent = DirectFamilyIntent::DirectFamilyCreateGuest {
                        name: name.clone(),
                        lang: Some(i18n::current_lang().code().to_owned()),
                        color: Some(color.to_owned()),
                    };
                    client
                        .ask(FamilyIntent::Direct(Box::new(intent)))
                        .await
                        .map(super::family_direct::view_of)
                }
            };
            let _ = dialog.update(cx, |dialog, cx| {
                dialog.pending = false;
                match done {
                    Ok(view) => {
                        toast::show(cx, t!("familyWeb:guest.created", name = name));
                        modal::close(cx);
                        dialog.target.settle(view, cx);
                    }
                    Err(refused) => {
                        dialog.error = Some(dialog.target.refusal(&refused.code).into());
                        cx.notify();
                    }
                }
            });
        })
        .detach();
    }
}

impl Render for GuestDialog {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let p = theme::palette();
        let name = self.cleaned(cx);
        let initial = name
            .chars()
            .next()
            .map_or_else(|| "?".to_owned(), |first| first.to_uppercase().collect());
        let swatches = COLORS.iter().map(|color| {
            let chosen = *color == self.color;
            round(color, 40.0)
                .id(SharedString::from(format!("guest-color-{color}")))
                .cursor_pointer()
                .when(chosen, |swatch| {
                    swatch.child(icon(Icon::CheckBold, px(16.0), theme::hex(0xFFFFFF)))
                })
                .on_click(cx.listener(move |dialog, _, _, cx| {
                    dialog.color = color;
                    cx.notify();
                }))
        });
        div()
            .p(px(24.0))
            .child(crate::text::tracked_line(
                t!("familyWeb:guest.title"),
                theme::HEADING_3,
                p.text_primary,
                window,
            ))
            .child(
                div()
                    .mt(px(8.0))
                    .text_size(px(14.0))
                    .line_height(px(22.75))
                    .text_color(p.text_tertiary)
                    .child(t!("familyWeb:guest.explain")),
            )
            .child(
                div()
                    .mt(px(20.0))
                    .flex()
                    .items_start()
                    .gap(px(16.0))
                    .child(
                        round(self.color, 56.0)
                            .mt(px(24.0))
                            .text_size(px(20.0))
                            .font_weight(theme::WEIGHT_BOLD)
                            .child(initial),
                    )
                    .child(
                        div().min_w_0().flex_1().child(
                            AuthField::new(&self.name, "guest.name", t!("familyWeb:guest.nameLabel"))
                                .hint(t!("familyWeb:guest.nameHint")),
                        ),
                    ),
            )
            .child(
                div()
                    .mt(px(20.0))
                    .child(
                        div()
                            .mb(px(8.0))
                            .text_size(px(12.0))
                            .font_weight(theme::WEIGHT_SEMIBOLD)
                            .text_color(p.text_secondary)
                            .child(t!("familyWeb:guest.colorLabel")),
                    )
                    .child(div().flex().flex_wrap().gap(px(10.0)).children(swatches)),
            )
            .children(self.error.clone().map(|error| {
                div()
                    .mt(px(16.0))
                    .text_size(px(14.0))
                    .text_color(p.status_error_fg)
                    .child(error)
            }))
            .child(
                div()
                    .mt(px(24.0))
                    .flex()
                    .justify_end()
                    .gap(px(8.0))
                    .child(
                        Button::new("guest.cancel", i18n::tr("familyWeb:cancel"))
                            .variant(ButtonVariant::Soft)
                            .disabled(self.pending)
                            .on_click(|_, _, cx| modal::close(cx)),
                    )
                    .child(
                        Button::new("guest.create", t!("familyWeb:guest.create"))
                            .variant(ButtonVariant::Solid)
                            .disabled(name.is_empty() || self.pending)
                            .on_click(cx.listener(|dialog, _, _, cx| dialog.create(cx))),
                    ),
            )
    }
}
