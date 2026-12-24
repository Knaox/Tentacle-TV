//! Le RENDU de « Qui regarde ? » (`.who`) : les profils bord à bord, en pleine hauteur ; par-dessus, les
//! gestes de l'écran (« Gérer les profils », « Annuler »), l'avis, « Ne plus proposer ». Ou le code PIN,
//! l'attente, le refus, le serveur injoignable.
use gpui::{
    Animation, AnimationExt, AnyElement, App, Context, Div, IntoElement, ParentElement, Pixels, Render, ScrollEvent,
    SharedString, Styled, Window, div, prelude::*, px,
};
use tentacle_gpui_kit::components::{Button, ButtonVariant, SEA, TitleSize, great_mascot, spinner, title};
use tentacle_gpui_kit::engine::Loadable;
use tentacle_gpui_kit::wheel::HorizontalTrack as _;
use tentacle_gpui_kit::{Icon, first_screen, page, t, theme};

use super::column::{ColumnProps, profile_column};
use super::model::Listing;
use super::pin_pad::{DIGITS, PinPadProps, Press, pin_screen};
use super::portrait::{Opens, Room};
use super::screen::WhoIsWatching;
use super::strips;
use crate::auth::{form_width, halves, lead};

/// `.who span { bottom: 44px }`, et ce que la case « Ne plus proposer » y ajoute.
pub(super) const NAME_BOTTOM: f32 = 40.0;
const STAY_ROOM: f32 = 58.0;
/// La ligne sous le nom (« Invité »), et son écart : le nom choisi la perd.
const CAPTION: f32 = 28.0;
/// Le haut des gestes ; à gauche, ils commencent après les feux de macOS.
const TOP: f32 = 18.0;

/// L'attente : l'anneau et sa phrase.
fn splash() -> Div {
    let p = theme::palette();
    div()
        .absolute()
        .inset_0()
        .flex()
        .flex_col()
        .items_center()
        .justify_center()
        .gap(px(16.0))
        .text_size(px(15.0))
        .line_height(px(22.0))
        .text_color(p.text_tertiary)
        .child(spinner("profiles-splash", px(32.0), p.accent))
        .child(t!("profilePicker:loading"))
}

impl WhoIsWatching {
    /// La rangée des profils, sur toute la fenêtre.
    fn columns(&mut self, listing: &Listing, window: &mut Window, cx: &mut Context<Self>) -> Div {
        let viewport = window.viewport_size();
        let (room, height) = (f32::from(viewport.width), f32::from(viewport.height));
        let count = listing.tiles.len();
        let widths = self.widths_now(count, room, window);
        let total: f32 = widths.iter().sum();
        let place = Room {
            picture: px(strips::picture_width(count, room, height)),
            height: viewport.height,
            column: px(strips::narrow_shown(count, room).min(height)),
            opens: None,
        };
        let bottom = NAME_BOTTOM + if self.stay_shown().is_some() { STAY_ROOM } else { 0.0 };
        let entering = self.entering.clone();
        let mut columns = Vec::with_capacity(count);
        for (index, (tile, edge)) in listing.tiles.iter().zip(strips::edges(&widths)).enumerate() {
            // Le profil choisi s'ouvre jusqu'à être l'écran d'arrivée : même initiale, même nom au même endroit.
            let chosen = entering.as_deref() == Some(tile.id.as_str());
            let part = if chosen { self.opening_part() } else { 0.0 };
            let opens = chosen.then(|| Opens {
                part,
                left: px(edge.0) + self.strip.offset().x,
                width: px(edge.1),
                full: px(room.min(height)),
            });
            let lost = if tile.caption.is_some() { CAPTION } else { 0.0 };
            let foot = bottom + (NAME_BOTTOM - bottom) * part + lost * (1.0 - part);
            let quiet = chosen.then(|| super::curtain::quiet(tile.clone()));
            columns.push(profile_column(
                ColumnProps {
                    tile: quiet.as_ref().unwrap_or(tile),
                    index,
                    edge,
                    room: Room { opens, ..place },
                    foot: if chosen { foot } else { bottom },
                    opening: self.spinning && entering.as_deref() == Some(tile.id.as_str()),
                    disabled: entering.is_some(),
                },
                cx.listener(move |view, _, _, cx| view.pick(index, cx)),
                cx.listener(move |view, on: &bool, _, cx| view.hover(index, *on, cx)),
                window,
                cx,
            ));
        }
        div().absolute().inset_0().child(
            div()
                .id("profiles-strip")
                .size_full()
                .horizontal_track()
                .track_scroll(&self.strip)
                // Rien ne défile de haut en bas ici : la molette d'une souris fait avancer la rangée.
                .on_scroll(cx.listener(|view, event: &ScrollEvent, window, cx| {
                    let delta = event.delta.pixel_delta(window.line_height());
                    if delta.y.abs() > delta.x.abs() {
                        view.slide_strip(delta.y, cx);
                    }
                }))
                .child(div().relative().h_full().w(px(total.max(room))).children(columns)),
        )
    }

