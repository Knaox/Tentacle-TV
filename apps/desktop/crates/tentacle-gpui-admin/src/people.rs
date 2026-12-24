//! Les briques « personnes » de l'administration : le visage d'un compte.
use gpui::{Div, FontWeight, ParentElement, SharedString, Styled, div, px, size};
use tentacle_gpui_kit::images::{ImageBox, Placeholder};
use tentacle_gpui_kit::theme;

/// Le visage d'un compte connu par son nom : sa photo quand l'administration l'a lue (`faces`), sinon
/// l'initiale.
pub fn face(name: &str, diameter: f32) -> Div {
    user_avatar(name, crate::faces::photo(name).as_deref(), diameter)
}

/// L'initiale d'un compte dans son rond (`UserAvatar` sans photo) : `--surface-2` voilé de l'accent à
/// 16 %, la lettre à l'accent, grasse, aux 42 % du diamètre.
pub fn initial_avatar(name: &str, size: f32) -> Div {
    let p = theme::palette();
    let letter = name
        .chars()
        .find(|c| c.is_alphanumeric())
        .map(|c| c.to_uppercase().to_string())
        .unwrap_or_default();
    let mut veil = p.accent;
    veil.a = 0.16;
    div()
        .size(px(size))
        .flex_none()
        .rounded(theme::RADIUS_PILL)
        .bg(p.surface_2)
        .child(
            div()
                .size_full()
                .flex()
                .items_center()
                .justify_center()
                .rounded(theme::RADIUS_PILL)
                .bg(veil)
                .text_size(px((size * 0.42).round()))
                .font_weight(FontWeight::BOLD)
                .text_color(p.accent)
                .child(letter),
        )
}

/// L'avatar d'un compte (`UserAvatar.tsx`) : sa photo de Jellyfin par-dessus l'initiale, qui reste
/// en repli si l'image ne vient pas (un compte sans photo, une adresse en échec).
pub fn user_avatar(name: &str, photo: Option<&str>, diameter: f32) -> Div {
    let face = initial_avatar(name, diameter);
    let Some(photo) = photo else { return face };
    face.relative().child(
        div().absolute().inset_0().child(
            ImageBox::new(SharedString::from(photo.to_owned()), Some(photo.to_owned()))
                .display_size(size(px(diameter), px(diameter)))
                .rounded(px(diameter / 2.0))
                .placeholder(Placeholder::None),
        ),
    )
}
