//! Le ROND DU COMPTE (`UserAvatarMenu.tsx`, `AccountHeader.tsx`) : la COULEUR du profil de la
//! Famille quand il en a une (`useAccountFaceColor` : dégradé à 135°, initiale blanche, halo de sa
//! teinte sombre — REC-26), sinon `NEUTRAL_FACE` — `--surface-4`, l'initiale à l'encre primaire.
//! La photo du compte, s'il en a une, reste devant. Celui du pied de la colonne (34) et celui de
//! l'en-tête du menu (56), ceux des autres profils (44) partent du même rond.
use gpui::{App, BoxShadow, Div, Pixels, Rgba, div, linear_color_stop, linear_gradient, point, prelude::*, px};
use tentacle_gpui_kit::components::{TitleSize, title};
use tentacle_gpui_kit::icons::{Icon, icon};
use tentacle_gpui_kit::images::{ImageBox, Placeholder, image_id};
use tentacle_gpui_kit::session;
use tentacle_gpui_kit::theme::{self, hex, hex_alpha};

use crate::account_menu::WIDTH;
use crate::nav_places::place;

/// La place du nom à côté du rond (un nom long rapetisse, puis se coupe).
const NAME: f32 = WIDTH - 24.0 * 2.0 - 56.0 - 14.0;

/// L'initiale du compte (`getUserInfo` : la première lettre, en capitale ; « ? » sans nom).
fn initial(name: &str) -> String {
    name.chars()
        .next()
        .map_or_else(|| "?".to_owned(), |first| first.to_uppercase().collect())
}

/// L'habit du rond : la photo (hors ligne : celle gardée sur la machine) et les deux teintes du
/// profil, posées par `comptes` (`session::account_face_stops`).
pub struct Look {
    /// À qui est ce rond : la dernière bonne image gardée est la sienne.
    pub owner: String,
    pub photo: Option<String>,
    pub stops: Option<(Rgba, Rgba)>,
}

impl Look {
    pub fn of(cx: &App) -> Self {
        Self {
            owner: "account".to_owned(),
            photo: crate::avatar_offline::photo(cx),
            stops: session::account_face_stops(cx),
        }
    }
}

/// Le rond du compte, son initiale au centre — ou la PHOTO du compte, au rayon du rond.
pub fn face(name: &str, size: Pixels, look: Look) -> Div {
    let p = theme::palette();
    let kept = format!("{}-photo-{}", look.owner, f32::from(size));
    let picture = look.photo.map(|url| {
        div().absolute().inset_0().child(
            ImageBox::new(image_id(kept.clone()), Some(url))
                .display_size(gpui::size(size, size))
                .rounded(theme::RADIUS_PILL)
                .placeholder(Placeholder::None)
                // Jamais évincée, la dernière bonne image gardée pendant un changement (I-6).
                .pinned(kept),
        )
    });
    let round = div()
        .relative()
        .size(size)
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .rounded(theme::RADIUS_PILL)
        .overflow_hidden()
        .font_weight(theme::WEIGHT_BOLD);
    let round = match look.stops {
        // `avatarRingStyleFor` : le dégradé du profil, `text-cta-brand-fg` (blanc), et le halo
        // `0 2px 12px <teinte sombre>59` (0,35).
        Some((from, to)) => round
            .bg(linear_gradient(
                135.0,
                linear_color_stop(from, 0.0),
                linear_color_stop(to, 1.0),
            ))
            .text_color(hex(0xFFFFFF))
            .shadow(vec![BoxShadow {
                color: Rgba { a: 0.35, ..from }.into(),
                offset: point(px(0.0), px(2.0)),
                blur_radius: px(12.0),
                spread_radius: px(0.0),
                inset: false,
            }]),
        None => round.bg(p.surface_4).text_color(p.text_primary),
    };
    round.child(initial(name)).children(picture)
}

/// L'en-tête (`AccountHeader`, `ProfileMenuHeader`) : le rond de 56 (au survol, le voile et
/// l'appareil photo, quand la photo peut changer), le nom, et la ligne dessous (« Changer la photo de
/// profil » ; en séance d'un profil, « Profil invité » / « Profil de la famille »).
pub fn header(name: &str, look: Look, caption: String, change_photo: Option<crate::account_menu::Click>) -> Div {
    let p = theme::palette();
    let veil = div()
        .absolute()
        .inset_0()
        .flex()
        .items_center()
        .justify_center()
        .rounded(theme::RADIUS_PILL)
        .bg(hex_alpha(0, 0.55))
        .opacity(0.0)
        .group_hover("nav-account-photo", |style| style.opacity(1.0))
        .child(icon(Icon::Camera, px(16.0), hex(0xFFFFFF)));
    let photo = face(name, px(56.0), look)
        .font_family(theme::FONT_DISPLAY)
        .text_size(px(20.0))
        .id("nav-account-photo")
        .group("nav-account-photo")
        .relative()
        .child(place("nav-account-photo"))
        // La bulle du bouton (`title` d'`AccountHeader`, H-6) : ce que le clic fait.
        .when_some(change_photo, |photo, change| {
            photo
                .cursor_pointer()
                .child(veil)
                .tooltip(tentacle_gpui_kit::components::tip(tentacle_gpui_kit::i18n::tr(
                    "profile:changePhoto",
                )))
                .on_click(change)
        });
    let shown = if name.is_empty() { "—" } else { name };
    div()
        .flex()
        .items_center()
        .gap(px(14.0))
        .px(px(24.0))
        .pt(px(22.0))
        .pb(px(14.0))
        .child(photo)
        .child(
            div()
                .flex_1()
                .min_w_0()
                .child(
                    title(shown.to_owned(), TitleSize::D3)
                        .max_width(px(NAME))
                        .color(p.text_primary),
                )
                .child(
                    div()
                        .mt(px(3.0))
                        .text_size(px(14.0))
                        .line_height(px(19.0))
                        .text_color(p.text_tertiary)
                        .child(caption),
                ),
        )
}

#[cfg(test)]
mod tests {
    use super::initial;

    #[test]
    fn the_initial_is_the_first_letter_in_capitals() {
        assert_eq!(initial("knaox"), "K");
        assert_eq!(initial("élodie"), "É");
        assert_eq!(initial(""), "?");
    }
}
