//! L'INCRUSTATION de la lecture de groupe, posée sur le lecteur quand il joue le titre de la salle : les avatars
//! des membres en haut à droite (anneau d'état ; ils suivent les commandes du lecteur). L'attente (« En attente de
//! X… ») est un avis (`notices.rs`). Du graphite et du blanc, quel que soit le thème.
use gpui::{AnyElement, App, Entity, IntoElement, ParentElement, Rgba, Styled, Window, div, px};
use tentacle_client::{WtMemberStatus, WtSessionView};
use tentacle_gpui_kit::{notice, page, playback, route, theme};

use super::{Seat, rows};

/// L'encre des capsules du lecteur.
fn ink() -> Rgba {
    theme::hex_alpha(0x18181B, 0.78)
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

/// La séance qui se joue sur ce lecteur, tant que ses commandes sont là.
fn playing(seat: &Entity<Seat>, cx: &App) -> Option<WtSessionView> {
    let path = route::current(cx).path;
    let item = path.strip_prefix("/watch/")?;
    let view = seat.read(cx).view.clone()?;
    let ours = view.room.as_ref()?.item_id.as_deref() == Some(item);
    (ours && playback::player_controls_visible()).then_some(view)
}

/// Le calque : seulement sur le lecteur qui joue le titre de la salle. Sans geste : la souris passe au travers.
pub(super) fn layer(seat: &Entity<Seat>, window: &mut Window, cx: &mut App) -> Option<AnyElement> {
    let view = playing(seat, cx);
    // Les avis viennent dans ce coin : ils passent sous les visages.
    notice::film_corner_taken(view.is_some(), cx);
    let faces = members(&view?, window);
    Some(div().absolute().inset_0().child(faces).into_any_element())
}
