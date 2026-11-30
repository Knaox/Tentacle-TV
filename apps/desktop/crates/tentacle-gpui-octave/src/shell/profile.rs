//! Le profil au pied du rail — `profiles/OctaveProfileButton.tsx` : la pastille (32 points, l'initiale
//! à la teinte franche sur `--surface-2` voilée d'accent), le nom, ⇕ ; son menu s'ouvre AU-DESSUS
//! (`bottom-full mb-2`, `w-64 p-1.5`, encre de menu) : l'identité en tête (pastille de 40), un filet, puis
//! « Réglages d'Octave… », et « Passer hors ligne » (`OfflineSwitchMenuItem`, le même geste que le menu du compte
//! de Tentacle : `BarAction::GoOffline`, offert en ligne hors d'un profil). Les gestes de la Famille : rapport.

use gpui::{
    AnyElement, App, Div, Global, Rgba, SharedString, deferred, div, linear_color_stop, linear_gradient, prelude::*,
    px, size,
};
use tentacle_gpui_kit::bar::{self, BarAction};
use tentacle_gpui_kit::icons::{Icon, icon};
use tentacle_gpui_kit::images::{ImageBox, Placeholder, image_id};
use tentacle_gpui_kit::theme::{self, WEIGHT_BOLD, WEIGHT_SEMIBOLD};
use tentacle_gpui_kit::{components, route, session, t};

use crate::components::fade;
use crate::paths;
use crate::theme as oc;

#[derive(Default)]
struct Open(bool);

impl Global for Open {}

fn set_open(open: bool, cx: &mut App) {
    cx.set_global(Open(open));
    fade::poke(cx);
}

/// La pastille du sujet en cours (`shellIdentity` : `FamilyAvatar` d'un profil, `UserAvatar` du
/// compte) : sa PHOTO quand elle existe (`session::account_photo`, posée par `comptes` pour le
/// compte comme pour un profil — D-48), par-dessus son initiale, qui reste en attendant. L'initiale :
/// sur la COULEUR du profil quand la Famille en donne une (`FamilyAvatar` : `profileGradient`, 135°,
/// blanc gras à 0,42 du côté — `session::account_face_stops`, REC-26), sinon sur le lavis d'accent
/// (`UserAvatar`).
fn avatar(name: &str, side: f32, photo: Option<&str>, stops: Option<(Rgba, Rgba)>) -> Div {
    let oc = oc::palette();
    let picture = photo.map(|url| {
        div().absolute().inset_0().child(
            ImageBox::new(image_id(format!("octave-profile-photo-{side}")), Some(url.to_owned()))
                .display_size(size(px(side), px(side)))
                .rounded(theme::RADIUS_PILL)
                .placeholder(Placeholder::None)
                .eager(),
        )
    });
    let initial: String = name
        .chars()
        .find(|c| c.is_alphanumeric())
        .map(|c| c.to_uppercase().collect())
        .unwrap_or_default();
    div()
        .relative()
        .flex()
        .flex_none()
        .size(px(side))
        .items_center()
        .justify_center()
        .rounded_full()
        .overflow_hidden()
        .bg(oc.base.surface_2)
        .child({
            let face = div()
                .size_full()
                .flex()
                .items_center()
                .justify_center()
                .rounded_full()
                .font_weight(WEIGHT_BOLD);
            match stops {
                Some((from, to)) => face
                    .bg(linear_gradient(
                        135.0,
                        linear_color_stop(from, 0.0),
                        linear_color_stop(to, 1.0),
                    ))
                    .text_size(px((side * 0.42).round().max(10.0)))
                    .text_color(gpui::white()),
                None => face
                    .bg(oc.accent_soft)
                    .text_size(px(side * 13.0 / 32.0))
                    .text_color(oc.accent),
            }
            .child(initial)
        })
        .children(picture)
}

