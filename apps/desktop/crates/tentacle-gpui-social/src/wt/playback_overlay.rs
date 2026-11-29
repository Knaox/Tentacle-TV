//! L'INCRUSTATION de la lecture de groupe (`GroupPlaybackOverlay.tsx`), posée sur le lecteur quand il
//! joue le titre de la salle : les avatars des membres en haut à droite (anneau d'état ; ils suivent
//! les commandes du lecteur), et la PUCE d'attente au centre en haut — « En attente de X… », « X met
//! en mémoire tampon… », « Synchronisation… » — toujours affichée : c'est elle qui dit pourquoi
//! l'image est figée. Les mots viennent du moteur (`SessionView.waiting`). Couleurs en dur, comme la
//! référence : posée sur la vidéo, encre des capsules du lecteur, texte blanc, quel que soit le thème.
//! Écart : l'entrée de la puce (descente de 12, fondu de 220 ms) n'est pas jouée.
use std::time::Duration;

use gpui::{
    Animation, AnimationExt, AnyElement, App, Entity, IntoElement, ParentElement, Rgba, Styled, Transformation, Window,
    div, percentage, px,
};
use tentacle_client::WtSessionView;
use tentacle_gpui_kit::{Icon, bench, i18n, icon, playback, route, theme};

use super::{Seat, rows};

/// `rgba(24, 24, 27, 0.74)` : l'encre des capsules du lecteur.
fn ink() -> Rgba {
    theme::hex_alpha(0x18181B, 0.74)
}

/// La puce d'attente (`absolute left-1/2 top-20`, `rounded-pill px-4 py-2`, anneau de 14, texte de 14).
fn chip(view: &WtSessionView) -> Option<AnyElement> {
    let label = view.waiting.as_ref()?;
    let params: Vec<(&str, String)> = label
        .params
        .iter()
        .flatten()
        .map(|(name, value)| (*name, value.as_str().map_or_else(|| value.to_string(), str::to_owned)))
        .collect();
    let white = theme::hex_alpha(0xFFFFFF, 1.0);
    let ring = icon(Icon::CircleNotch, px(14.0), white).with_animation(
        "wt-wait-ring",
        Animation::new(Duration::from_secs(1)).repeat(),
        |ring, turn| ring.with_transformation(Transformation::rotate(percentage(turn))),
    );
    let said = i18n::tr_with(&format!("watchTogether:{}", label.key), &params);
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
            .top(px(80.0))
            .left_0()
            .right_0()
            .flex()
            .justify_center()
            .child(capsule)
            .into_any_element(),
    )
}

/// Les avatars des membres (`absolute right-6 top-5 h-11 gap-1.5 px-2`, avatars de 28).
fn members(view: &WtSessionView) -> AnyElement {
    let mut capsule = div()
        .absolute()
        .top(px(20.0))
        .right(px(24.0))
        .h(px(44.0))
        .flex()
        .items_center()
        .gap(px(6.0))
        .px(px(8.0))
        .rounded(theme::RADIUS_PILL)
        .bg(ink());
    for (row, face) in view.member_rows.iter().zip(view.member_faces.iter()) {
        let status = format!("{:?}", row.status).to_lowercase();
        capsule = capsule.child(rows::avatar(face, &status, 28.0));
    }
    capsule.into_any_element()
}

/// Le calque : seulement sur le lecteur qui joue le titre de la salle. Sans geste : la souris passe au travers.
pub(super) fn layer(seat: &Entity<Seat>, _: &mut Window, cx: &mut App) -> Option<AnyElement> {
    let path = route::current(cx).path;
    let item = path.strip_prefix("/watch/")?;
    let view = seat.read(cx).view.clone()?;
    if view.room.as_ref()?.item_id.as_deref() != Some(item) {
        return None;
    }
    let avatars = playback::player_controls_visible().then(|| members(&view));
    let chip = chip(&view);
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
