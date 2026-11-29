//! `AuthButton.tsx` : le bouton des écrans d'avant connexion — `.btn .btn-lg` (52 de haut) en
//! pleine largeur, `btn-solid` (principal) ou `btn-soft` (secondaire), son anneau d'attente.
//! `AuthTextButton` : le lien discret (`.btn .btn-ghost .btn-sm`).
//!
//! Le bouton du kit n'a ni pleine largeur ni attente : demandé (`besoins/socle.md`) ; d'ici là,
//! les mêmes règles de `buttons.css`, ici.
use std::time::Duration;

use gpui::{
    Animation, AnimationExt, App, ClickEvent, CursorStyle, ElementId, IntoElement, ParentElement, RenderOnce, Rgba,
    SharedString, Styled, Transformation, Window, div, percentage, prelude::*, px,
};
use tentacle_gpui_kit::theme;
use tentacle_gpui_kit::{Icon, bench, icon};

type Click = Box<dyn Fn(&ClickEvent, &mut Window, &mut App)>;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum AuthButtonKind {
    /// `btn-solid` : l'action principale.
    Primary,
    /// `btn-soft` : l'action secondaire.
    Secondary,
}

#[derive(IntoElement)]
pub struct AuthButton {
    id: SharedString,
    label: SharedString,
    loading_label: Option<SharedString>,
    kind: AuthButtonKind,
    loading: bool,
    disabled: bool,
    on_click: Option<Click>,
}

impl AuthButton {
    pub fn new(id: &'static str, label: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            loading_label: None,
            kind: AuthButtonKind::Primary,
            loading: false,
            disabled: false,
            on_click: None,
        }
    }

    pub fn kind(mut self, kind: AuthButtonKind) -> Self {
        self.kind = kind;
        self
    }

    /// Requête en cours : l'anneau, le libellé d'attente, le bouton désactivé.
    pub fn loading(mut self, loading: bool, label: impl Into<SharedString>) -> Self {
        self.loading = loading;
        self.loading_label = Some(label.into());
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn on_click(mut self, handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static) -> Self {
        self.on_click = Some(Box::new(handler));
        self
    }
}

/// `animate-spin` : un tour par seconde, linéaire. L'anneau : `h-4 w-4 border-2 border-current
/// border-t-transparent opacity-80`.
fn spinner(id: ElementId, color: Rgba) -> impl IntoElement {
    icon(Icon::SpinnerRing, px(16.0), color).opacity(0.8).with_animation(
        id,
        Animation::new(Duration::from_secs(1)).repeat(),
        |ring, turn| ring.with_transformation(Transformation::rotate(percentage(turn))),
    )
}

impl RenderOnce for AuthButton {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let p = theme::palette();
        let (rest, hover, ink) = match self.kind {
            AuthButtonKind::Primary => (p.cta_primary_bg, p.cta_primary_bg_hover, p.cta_primary_fg),
            AuthButtonKind::Secondary => (p.fill_soft, p.fill_strong, p.text_primary),
        };
        let label = match (self.loading, self.loading_label) {
            (true, Some(waiting)) => waiting,
            _ => self.label,
        };
        let base = div()
            .id(ElementId::Name(self.id.clone()))
            .relative()
            .children(bench::probe(self.id.to_string()))
            .w_full()
            .h(px(52.0))
            .px(px(26.0))
            .flex()
            .flex_none()
            .items_center()
            .justify_center()
            .gap(px(10.0))
            .rounded(theme::RADIUS_PILL)
            .bg(rest)
            .text_color(ink)
            .text_size(px(16.0))
            .line_height(px(16.0))
            .font_weight(theme::WEIGHT_SEMIBOLD)
            .whitespace_nowrap()
            .when(self.loading, |button| {
                button.child(spinner(ElementId::Name(format!("{}-spin", self.id).into()), ink))
            })
            .child(label);
        if self.disabled || self.loading {
            // `opacity: 0.45` du CSS vaut pour le GROUPE : le fond à 45 %, le libellé composé à
            // 45 % sur la carte (GPUI l'appliquerait au libellé PAR-DESSUS le fond déjà pâli).
            return base
                .bg(Rgba {
                    a: rest.a * 0.45,
                    ..rest
                })
                .text_color(crate::paint::blend(ink, crate::paint::card_backdrop(), 0.45))
                .cursor(CursorStyle::OperationNotAllowed);
        }
        // L'appui : GPUI n'a pas d'échelle d'élément — la hauteur suit `--press-scale`.
        let pressed = 52.0 * theme::PRESS_SCALE;
        let base = base
            .cursor_pointer()
            .hover(move |style| style.bg(hover))
            .active(move |style| style.h(px(pressed)).my(px((52.0 - pressed) / 2.0)));
        match self.on_click {
            Some(handler) => base.on_click(handler),
            None => base,
        }
    }
}

/// `AuthTextButton` : `.btn .btn-ghost .btn-sm` — 32 de haut, 13 de marge, texte de 13 ; rien au
/// repos, un voile et l'encre primaire au survol.
pub fn text_button(
    id: &'static str,
    label: impl Into<SharedString>,
    leading: Option<Icon>,
    on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> impl IntoElement {
    let p = theme::palette();
    div()
        .id(id)
        .relative()
        .children(bench::probe(id))
        .group(id)
        .h(px(32.0))
        .px(px(13.0))
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .gap(px(6.0))
        .rounded(theme::RADIUS_PILL)
        .text_size(px(13.0))
        .line_height(px(13.0))
        .font_weight(theme::WEIGHT_SEMIBOLD)
        .text_color(p.text_secondary)
        .whitespace_nowrap()
        .cursor_pointer()
        .hover(|style| style.bg(p.fill_soft).text_color(p.text_primary))
        .active(|style| style.opacity(0.94))
        .children(leading.map(|glyph| icon(glyph, px(16.0), p.text_secondary)))
        .child(label.into())
        .on_click(on_click)
}
