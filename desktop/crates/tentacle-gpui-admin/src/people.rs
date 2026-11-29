//! Les briques « personnes » de l'administration : l'initiale d'un compte, les onglets d'« Utilisateurs ».
use gpui::{
    App, Div, FontWeight, InteractiveElement, ParentElement, SharedString, StatefulInteractiveElement, Styled, div,
    prelude::FluentBuilder, px, size,
};
use tentacle_gpui_kit::images::{ImageBox, Placeholder};
use tentacle_gpui_kit::{Icon, icon, route, theme};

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

/// Les onglets d'« Utilisateurs » (`Comptes` · `Invitations`) : une pilule de 36, l'active sur
/// `--surface-4` en 600, l'autre sur `--fill-faint` en 500 ; passer de l'un à l'autre REMPLACE l'adresse.
pub fn users_tabs(active_invites: bool) -> Div {
    let p = theme::palette();
    let tab = |id: &'static str, glyph: Icon, label: String, on: bool, path: &'static str| {
        div()
            .id(id)
            .h(px(36.0))
            .px(px(14.0))
            .flex()
            .items_center()
            .gap(px(8.0))
            .rounded(theme::RADIUS_PILL)
            .text_size(px(14.0))
            .cursor_pointer()
            .when(on, |tab| {
                tab.bg(p.surface_4)
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(p.text_primary)
            })
            .when(!on, |tab| {
                tab.bg(p.fill_faint)
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(p.text_secondary)
                    .hover(|style| style.text_color(theme::palette().text_primary))
            })
            .child(icon(
                glyph,
                px(16.0),
                if on { p.text_primary } else { p.text_secondary },
            ))
            .child(label)
            .on_click(move |_, _, cx: &mut App| route::replace(path, cx))
    };
    div()
        .flex()
        .gap(px(8.0))
        .child(tab(
            "users-tab-accounts",
            Icon::Users,
            tentacle_gpui_kit::t!("admin:usersTabAccounts"),
            !active_invites,
            "/admin/users",
        ))
        .child(tab(
            "users-tab-invites",
            Icon::EnvelopeSimple,
            tentacle_gpui_kit::t!("admin:navInvites"),
            active_invites,
            "/admin/invites",
        ))
}
