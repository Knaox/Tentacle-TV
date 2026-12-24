//! L'INCRUSTATION de la lecture de groupe, posée sur le lecteur quand il joue le titre de la salle : les avatars
//! des membres en haut à droite (anneau d'état ; ils suivent les commandes du lecteur), et la PUCE d'attente au
//! centre en haut — « En attente de X… », « Synchronisation… » — toujours affichée : c'est elle qui dit pourquoi
//! l'image est figée. Les mots viennent du moteur. Du graphite et du blanc, quel que soit le thème.
use std::time::Duration;

use gpui::{
    Animation, AnimationExt, AnyElement, App, Entity, IntoElement, ParentElement, Rgba, Styled, Window, div, px,
};
use tentacle_client::{WtMemberStatus, WtSessionView};
use tentacle_gpui_kit::{bench, page, playback, route, theme};

use super::page::label_text;
use super::{Seat, rows};

/// L'encre des capsules du lecteur.
fn ink() -> Rgba {
    theme::hex_alpha(0x18181B, 0.78)
}

/// La puce d'attente (`absolute left-1/2 top-20`, `rounded-pill px-4 py-2`, un point qui respire, texte de 14).
fn chip(view: &WtSessionView, window: &Window) -> Option<AnyElement> {
    let label = view.waiting.as_ref()?;
    let white = theme::hex_alpha(0xFFFFFF, 1.0);
    // Un point qui respire, comme le bord du ruban : rien ne tourne sur une vidéo.
    let ring = div()
        .size(px(8.0))
        .rounded(theme::RADIUS_PILL)
        .bg(white)
        .with_animation(
            "wt-wait-dot",
            Animation::new(Duration::from_millis(2200)).repeat(),
            |dot, turn| dot.opacity(0.65 - 0.35 * (turn * std::f32::consts::TAU).cos()),
        );
    let said = label_text(label);
    let capsule = div()
        .relative()
        .flex()
        .items_center()
        .gap(px(10.0))
        .px(px(16.0))
        .py(px(8.0))
        .rounded(theme::RADIUS_PILL)
        .bg(ink())
        .text_size(px(14.0))
        .line_height(px(20.0))
        .text_color(white)
        .children(bench::probe("wt.wait"))
        .child(ring)
        .child(said);
    Some(
        div()
            .absolute()
            .top(page::lights(window).height.max(px(24.0)) + px(52.0 + 24.0))
            .left_0()
            .right_0()
            .flex()
            .justify_center()
            .child(capsule)
            .into_any_element(),
    )
}

/// Les avatars des membres, centrés sur la rangée du haut du lecteur (52 de haut, à 24 du bord ; sous les feux
/// de macOS en fenêtre), à 28 du bord droit.
fn members(view: &WtSessionView, window: &Window) -> AnyElement {
    let top = page::lights(window).height.max(px(24.0));
    let mut capsule = div()
        .absolute()
        .top(top + px(4.0))
        .right(px(28.0))
        .h(px(44.0))
        .flex()
        .items_center()
        .gap(px(8.0))
        .px(px(8.0))
        .rounded(theme::RADIUS_PILL)
        .bg(ink());
    for (row, face) in view.member_rows.iter().zip(view.member_faces.iter()) {
        let away = row.status == WtMemberStatus::Offline;
        capsule =
            capsule.child(rows::portrait(face, 28.0, rows::ring(row.status)).opacity(if away { 0.45 } else { 1.0 }));
    }
    capsule.into_any_element()
}

/// Le calque : seulement sur le lecteur qui joue le titre de la salle. Sans geste : la souris passe au travers.
pub(super) fn layer(seat: &Entity<Seat>, window: &mut Window, cx: &mut App) -> Option<AnyElement> {
    let path = route::current(cx).path;
    let item = path.strip_prefix("/watch/")?;
    let view = seat.read(cx).view.clone()?;
    if view.room.as_ref()?.item_id.as_deref() != Some(item) {
        return None;
    }
    let avatars = playback::player_controls_visible().then(|| members(&view, window));
    let chip = chip(&view, window);
    if avatars.is_none() && chip.is_none() {
        return None;
    }
    Some(
        div()
            .absolute()
            .inset_0()
            .children(avatars)
            .children(chip)
            .into_any_element(),
    )
}
