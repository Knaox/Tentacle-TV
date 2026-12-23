//! Les deux AVIS en capsule du bas de l'écran, qui ne se croisent jamais : « Groupe en cours sur un autre
//! appareil — Rejoindre ici » (masquable pour ce groupe) et « Lecture de groupe en cours — Rejoindre » (une
//! lecture réellement en cours, hors de sa page de lecture). Jamais sur un lecteur, ni dans la salle.
use gpui::{AnyElement, App, Context, IntoElement, ParentElement, Styled, Window, div, prelude::*, px};
use tentacle_client::{WatchTogetherIntent, WtSessionView};
use tentacle_gpui_kit::components::{Button, ButtonSize, ButtonVariant, IconButton};
use tentacle_gpui_kit::glass::{self, GlassSpec, GlassSurface};
use tentacle_gpui_kit::paint::frost::Grade;
use tentacle_gpui_kit::{Icon, icon, route, t, theme};

use super::Seat;
use super::page::label_text;

/// La capsule d'un avis du bas : la matière des plaques, son texte, ses gestes à droite.
pub(super) fn capsule(id: &'static str) -> GlassSurface {
    glass::surface(id, GlassSpec::surface().radius(26.0))
        .occlude()
        .relative()
        .max_w(px(640.0))
        .min_h(px(52.0))
        .flex()
        .items_center()
        .gap(px(12.0))
        .pl(px(20.0))
        .pr(px(8.0))
        .py(px(8.0))
        .plate(px(26.0), Grade::Deep)
        .shadow(theme::shadow_dropdown())
        .text_color(theme::palette().text_primary)
        .text_size(px(15.0))
        .font_weight(theme::WEIGHT_SEMIBOLD)
}

fn pill(children: Vec<AnyElement>) -> AnyElement {
    div()
        .absolute()
        .bottom(px(20.0))
        .left_0()
        .right_0()
        .flex()
        .justify_center()
        .child(capsule("wt-notice").children(children))
        .into_any_element()
}

fn elsewhere(view: &WtSessionView, seat: &Seat, cx: &mut Context<Seat>) -> Option<AnyElement> {
    let place = view.elsewhere.as_ref()?;
    if seat.elsewhere_dismissed.as_deref() == Some(place.group_id.as_str()) {
        return None;
    }
    let label = view.elsewhere_label.as_ref()?;
    let p = theme::palette();
    let group = place.group_id.clone();
    Some(pill(vec![
        icon(Icon::UsersThree, px(18.0), p.accent).into_any_element(),
        div().min_w_0().truncate().child(label_text(label)).into_any_element(),
        Button::new("wt-elsewhere-join", t!("watchTogether:elsewhereJoinHere"))
            .variant(ButtonVariant::Play)
            .size(ButtonSize::Small)
            .disabled(seat.busy)
            .on_click(cx.listener(|seat, _, _, cx| seat.ask(WatchTogetherIntent::SessionJoinHere, cx)))
            .into_any_element(),
        IconButton::new("wt-elsewhere-dismiss", Icon::X)
            .title(t!("watchTogether:elsewhereDismiss"))
            .size(ButtonSize::Small)
            .on_click(cx.listener(move |seat, _, _, cx| {
                seat.elsewhere_dismissed = Some(group.clone());
                cx.notify();
            }))
            .into_any_element(),
    ]))
}

fn group_playback(view: &WtSessionView, path: &str, cx: &mut Context<Seat>) -> Option<AnyElement> {
    let room = view.room.as_ref()?;
    let item = room.item_id.as_deref()?;
    let live = room.members.iter().any(|member| member.in_playback) || !room.waiting_for_user_ids.is_empty();
    if !live || path == format!("/watch/{item}") {
        return None;
    }
    let p = theme::palette();
    Some(pill(vec![
        div()
            .size(px(8.0))
            .flex_none()
            .rounded(theme::RADIUS_PILL)
            .bg(p.accent)
            .into_any_element(),
        div()
            .min_w_0()
            .truncate()
            .child(t!("watchTogether:groupPlaybackActive"))
            .into_any_element(),
        Button::new("wt-group-rejoin", t!("watchTogether:rejoin"))
            .variant(ButtonVariant::Play)
            .size(ButtonSize::Small)
            .on_click(cx.listener(|seat, _, _, cx| seat.ask(WatchTogetherIntent::SessionJoinPlayback, cx)))
            .into_any_element(),
    ]))
}

impl Seat {
    /// L'avis du moment, ou rien (jamais sur un lecteur).
    pub(super) fn notice(&mut self, _: &mut Window, cx: &mut Context<Self>) -> Option<AnyElement> {
        let path = route::current(cx).path;
        // Ni sur un lecteur, ni dans la salle : elle dit déjà tout ça.
        if path.starts_with("/watch/") || super::page::shown(cx) || super::before_the_app(&path) {
            return None;
        }
        let view = self.view.clone()?;
        elsewhere(&view, self, cx).or_else(|| group_playback(&view, &path, cx))
    }
}

/// Le calque des avis (au-dessus des pages, sous les avis éphémères).
pub(super) fn layer(seat: gpui::Entity<Seat>, window: &mut Window, cx: &mut App) -> Option<AnyElement> {
    seat.update(cx, |seat, cx| seat.notice(window, cx))
}
