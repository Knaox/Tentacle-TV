//! Le RENDU de « Qui regarde ? » (`WhoIsWatchingView.tsx`) : le titre, l'avis, la rangée des
//! tuiles, « Ne plus proposer », « Gérer les profils » ; ou le pavé du code ; l'attente ; le refus.
//! Mesures relevées : titre 48 / 800, rangée à 32, tuiles de 152 espacées de 32, case à 40.
use gpui::{
    Animation, AnimationExt, App, Context, Div, IntoElement, ParentElement, Render, SharedString, Styled,
    Transformation, Window, div, percentage, prelude::*, px,
};
use std::time::Duration;
use tentacle_gpui_kit::components::{Button, ButtonVariant};
use tentacle_gpui_kit::engine::Loadable;
use tentacle_gpui_kit::theme::{self, TextScale};
use tentacle_gpui_kit::{Icon, icon, page, t};

use super::model::Listing;
use super::pin_pad::{PinPadProps, pin_pad};
use super::screen::WhoIsWatching;
use super::tile::{TileProps, profile_tile};
use crate::text::tracked_line;

/// `text-5xl font-extrabold tracking-tight` d'un `h1` : Bricolage 48 / 48, 800, −0,025 em.
const TITLE: TextScale = TextScale {
    size: px(48.0),
    line_height: px(48.0),
    weight: Some(theme::WEIGHT_EXTRABOLD),
    display: true,
    tracking_em: -0.025,
};
/// Le titre de l'écran de refus : `text-2xl font-bold tracking-tight`.
pub(super) const TITLE_SMALL: TextScale = TextScale {
    size: px(24.0),
    line_height: px(32.0),
    weight: Some(theme::WEIGHT_BOLD),
    display: true,
    tracking_em: -0.025,
};

/// `LaunchSplash` : l'anneau (32, `border-[3px] border-line-subtle border-t-accent`) et sa phrase.
fn splash() -> Div {
    let p = theme::palette();
    div()
        .flex()
        .flex_col()
        .items_center()
        .gap(px(16.0))
        .text_size(px(14.0))
        .line_height(px(20.0))
        .text_color(p.text_tertiary)
        .child(
            div()
                .relative()
                .size(px(32.0))
                .child(
                    div()
                        .absolute()
                        .inset_0()
                        .rounded(theme::RADIUS_PILL)
                        .border_3()
                        .border_color(p.border_subtle),
                )
                .child(
                    icon(Icon::SpinnerQuarter, px(32.0), p.accent)
                        .absolute()
                        .with_animation(
                            "profiles-splash",
                            Animation::new(Duration::from_secs(1)).repeat(),
                            |ring, turn| ring.with_transformation(Transformation::rotate(percentage(turn))),
                        ),
                ),
        )
        .child(t!("profilePicker:loading"))
}

/// Un bouton du coin haut gauche (`absolute left-6 top-6`) : « Retour aux profils », « Annuler ».
fn corner(button: Button) -> Div {
    div().absolute().left(px(24.0)).top(px(24.0)).child(button)
}

impl WhoIsWatching {
    fn picker(&self, listing: &Listing, window: &mut Window, cx: &mut Context<Self>) -> Div {
        let p = theme::palette();
        let entering = self.entering.as_deref();
        let opening = entering.filter(|_| self.slow_opening);
        let notice: SharedString = match opening.and_then(|id| listing.tiles.iter().find(|tile| tile.id == id)) {
            Some(tile) => t!("profilePicker:opening", name = tile.name).into(),
            None => self.notice.clone().unwrap_or_default(),
        };
        let count = listing.tiles.len();
        let tiles = listing.tiles.iter().enumerate().map(|(index, tile)| {
            profile_tile(
                TileProps {
                    tile,
                    index,
                    focused: index == self.focused,
                    lift: self.lift_of(index),
                    receding: entering.is_some_and(|id| id != tile.id),
                    // Vers le centre de la rangée (tuiles de 152, 32 d'écart).
                    travel: (entering == Some(tile.id.as_str()))
                        .then(|| ((count - 1) as f32 / 2.0 - index as f32) * 184.0),
                    opening: self.spinning && entering == Some(tile.id.as_str()),
                    disabled: entering.is_some(),
                },
                cx.listener(move |view, _, _, cx| view.pick(index, cx)),
                cx.listener(move |view, on: &bool, _, cx| view.hover(index, *on, cx)),
            )
        });
        let stay = self.stay_shown();
        div()
            .flex()
            .flex_col()
            .items_center()
            .child(tracked_line(
                t!("profilePicker:whoIsWatching"),
                TITLE,
                p.text_primary,
                window,
            ))
            .child(
                div()
                    .mt(px(12.0))
                    .min_h(px(20.0))
                    .text_size(px(14.0))
                    .line_height(px(20.0))
                    .text_color(p.text_tertiary)
                    .child(notice),
            )
            .child(
                div()
                    .mt(px(32.0))
                    .max_w(px(1024.0))
                    .flex()
                    .flex_wrap()
                    .items_start()
                    .justify_center()
                    .gap_x(px(32.0))
                    .gap_y(px(24.0))
                    .children(tiles),
            )
            .children(stay.map(|checked| div().mt(px(40.0)).child(self.stay_toggle(checked, cx))))
            .children(listing.manager.is_some().then(|| {
                div()
                    .mt(px(if stay.is_some() { 16.0 } else { 48.0 }))
                    .when(entering.is_some(), |manage| manage.opacity(0.0))
                    .child(
                        Button::new("profiles.manage", t!("profilePicker:manageProfiles"))
                            .variant(ButtonVariant::Soft)
                            .icon(Icon::UserGear)
                            .disabled(entering.is_some())
                            .on_click(cx.listener(|view, _, _, cx| view.manage(cx))),
                    )
            }))
    }