/// « Passer hors ligne » : le mode manuel de l'app (Octave devient la copie de la musique gardée).
fn go_offline_row() -> gpui::Stateful<Div> {
    let oc = oc::palette();
    let p = oc.base;
    div()
        .id("octave-profile-offline")
        .flex()
        .min_h(px(44.0))
        .w_full()
        .items_center()
        .gap_3()
        .rounded(oc::RADIUS_NAV)
        .px_3()
        .text_sm()
        .text_color(p.text_primary)
        .cursor_pointer()
        .hover(move |style| style.bg(oc.hover))
        .tooltip(components::tip(t!("musicOffline:switch.goOfflineHint")))
        .child(icon(Icon::WifiSlash, px(18.0), p.text_primary))
        .child(t!("musicOffline:switch.goOffline"))
        .on_click(|_, window, cx| {
            set_open(false, cx);
            bar::run(BarAction::GoOffline, None, window, cx);
        })
}

fn menu(name: &str, photo: Option<&str>, stops: Option<(Rgba, Rgba)>, offline_row: bool) -> gpui::Stateful<Div> {
    let oc = oc::palette();
    let p = oc.base;
    let settings = div()
        .id("octave-profile-settings")
        .flex()
        .min_h(px(44.0))
        .w_full()
        .items_center()
        .gap_3()
        .rounded(oc::RADIUS_NAV)
        .px_3()
        .text_sm()
        .text_color(p.text_primary)
        .cursor_pointer()
        .hover(move |style| style.bg(oc.hover))
        .child(icon(Icon::SlidersHorizontal, px(18.0), p.text_primary))
        .child(t!("octaveShell:settings.shortcut"))
        .on_click(|_, _, cx| {
            set_open(false, cx);
            route::navigate(paths::SETTINGS, cx);
        });
    div()
        .id("octave-profile-menu")
        .occlude()
        .absolute()
        .left_0()
        .bottom(px(56.0))
        .w_64()
        .p(px(6.0))
        .rounded(theme::RADIUS_XL)
        .bg(oc.ink_menu)
        .shadow(oc::shadow_menu())
        .on_mouse_down_out(|_, _, cx| set_open(false, cx))
        .child(
            div()
                .flex()
                .items_center()
                .gap_3()
                .px_3()
                .pb_2()
                .pt(px(10.0))
                .child(avatar(name, 40.0, photo, stops))
                .child(
                    div()
                        .min_w_0()
                        .truncate()
                        .text_sm()
                        .font_weight(WEIGHT_BOLD)
                        .text_color(p.text_primary)
                        .child(name.to_owned()),
                ),
        )
        .child(div().mx_2().my_1().h(px(1.0)).bg(oc.line))
        .child(settings)
        .children(offline_row.then(go_offline_row))
}

/// Le bouton (48 points, `px-2 gap-3`, survol `--oc-hover` en fondu) et, ouvert, son menu.
pub fn profile_button(window: &mut gpui::Window, cx: &mut App) -> Option<AnyElement> {
    let name = session::view(cx)?.user_name;
    let photo = session::account_photo(cx);
    let stops = session::account_face_stops(cx);
    let oc = oc::palette();
    let p = oc.base;
    let id = SharedString::from("octave-profile");
    let reveal = fade::amount(&id, window, cx);
    let open = cx.try_global::<Open>().is_some_and(|open| open.0);
    let key = id.clone();
    let button = div()
        .id(id)
        .flex()
        .min_h(px(48.0))
        .w_full()
        .items_center()
        .gap_3()
        .rounded(oc::RADIUS_NAV)
        .px_2()
        .cursor_pointer()
        .bg(fade::over(oc.hover, reveal))
        .on_hover(move |hovered, _, cx| fade::hovered(&key, *hovered, cx))
        .tooltip(components::tip(t!("octaveShell:profile.button", name = name.clone())))
        .child(avatar(&name, 32.0, photo.as_deref(), stops))
        .child(
            div()
                .flex_1()
                .min_w_0()
                .truncate()
                .text_sm()
                .font_weight(WEIGHT_SEMIBOLD)
                .text_color(p.text_primary)
                .child(name.clone()),
        )
        .child(icon(Icon::CaretUpDown, px(16.0), p.text_tertiary))
        .on_click(move |_, _, cx| {
            let open = cx.try_global::<Open>().is_some_and(|open| open.0);
            set_open(!open, cx);
        });
    Some(
        div()
            .relative()
            .w_full()
            .child(button)
            .when(open, |root| {
                root.child(
                    deferred(menu(
                        &name,
                        photo.as_deref(),
                        stops,
                        bar::available(BarAction::GoOffline, cx),
                    ))
                    .with_priority(1),
                )
            })
            .into_any_element(),
    )
}
