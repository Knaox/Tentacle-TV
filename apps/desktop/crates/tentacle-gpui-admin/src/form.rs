//! Les briques de formulaire des pages : la pastille « Tout le serveur », l'étiquette d'un champ,
//! le surtitre, la section à en-tête riche (`AdminSection` avec `scope` et `badges`).
use gpui::{Div, FontWeight, InteractiveElement, ParentElement, SharedString, Styled, div, prelude::FluentBuilder, px};
use tentacle_gpui_kit::components;
use tentacle_gpui_kit::components::Titled as _;
use tentacle_gpui_kit::theme;
use tentacle_gpui_kit::{Icon, icon};

/// La portée « Tout le serveur », discrète comme dans les réglages : un signe et un mot (12 / 600).
pub fn server_scope() -> Div {
    scope_badge(Icon::HardDrivesBold, "settingsMobile:scope.server")
}

/// La pastille « Par compte » (`ScopeBadge scope="user"`, `UserGear`) : ce que la carte règle vaut
/// pour le compte CHOISI seulement.
pub fn user_scope() -> Div {
    scope_badge(Icon::UserGear, "settingsMobile:scope.user")
}

fn scope_badge(glyph: Icon, key: &str) -> Div {
    let p = theme::palette();
    // Au survol, ce que la portée veut dire (`ScopeBadge` : `title={t(`scope.${scope}A11y`)}`, H-6).
    let badge = div()
        .id(SharedString::from(key.to_owned()))
        .title(tentacle_gpui_kit::t!(&format!("{key}A11y")))
        .flex_none()
        .flex()
        .items_center()
        .gap(px(5.0))
        .text_size(px(12.0))
        .line_height(px(18.0))
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(p.text_tertiary)
        .child(icon(glyph, px(13.0), p.text_tertiary))
        .child(tentacle_gpui_kit::t!(key));
    div().flex_none().child(badge)
}

/// L'étiquette d'un champ (`cls.lbl` : `mb-1.5 text-xs font-semibold text-content-tertiary`).
pub fn field_label(text: impl Into<String>) -> Div {
    div()
        .mb(px(6.0))
        .text_size(px(13.0))
        .line_height(px(19.0))
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(theme::palette().text_tertiary)
        .child(text.into())
}

/// Un intertitre discret (`.cap`), en toutes lettres.
pub fn eyebrow(text: impl Into<String>) -> Div {
    components::cap(text.into())
}

/// Une section à portée : le titre et ses étiquettes, la portée à droite, la phrase dessous, puis le corps.
pub fn scoped_section(title: String, description: Option<String>, badges: Vec<gpui::AnyElement>, body: Div) -> Div {
    crate::pan::pan()
        .child(
            div()
                .flex()
                .flex_wrap()
                .items_center()
                .gap(px(8.0))
                .child(crate::pan::heading(title))
                .children(badges)
                .child(div().ml_auto().child(server_scope())),
        )
        .children(description.map(|text| crate::pan::hint(text).mt(px(4.0)).max_w(px(640.0))))
        .child(body.pt(px(16.0)))
}