    /// La rangée avance de tant, sans dépasser ses bouts.
    fn slide_strip(&self, by: Pixels, cx: &mut Context<Self>) {
        let mut offset = self.strip.offset();
        offset.x = (offset.x + by).clamp(-self.strip.max_offset().x, px(0.0));
        self.strip.set_offset(offset);
        cx.notify();
    }

    /// Le profil du clavier reste sous les yeux quand la rangée défile.
    pub(super) fn show_focused(&self) {
        let room = f32::from(self.strip.bounds().size.width);
        let count = self.listing.get().map_or(0, |listing| listing.tiles.len());
        let edges = strips::edges(&strips::widths(count, strips::Focus::Lit(self.focused), room));
        let Some((left, width)) = edges.get(self.focused).copied() else {
            return;
        };
        let mut offset = self.strip.offset();
        let shown = -f32::from(offset.x);
        let wanted = shown.min(left).max(left + width - room);
        offset.x = px(-wanted.max(0.0));
        self.strip.set_offset(offset);
    }

    /// Ce qui se dit par-dessus : « Ouverture du profil… », ou le refus du dernier choix.
    fn notice(&self, listing: &Listing) -> Option<Div> {
        let opening = self.entering.as_ref().filter(|_| self.slow_opening);
        let text: SharedString = match opening.and_then(|id| listing.tiles.iter().find(|tile| &tile.id == id)) {
            Some(tile) => t!("profilePicker:opening", name = tile.name).into(),
            None => self.notice.clone()?,
        };
        let p = theme::palette_of(theme::ThemeMode::Dark);
        Some(
            div()
                .absolute()
                .top(px(TOP))
                .left_0()
                .right_0()
                .flex()
                .justify_center()
                .child(
                    div()
                        .max_w(px(520.0))
                        .px(px(20.0))
                        .py(px(11.0))
                        .rounded(px(22.0))
                        .bg(gpui::Rgba { a: 0.86, ..p.surface_1 })
                        .text_size(px(15.0))
                        .line_height(px(22.0))
                        .font_weight(theme::WEIGHT_MEDIUM)
                        .text_color(p.text_primary)
                        .text_center()
                        .child(text),
                ),
        )
    }

    fn picker(&mut self, listing: &Listing, window: &mut Window, cx: &mut Context<Self>) -> Div {
        let entering = self.entering.is_some();
        let stay = self.stay_shown().filter(|_| !entering);
        let manage = (listing.manager.is_some() && !entering).then(|| {
            corner_left(window).child(
                Button::new("profiles.manage", t!("profilePicker:manageProfiles"))
                    .variant(ButtonVariant::OnMedia)
                    .icon(Icon::UserGear)
                    .on_click(cx.listener(|view, _, _, cx| view.manage(cx))),
            )
        });
        let columns = self.columns(listing, window, cx);
        div()
            .absolute()
            .inset_0()
            .child(columns)
            .children(manage)
            .children((self.can_cancel() && !entering).then(|| self.cancel_button(ButtonVariant::OnMedia, cx)))
            .children(self.notice(listing))
            .children(stay.map(|checked| self.stay_toggle(checked, cx)))
    }

