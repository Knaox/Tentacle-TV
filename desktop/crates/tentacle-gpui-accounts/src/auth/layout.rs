//! `AuthLayout.tsx` : le cadre commun des écrans d'avant connexion (choix du serveur, connexion,
//! inscription, mot de passe oublié). Deux colonnes à partir de 1024 de large : la marque à
//! gauche, la carte à droite ; une seule en dessous, le logo au-dessus de la carte.
//!
//! Mesures relevées (1440 × 900) : barre de la langue (16 de haut de marge, 24 de côté), `main`
//! borné à 1152 (48 de marge, 64 d'écart, 16 en haut, 40 en bas), carte de 416 (rayon 24, 32 de
//! marge, `--glass-tint-strong`, `--elev-3`). La page fait la hauteur de la FENÊTRE sous le
//! bandeau (`min-h-dvh`) : elle défile donc de la hauteur du bandeau, comme la référence (la barre
//! de défilement est à la coquille).
use gpui::{
    Animation, AnimationExt, AnyElement, App, Div, IntoElement, ParentElement, SharedString, Styled, Window, div,
    prelude::*, px,
};
use tentacle_gpui_kit::theme::{self, TextScale};
use tentacle_gpui_kit::{page, t};

use super::language::language_toggle;
use super::mascot::mascot;
use crate::text::{tracked, tracked_line, tracked_title};

/// Sous cette largeur (`lg` de Tailwind), une seule colonne.
const TWO_COLUMNS_FROM: f32 = 1024.0;
const CARD_WIDTH: f32 = 416.0;
const CARD_PADDING: f32 = 32.0;

/// `.ui-eyebrow` : 12, 600, 0,06 em, interligne 1,2, majuscules.
const EYEBROW: TextScale = TextScale {
    weight: Some(theme::WEIGHT_SEMIBOLD),
    ..theme::TEXT_XS
};

pub struct AuthFrame {
    /// L'entrée (`fadeSlideUp`) rejoue quand cette clé change — une page neuve du web.
    pub key: &'static str,
    pub title: SharedString,
    pub subtitle: Option<SharedString>,
    /// Au-dessus du titre, dans la carte (l'avis de session expirée).
    pub header: Option<AnyElement>,
    pub body: AnyElement,
    /// Sous la carte : les liens secondaires.
    pub footer: Option<AnyElement>,
}

/// `animate-fade-slide-up` : 12 points de montée et le fondu, `--duration-slow`, `--ease-out`.
fn entrance(key: &'static str, part: &'static str, block: Div, cx: &App) -> AnyElement {
    if page::entrances_blocked(cx) {
        return block.into_any_element();
    }
    block
        .relative()
        .with_animation(
            SharedString::from(format!("auth-enter-{key}-{part}")),
            Animation::new(theme::DURATION_SLOW).with_easing(theme::ease_out()),
            |block, t| block.opacity(t).top(px(12.0 * (1.0 - t))),
        )
        .into_any_element()
}

/// La colonne de la marque : la mascotte (136), « Tentacle TV », l'accroche.
fn brand(window: &mut Window, cx: &mut App) -> Div {
    let p = theme::palette();
    div()
        .h_full()
        .flex()
        .flex_col()
        .justify_center()
        .child(mascot(px(136.0), cx))
        .child(div().mt(px(32.0)).child(tracked_line(
            t!("auth:tentacle"),
            theme::DISPLAY_2,
            p.text_primary,
            window,
        )))
        .child(
            div()
                .mt(px(16.0))
                // `max-w-[34ch]` à 18 px.
                .max_w(px(392.2))
                .text_size(px(18.0))
                .line_height(px(29.25))
                .text_color(p.text_secondary)
                .child(t!("auth:brandTagline")),
        )
}

fn card(
    frame_title: SharedString,
    subtitle: Option<SharedString>,
    header: Option<AnyElement>,
    body: AnyElement,
    window: &mut Window,
) -> Div {
    let p = theme::palette();
    div()
        .rounded(theme::RADIUS_3XL)
        .bg(p.glass_tint_strong)
        .shadow(crate::paint::css_shadow(theme::shadows().elev_3))
        .p(px(CARD_PADDING))
        .children(header)
        .child(tracked_title(
            frame_title,
            theme::HEADING_1,
            p.text_primary,
            px(CARD_WIDTH - 2.0 * CARD_PADDING),
            window,
        ))
        .children(subtitle.map(|subtitle| {
            div()
                .mt(px(6.0))
                .text_size(px(14.0))
                .line_height(px(22.75))
                .text_color(p.text_tertiary)
                .child(subtitle)
        }))
        .child(div().mt(px(24.0)).child(body))
}

/// Le cadre entier, pour la page d'une étape.
pub fn auth_layout(frame: AuthFrame, window: &mut Window, cx: &mut App) -> impl IntoElement {
    let p = theme::palette();
    let viewport = window.viewport_size();
    // La largeur de la PAGE : la fenêtre moins la gouttière de la barre de défilement.
    let wide = viewport.width - px(page::SCROLLBAR_WIDTH) >= px(TWO_COLUMNS_FROM);
    let side = px(if wide { 48.0 } else { 24.0 });
    let key = frame.key;
    let mut column = div().w_full().max_w(px(CARD_WIDTH)).flex().flex_col();
    if !wide {
        // Une seule colonne : le logo et la marque au-dessus de la carte.
        column = column.child(
            div()
                .mb(px(24.0))
                .flex()
                .flex_col()
                .items_center()
                .child(mascot(px(theme::tokens::LOGO_SIZE_LG), cx))
                .child(div().mt(px(12.0)).child(tracked(
                    t!("auth:tentacle").to_uppercase().into(),
                    TextScale {
                        line_height: px(14.4),
                        ..EYEBROW
                    },
                    px(0.72),
                    p.text_tertiary,
                    window,
                ))),
        );
    }
    column = column.child(card(frame.title, frame.subtitle, frame.header, frame.body, window));
    if let Some(footer) = frame.footer {
        column = column.child(div().mt(px(20.0)).child(footer));
    }
    let mut main = div()
        .w_full()
        .max_w(px(1152.0))
        .mx_auto()
        .flex_1()
        .flex()
        .gap(px(64.0))
        .px(side)
        .pt(px(16.0))
        .pb(px(40.0));
    main = if wide {
        main.justify_between()
            .child(
                div()
                    .flex_1()
                    .max_w(px(448.0))
                    .child(entrance(key, "brand", brand(window, cx), cx)),
            )
    } else {
        main.justify_center()
    };
    let main = main.child(
        div()
            .w_full()
            .max_w(px(CARD_WIDTH))
            .flex()
            .flex_col()
            .justify_center()
            .child(entrance(key, "card", column, cx)),
    );
    // La page est plus haute que sa fenêtre (du bandeau) : elle défile, et la coquille dessine la
    // barre de défilement dans la gouttière de 8 qu'elle réserve à droite de toute page.
    let scroll = page::scroll(cx);
    div()
        .id("auth-scroll")
        .size_full()
        .overflow_y_scroll()
        .track_scroll(&scroll)
        .bg(p.surface_0)
        .child(
            div()
                .w_full()
                .min_h(viewport.height)
                .flex()
                .flex_col()
                .child(
                    div()
                        .flex()
                        .flex_none()
                        .justify_end()
                        .px(px(24.0))
                        .pt(px(16.0))
                        .child(language_toggle(window)),
                )
                .child(main),
        )
}
