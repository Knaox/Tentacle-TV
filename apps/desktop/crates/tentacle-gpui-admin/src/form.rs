//! Les briques de formulaire des pages : la pastille « Tout le serveur », l'étiquette d'un champ,
//! le surtitre, la section à en-tête riche (`AdminSection` avec `scope` et `badges`).
use gpui::{Div, FontWeight, InteractiveElement, ParentElement, SharedString, Styled, div, prelude::FluentBuilder, px};
use tentacle_gpui_kit::components;
use tentacle_gpui_kit::components::Titled as _;
use tentacle_gpui_kit::theme::{self, TextScaleExt};
use tentacle_gpui_kit::{Icon, icon};

/// La pastille de portée « Tout le serveur » (`ScopeBadge scope="server"`, `.chip`) : 24 de haut,
/// 0 × 8, rayon sm, `--fill-soft`, encre secondaire, 12 / 600, l'icône des disques en gras de 13.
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
        .h(px(24.0))
        .px(px(8.0))
        .rounded(theme::RADIUS_SM)
        .bg(p.fill_soft)
        .text_size(px(12.0))
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(p.text_secondary)
        .child(icon(glyph, px(13.0), p.text_secondary))
        .child(tentacle_gpui_kit::t!(key));
    div().flex_none().child(badge)
}

/// L'en-tête d'une `AdminSection` à portée, SANS corps (le corps est ajouté par la page) : titre et
/// pastille de portée sur une ligne, la phrase dessous ; `flush` : la liste touche les bords.
pub fn scoped_header(title: String, description: Option<String>, scope: Div, flush: bool) -> Div {
    let p = theme::palette();
    components::panel().when(flush, |panel| panel.overflow_hidden()).child(
        div()
            .px(px(20.0))
            .pt(px(20.0))
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .gap(px(8.0))
                    .child(
                        div()
                            .text_scale(theme::HEADING_3)
                            .text_color(p.text_primary)
                            .child(title),
                    )
                    .child(scope),
            )
            .when_some(description, |head, description| {
                head.child(
                    div()
                        .mt(px(4.0))
                        .max_w(px(628.0))
                        .text_size(px(14.0))
                        .line_height(px(22.75))
                        .text_color(p.text_secondary)
                        .child(description),
                )
            }),
    )
}

/// L'étiquette d'un champ (`cls.lbl` : `mb-1.5 text-xs font-semibold text-content-tertiary`).
pub fn field_label(text: impl Into<String>) -> Div {
    div()
        .mb(px(6.0))
        .text_size(px(12.0))
        .line_height(px(16.0))
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(theme::palette().text_tertiary)
        .child(text.into())
}

/// Le surtitre (`.ui-eyebrow` : 12 / 600, capitales, interlettrage 0,06 em).
pub fn eyebrow(text: impl Into<String>) -> Div {
    div()
        .text_size(px(12.0))
        .line_height(px(14.4))
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(theme::palette().text_tertiary)
        .child(tentacle_gpui_kit::components::spaced(text.into().to_uppercase(), 0.06))
}

/// Une section à en-tête riche (`AdminSection` avec `scope` et `badges`) : titre, portée, pastilles
/// sur une ligne qui se replie, la phrase dessous, puis le corps (`px-5 pb-5 pt-4`).
pub fn scoped_section(title: String, description: Option<String>, badges: Vec<gpui::AnyElement>, body: Div) -> Div {
    let p = theme::palette();
    components::panel()
        .child(
            div()
                .px(px(20.0))
                .pt(px(20.0))
                .child(
                    div()
                        .flex()
                        .flex_wrap()
                        .items_center()
                        .gap(px(8.0))
                        .child(
                            div()
                                .text_scale(theme::HEADING_3)
                                .text_color(p.text_primary)
                                .child(title),
                        )
                        .child(server_scope())
                        .children(badges),
                )
                .when_some(description, |head, description| {
                    head.child(
                        div()
                            .mt(px(4.0))
                            // `max-w-[70ch]`.
                            .max_w(px(628.0))
                            .text_size(px(14.0))
                            .line_height(px(22.75))
                            .text_color(p.text_secondary)
                            .child(description),
                    )
                }),
        )
        .child(body.px(px(20.0)).pb(px(20.0)).pt(px(16.0)))
}