    fn cancel_button(&self, variant: ButtonVariant, cx: &mut Context<Self>) -> Div {
        div().absolute().right(px(20.0)).top(px(TOP)).child(
            Button::new("profiles.cancel", t!("profilePicker:switcher.cancel"))
                .variant(variant)
                .icon(Icon::X)
                .on_click(cx.listener(|view, _, _, cx| view.cancel(cx))),
        )
    }

    fn failure(&self, window: &mut Window, cx: &mut Context<Self>) -> Div {
        let left = div()
            .flex()
            .flex_col()
            .gap(px(16.0))
            .child(
                title(t!("profilePicker:whoIsWatching"), TitleSize::D1)
                    .max_width(form_width(window))
                    .lines(3),
            )
            .child(lead(t!("profilePicker:loadFailed")))
            .child(
                div().mt(px(8.0)).flex().child(
                    Button::new("profiles.retry", t!("profilePicker:retry"))
                        .variant(ButtonVariant::Solid)
                        .size(tentacle_gpui_kit::components::ButtonSize::Large)
                        .on_click(cx.listener(|view, _, _, cx| view.reload(cx))),
                ),
            );
        halves("profiles-failed", left, great_mascot().dimmed(true), window, cx)
    }
}

fn corner_left(window: &Window) -> Div {
    let left = page::lights(window).width.max(px(12.0)) + px(12.0);
    div().absolute().left(left).top(px(TOP))
}

/// L'arrivée d'un écran : un fondu, rejoué à chaque changement (les profils, le code, l'attente).
fn entrance(kind: &'static str, body: Div, cx: &App) -> AnyElement {
    if page::entrances_blocked(cx) {
        return body.into_any_element();
    }
    body.with_animation(
        SharedString::from(format!("profiles-enter-{kind}")),
        Animation::new(theme::DURATION_BASE).with_easing(theme::ease_out()),
        |body, t| body.opacity(t),
    )
    .into_any_element()
}

impl Render for WhoIsWatching {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        self.pick_wanted(window, cx);
        // L'écran de l'ouverture est une page : ses lumières suivent (le large d'une panne, sinon le thème).
        if !self.overlay {
            let sea = self.pin.is_none() && !self.listing.is_loading() && self.server_unreachable();
            theme::film::show_skin(if sea { SEA } else { theme::live::theme() }, cx);
        }
        if !self.listing.is_loading() {
            first_screen::report_ready(super::PATH);
        }
        let (kind, body) = if let Some(pin) = &self.pin {
            let digits = DIGITS
                .into_iter()
                .map(|digit| -> Press { Box::new(cx.listener(move |view, _, _, cx| view.digit(digit, cx))) })
                .collect();
            let erase: Press = Box::new(cx.listener(|view, _, _, cx| view.erase(cx)));
            let back: Press = Box::new(cx.listener(|view, _, _, cx| view.back(cx)));
            let pad = pin_screen(
                PinPadProps {
                    tile: &pin.tile,
                    entry: &pin.entry,
                    message: pin.message.clone(),
                    refusals: pin.refusals,
                },
                digits,
                erase,
                back,
                window,
                cx,
            );
            ("pin", pad)
        } else {
            match self.listing.state() {
                Loadable::Loading => ("loading", splash()),
                // Le serveur ne répond pas : l'écran le dit, jamais une rangée de profils inertes.
                _ if self.server_unreachable() => {
                    let cancel = self.can_cancel().then(|| self.cancel_button(ButtonVariant::Soft, cx));
                    ("unreachable", self.unreachable_screen(window, cx).children(cancel))
                }
                Loadable::Failed(_) => ("error", self.failure(window, cx)),
                Loadable::Ready(listing) => {
                    let listing = listing.clone();
                    ("picker", self.picker(&listing, window, cx))
                }
            }
        };
        div()
            .id("profiles-screen")
            .track_focus(&self.focus)
            .on_key_down(cx.listener(|view, event, _, cx| view.key_down(event, cx)))
            // Tout l'écran, gouttière de défilement comprise : rien ne défile ici de haut en bas.
            .size_full()
            .min_w(window.viewport_size().width)
            // La barre de défilement de la page d'avant ne reste pas au bord.
            .track_scroll(&page::scroll(cx))
            .relative()
            .overflow_hidden()
            .child(entrance(kind, body, cx))
    }
}
