//! LES PIÈCES de la page : la jauge, la vignette, les lignes de texte.
use gpui::{Div, Pixels, Rgba, SharedString, div, prelude::*, px, relative, size};
use tentacle_gpui_kit::images::{ImageBox, Placeholder};
use tentacle_gpui_kit::theme::{self, WEIGHT_650};
use tentacle_gpui_kit::{Icon, icon};

/// Une jauge fine et calme : une piste, ce qui est fait, d'une seule couleur.
pub fn gauge(share: f32, height: f32, ink: Rgba) -> Div {
    let share = share.clamp(0.0, 1.0);
    div()
        .w_full()
        .h(px(height))
        .rounded(theme::RADIUS_PILL)
        .overflow_hidden()
        .bg(theme::palette().gauge_track)
        // Un rien se voit : jamais plus étroit que ses coins ronds.
        .when(share > 0.0, |track| {
            track.child(
                div()
                    .h_full()
                    .w(relative(share))
                    .min_w(px(height))
                    .rounded(theme::RADIUS_PILL)
                    .bg(ink),
            )
        })
}

/// Une vignette ; `under` : l'image qui attend dessous (l'affiche, si le décor n'existe pas).
pub fn thumb(id: String, url: Option<String>, under: Option<String>, (w, h): (f32, f32), radius: Pixels) -> Div {
    let picture = |id: String, url: String| {
        div().absolute().inset_0().child(
            ImageBox::new(SharedString::from(id), Some(url))
                .display_size(size(px(w), px(h)))
                .placeholder(Placeholder::None)
                .rounded(radius),
        )
    };
    let under = under.filter(|under| url.as_ref() != Some(under));
    div()
        .relative()
        .flex_none()
        .w(px(w))
        .h(px(h))
        .rounded(radius)
        .bg(theme::palette().surface_3)
        // Un titre sans image garde un signe : la case n'est pas une panne.
        .child(
            div()
                .absolute()
                .inset_0()
                .flex()
                .items_center()
                .justify_center()
                .child(icon(Icon::FilmSlate, px(h * 0.34), theme::palette().text_quaternary)),
        )
        .children(under.map(|under| picture(format!("{id}-under"), under)))
        .children(url.map(|url| picture(id, url)))
}

/// Le nom d'un titre dans une ligne.
pub fn strong(text: impl Into<SharedString>, points: f32) -> Div {
    div()
        .truncate()
        .text_size(px(points))
        .line_height(px((points * 1.42).round()))
        .font_weight(WEIGHT_650)
        .text_color(theme::palette().text_primary)
        .child(text.into())
}

/// Ce qui s'en dit dessous.
pub fn quiet(text: impl Into<SharedString>, points: f32, ink: Rgba) -> Div {
    div()
        .truncate()
        .text_size(px(points))
        .line_height(px((points * 1.45).round()))
        .text_color(ink)
        .child(text.into())
}