    fn failure(&self, window: &mut Window, cx: &mut Context<Self>) -> Div {
        let p = theme::palette();
        div()
            .flex()
            .flex_col()
            .items_center()
            .child(tracked_line(
                t!("profilePicker:whoIsWatching"),
                TITLE_SMALL,
                p.text_primary,
                window,
            ))
            .child(
                div()
                    .mt(px(12.0))
                    .max_w(px(448.0))
                    .text_center()
                    .text_size(px(14.0))
                    .line_height(px(20.0))
                    .text_color(p.text_tertiary)
                    .child(t!("profilePicker:loadFailed")),
            )
            .child(
                div().mt(px(24.0)).child(
                    Button::new("profiles.retry", t!("profilePicker:retry"))
                        .variant(ButtonVariant::Soft)
                        .on_click(cx.listener(|view, _, _, cx| view.reload(cx))),
                ),
            )
    }
}

/// `animate-fade-slide-up` de `<main key={model.kind}>` : rejoue à chaque changement d'écran.
fn entrance(kind: &'static str, body: Div, cx: &App) -> gpui::AnyElement {
    if page::entrances_blocked(cx) {
        return body.into_any_element();
    }
    body.relative()
        .with_animation(
            SharedString::from(format!("profiles-enter-{kind}")),
            Animation::new(theme::DURATION_SLOW).with_easing(theme::ease_out()),
            |body, t| body.opacity(t).top(px(12.0 * (1.0 - t))),
        )
        .into_any_element()
}

impl Render for WhoIsWatching {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let p = theme::palette();
        let mut corner_button = None;
        let (kind, body) = if let Some(pin) = &self.pin {
            corner_button = Some(corner(
                Button::new("profiles.back", t!("profilePicker:pin.back"))
                    .variant(ButtonVariant::Soft)
                    .icon(Icon::ArrowLeft)
                    .on_click(cx.listener(|view, _, _, cx| view.back(cx))),
            ));
            let pad = pin_pad(
                PinPadProps {
                    tile: &pin.tile,
                    entry: &pin.entry,
                    message: pin.message.clone(),
                    refusals: pin.refusals,
                },
                |digit| Box::new(cx.listener(move |view, _, _, cx| view.digit(digit, cx))),
                Box::new(cx.listener(|view, _, _, cx| view.erase(cx))),
                window,
            );
            ("pin", div().child(pad))
        } else {
            match self.listing.state() {
                Loadable::Loading => ("loading", splash()),
                // Le serveur ne répond pas : l'écran le dit, jamais une rangée de profils inertes.
                _ if self.server_unreachable() => {
                    if self.can_cancel() {
                        corner_button = Some(corner(
                            Button::new("profiles.cancel", t!("profilePicker:switcher.cancel"))
                                .variant(ButtonVariant::Soft)
                                .icon(Icon::X)
                                .on_click(cx.listener(|view, _, _, cx| view.cancel(cx))),
                        ));
                    }
                    ("unreachable", self.unreachable_screen(window, cx))
                }
                Loadable::Failed(_) => ("error", self.failure(window, cx)),
                Loadable::Ready(listing) => {
                    if self.can_cancel() {
                        corner_button = Some(corner(
                            Button::new("profiles.cancel", t!("profilePicker:switcher.cancel"))
                                .variant(ButtonVariant::Soft)
                                .icon(Icon::X)
                                .disabled(self.entering.is_some())
                                .on_click(cx.listener(|view, _, _, cx| view.cancel(cx))),
                        ));
                    }
                    let listing = listing.clone();
                    ("picker", self.picker(&listing, window, cx))
                }
            }
        };
        div()
            .id("profiles-screen")
            .track_focus(&self.focus)
            .on_key_down(cx.listener(|view, event, _, cx| view.key_down(event, cx)))
            // Cet écran ne défile pas : il n'a pas de barre de défilement dans la référence et
            // se centre dans TOUTE la fenêtre — il recouvre la gouttière que la coquille réserve.
            .h_full()
            .w(window.viewport_size().width)
            .relative()
            .bg(p.surface_0)
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .px(px(24.0))
            .py(px(64.0))
            .child(entrance(kind, body, cx))
            .children(corner_button)
    }
}
