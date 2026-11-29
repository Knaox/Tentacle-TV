//! Réglages d'Octave › « Profils » (`OctaveProfilesSettings.tsx`), le CORPS que la page d'Octave
//! demande à `settings_slot` (`octave.profiles`) — Octave pose le titre, la légende et la pastille
//! autour. Qui écoute (le rond de 40, le nom, « Profil actuel »), puis « Changer de profil » et
//! « Gérer les profils ». Les MÊMES règles que le menu du profil d'Octave (`octaveProfileMenu`) :
//! rien hors ligne, ni sans une famille d'au moins deux profils qui demande qui regarde
//! (`can_switch` de l'offre) ; « Gérer les profils » là où « Qui regarde ? » l'offre.
//!
//! Écart : CEF ouvre la petite feuille « Qui écoute ? » d'Octave ; ici, « Changer de profil » de
//! l'app (le même choix, le même code PIN).
use gpui::{
    AnyElement, App, ClickEvent, Div, IntoElement, ParentElement, Stateful, Styled, Window, div, prelude::*, px,
};
use tentacle_gpui_kit::{Icon, connectivity, icon, route, settings_slot, t, theme};

/// La page des profils d'Octave (`octavePaths.profiles`).
const OCTAVE_PROFILES: &str = "/octave/profiles";

pub(crate) fn provide(cx: &mut App) {
    settings_slot::provide(cx, "octave.profiles", |_, cx| body(cx));
}

/// Une ligne-bouton (`rowClass` : 52 de haut au moins, filet du haut, `px-5`, 14 / 500, survol
/// `--fill-subtle`), l'icône de 18 et le chevron de 16.
fn row(
    id: &'static str,
    glyph: Icon,
    label: String,
    on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> Stateful<Div> {
    let p = theme::palette();
    div()
        .id(id)
        .min_h(px(52.0))
        .w_full()
        .flex()
        .items_center()
        .gap(px(12.0))
        .border_t_1()
        .border_color(p.border_subtle)
        .px(px(20.0))
        .text_size(px(14.0))
        .font_weight(theme::WEIGHT_MEDIUM)
        .text_color(p.text_primary)
        .cursor_pointer()
        .hover(move |style| style.bg(p.fill_subtle))
        .child(icon(glyph, px(18.0), p.text_primary))
        .child(div().flex_1().child(label))
        .child(icon(Icon::CaretRight, px(16.0), p.text_tertiary))
        .on_click(on_click)
}

fn body(cx: &mut App) -> Option<AnyElement> {
    if connectivity::offline(cx) {
        return None;
    }
    let offer = super::offer::current(cx).filter(|offer| offer.can_switch)?;
    let tile = offer.current_tile.clone()?;
    let p = theme::palette();
    let identity = div()
        .flex()
        .items_center()
        .gap(px(12.0))
        .px(px(20.0))
        .py(px(16.0))
        .child(super::avatar::family_avatar(&tile, px(40.0), "octave-settings"))
        .child(
            div()
                .min_w_0()
                .child(
                    div()
                        .truncate()
                        .text_size(px(14.0))
                        .line_height(px(20.0))
                        .font_weight(theme::WEIGHT_SEMIBOLD)
                        .text_color(p.text_primary)
                        .child(tile.name.clone()),
                )
                .child(
                    div()
                        .truncate()
                        .text_size(px(12.0))
                        .line_height(px(16.0))
                        .text_color(p.text_tertiary)
                        .child(t!("octaveShell:profile.current")),
                ),
        );
    let switch = row(
        "octave-settings.profile-switch",
        Icon::UsersThree,
        t!("octaveShell:profile.switch"),
        |_, window, cx| super::open_switch(window, cx),
    );
    let manage = offer.manages.then(|| {
        row(
            "octave-settings.profile-manage",
            Icon::UserGear,
            t!("octaveShell:profile.manage"),
            |_, _, cx| route::navigate(OCTAVE_PROFILES, cx),
        )
    });
    Some(div().child(identity).child(switch).children(manage).into_any_element())
}
