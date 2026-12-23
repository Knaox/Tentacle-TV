//! LES AUTRES VISAGES de la maison, en tête du menu du compte : un rond de 44 par profil, un clic l'ouvre ;
//! puis « Changer », qui montre tout le monde (« Qui regarde ? »). Rien ne se demande au serveur ici : la
//! zone qui tient les profils pose ce qu'elle a déjà lu (`session::set_other_faces`).
use gpui::{Div, WeakEntity, div, prelude::*, px};
use tentacle_gpui_kit::bar::{self, BarAction};
use tentacle_gpui_kit::components::tip;
use tentacle_gpui_kit::focus::MenuFocus;
use tentacle_gpui_kit::session::ProfileFace;
use tentacle_gpui_kit::{i18n, theme};

use crate::account_face::{Look, face};
use crate::column::Column;
use crate::nav_places::{self, place};

/// Au-delà, « Changer » les montre tous.
const SHOWN: usize = 4;

pub(crate) fn row(faces: Vec<ProfileFace>, nav: &WeakEntity<Column>, rows: &MenuFocus) -> Div {
    let p = theme::palette();
    let line = div().flex().items_center().gap(px(10.0)).px(px(24.0)).pb(px(14.0));
    let faces = faces.into_iter().take(SHOWN).map(|other| {
        let (nav, open) = (nav.clone(), other.open.clone());
        let look = Look {
            owner: other.id.to_string(),
            photo: other.photo.clone(),
            stops: Some(other.stops),
        };
        let hint = i18n::tr_with("mue:account.openProfile", &[("name", other.name.to_string())]);
        face(&other.name, px(44.0), look)
            .font_family(theme::FONT_DISPLAY)
            .text_size(px(16.0))
            .id(format!("nav-account-face-{}", other.id))
            .when_some(rows.take(), |face, focus| face.track_focus(&focus))
            .focus_visible(|style| style.shadow(tentacle_gpui_kit::focus::ring_shadow()))
            .child(place(format!("nav-account-face-{}", other.id)))
            .cursor_pointer()
            .hover(|style| style.opacity(0.82))
            .tooltip(tip(hint))
            .on_click(move |_, window, cx| {
                nav.update(cx, |nav, cx| nav.close_menu(cx)).ok();
                open(window, cx);
            })
    });
    let nav = nav.clone();
    let all = div()
        .id("nav-account-switch-profile")
        .when_some(rows.take(), |all, focus| all.track_focus(&focus))
        .focus_visible(|style| style.shadow(tentacle_gpui_kit::focus::ring_shadow()))
        .relative()
        .child(place("nav-account-switch-profile"))
        .ml_auto()
        .h(px(36.0))
        .px(px(14.0))
        .flex()
        .flex_none()
        .items_center()
        .rounded(px(18.0))
        .bg(p.fill_medium)
        .hover(move |style| style.bg(p.fill_strong))
        .cursor_pointer()
        .text_size(px(13.5))
        .line_height(px(18.0))
        .font_weight(theme::WEIGHT_650)
        .text_color(p.text_primary)
        .child(i18n::tr("mue:account.switch"))
        .on_click(move |_, window, cx| {
            nav.update(cx, |nav, cx| nav.close_menu(cx)).ok();
            bar::run(BarAction::SwitchProfile, nav_places::of("nav-avatar"), window, cx);
        });
    line.children(faces).child(all)
}
