//! « QUI REGARDE ? », dans le menu du compte : le profil ouvert, marqué, puis les autres, chacun avec son NOM ;
//! un clic l'ouvre. « Gérer » montre tout le monde, et mène aux réglages des profils. Rien ne se demande au
//! serveur ici : la zone qui tient les profils pose ce qu'elle a déjà lu (`session::set_other_faces`).
use gpui::{Div, SharedString, Stateful, WeakEntity, div, prelude::*, px};
use tentacle_gpui_kit::components::{cap, tip};
use tentacle_gpui_kit::focus::MenuFocus;
use tentacle_gpui_kit::session::ProfileFace;
use tentacle_gpui_kit::{i18n, theme};

use crate::account_face::{Look, face};
use crate::account_menu::{Click, PAD};
use crate::column::Column;
use crate::nav_places::place;

/// Les autres visages montrés ; au-delà, « Gérer » les montre tous.
const SHOWN: usize = 4;
const FACE: f32 = 44.0;

/// Un visage et son nom dessous ; `open` : celui qui regarde.
fn tile(id: SharedString, name: &str, look: Look, open: bool) -> Stateful<Div> {
    let p = theme::palette();
    let round = face(name, px(FACE), look)
        .font_family(theme::FONT_DISPLAY)
        .text_size(px(16.0));
    // L'anneau du profil ouvert, à un souffle de son visage.
    let ring = div()
        .p(px(3.0))
        .rounded(theme::RADIUS_PILL)
        .border_2()
        .border_color(if open { p.accent } else { theme::hex_alpha(0, 0.0) })
        .child(round);
    div()
        .id(id.clone())
        .relative()
        .child(place(id))
        .w(px(66.0))
        .py(px(4.0))
        .flex()
        .flex_col()
        .items_center()
        .gap(px(4.0))
        .rounded(px(14.0))
        .child(ring)
        .child(
            div()
                .w_full()
                .px(px(2.0))
                .truncate()
                .text_center()
                .text_size(px(12.0))
                .line_height(px(16.0))
                .font_weight(if open { theme::WEIGHT_650 } else { theme::WEIGHT_MEDIUM })
                .text_color(if open { p.text_primary } else { p.text_secondary })
                .child(name.to_owned()),
        )
}

pub(crate) fn section(
    name: &str,
    current: Look,
    others: Vec<ProfileFace>,
    nav: &WeakEntity<Column>,
    manage: Click,
    rows: &MenuFocus,
) -> Div {
    let p = theme::palette();
    let me =
        tile("nav-account-face-current".into(), name, current, true).tooltip(tip(i18n::tr("profilePicker:current")));
    let others = others.into_iter().take(SHOWN).map(|other| {
        let (nav, open) = (nav.clone(), other.open.clone());
        let look = Look {
            owner: other.id.to_string(),
            photo: other.photo.clone(),
            stops: Some(other.stops),
        };
        let hint = i18n::tr_with("mue:account.openProfile", &[("name", other.name.to_string())]);
        tile(
            format!("nav-account-face-{}", other.id).into(),
            &other.name,
            look,
            false,
        )
        .when_some(rows.take(), |face, focus| face.track_focus(&focus))
        .focus_visible(move |style| style.bg(p.fill_subtle))
        .cursor_pointer()
        .hover(move |style| style.bg(p.fill_subtle))
        .tooltip(tip(hint))
        .on_click(move |_, window, cx| {
            nav.update(cx, |nav, cx| nav.close_menu(cx)).ok();
            open(window, cx);
        })
    });
    let faces: Vec<_> = std::iter::once(me).chain(others).collect();
    let manage = div()
        .id("nav-account-switch-profile")
        .when_some(rows.take(), |all, focus| all.track_focus(&focus))
        .focus_visible(move |style| style.bg(p.fill_medium))
        .relative()
        .child(place("nav-account-switch-profile"))
        .h(px(28.0))
        .px(px(12.0))
        .flex()
        .items_center()
        .rounded(theme::RADIUS_PILL)
        .bg(p.fill_subtle)
        .cursor_pointer()
        .hover(move |style| style.bg(p.fill_medium))
        .text_size(px(13.0))
        .font_weight(theme::WEIGHT_SEMIBOLD)
        .text_color(p.text_primary)
        .child(i18n::tr("mue:account.manage"))
        .on_click(manage);
    div()
        .flex()
        .flex_col()
        .gap(px(6.0))
        .child(
            div()
                .flex()
                .items_center()
                .justify_between()
                .pl(px(PAD + 8.0))
                .pr(px(PAD))
                .child(cap(i18n::tr("profilePicker:whoIsWatching")))
                .child(manage),
        )
        .child(div().flex().gap(px(3.0)).px(px(PAD - 6.0)).children(faces))
}
