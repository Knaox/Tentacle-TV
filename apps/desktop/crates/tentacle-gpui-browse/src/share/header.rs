//! L'EN-TÊTE d'une liste partagée — `ShareShell.tsx`, `SharedListHeader.tsx`, `ShareJoinCard.tsx`
//! (membre) du web : le fond de marque fixe, la barre du haut (« Ouvrir Tentacle TV »), la marque,
//! le surtitre au point de marque, le titre qui nomme l'auteur, le bilan (« 24 titres · 16 films ·
//! 8 séries · 2 hors du serveur ») et la promesse de lecture seule ; à droite, ce qu'un membre peut
//! faire de la liste.
use gpui::{Div, IntoElement, div, linear_color_stop, linear_gradient, prelude::*, px};
use tentacle_gpui_kit::components::{Button, ButtonSize, ButtonVariant, panel};
use tentacle_gpui_kit::theme::{self, WEIGHT_BOLD, WEIGHT_EXTRABOLD, WEIGHT_MEDIUM, WEIGHT_SEMIBOLD};
use tentacle_gpui_kit::{Icon, i18n, icon, route, t};

/// Au-delà, l'en-tête et la carte se posent côte à côte (`lg:` du web, la marge retirée).
const SIDE_BY_SIDE: f32 = 1024.0 - 96.0;

pub struct Counts {
    pub total: usize,
    pub movies: usize,
    pub series: usize,
    pub off_server: usize,
}

/// Le bilan, chaque part au pluriel juste ; une part à zéro se tait (le total jamais).
pub fn summary(counts: &Counts) -> String {
    let part = |key: &str, count: usize| i18n::tr_with(key, &[("count", count.to_string())]);
    let mut parts = vec![part("share:summaryTitles", counts.total)];
    if counts.movies > 0 {
        parts.push(part("share:summaryMovies", counts.movies));
    }
    if counts.series > 0 {
        parts.push(part("share:summarySeries", counts.series));
    }
    if counts.off_server > 0 {
        parts.push(part("share:summaryOffServer", counts.off_server));
    }
    parts.join(" · ")
}

/// Le fond de marque : un voile fixe en haut de page, peint une fois (rien d'animé).
pub fn backdrop() -> Div {
    let p = theme::palette();
    div()
        .absolute()
        .top_0()
        .left_0()
        .right_0()
        .h(px(736.0))
        .bg(linear_gradient(
            180.0,
            linear_color_stop(p.brand_soft, 0.0),
            linear_color_stop(gpui::transparent_black(), 1.0),
        ))
}

/// La barre du haut, à droite (la gauche reste aux feux de la fenêtre) : l'app s'ouvre d'ici.
pub fn top_bar() -> Div {
    div().relative().flex().justify_end().px(px(48.0)).pt(px(16.0)).child(
        Button::new("share-open-app", t!("share:openApp"))
            .variant(ButtonVariant::Soft)
            .size(ButtonSize::Medium)
            .on_click(|_, _, cx| route::navigate("/", cx)),
    )
}

fn kicker(likes: bool) -> Div {
    let p = theme::palette();
    div()
        .mt(px(24.0))
        .flex()
        .items_center()
        .gap(px(8.0))
        .child(div().size(px(6.0)).rounded_full().bg(theme::cta_brand_gradient()))
        .child(
            div()
                .text_size(px(11.0))
                .font_weight(WEIGHT_SEMIBOLD)
                .text_color(p.text_tertiary)
                .child(
                    i18n::tr(if likes {
                        "share:kickerLikes"
                    } else {
                        "share:kickerWatchlist"
                    })
                    .to_uppercase(),
                ),
        )
}

fn titles(owner: &str, likes: bool, counts: &Counts) -> Div {
    let p = theme::palette();
    let name = [("name", owner.to_owned())];
    div()
        .relative()
        .min_w_0()
        .flex_1()
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(8.0))
                .child(icon(Icon::TentacleLogo, px(28.0), p.text_primary))
                .child(
                    div()
                        .font_family(theme::FONT_DISPLAY)
                        .text_size(px(16.0))
                        .font_weight(WEIGHT_BOLD)
                        .text_color(p.text_primary)
                        .child("Tentacle TV"),
                ),
        )
        .child(kicker(likes))
        .child(
            div()
                .mt(px(8.0))
                .font_family(theme::FONT_DISPLAY)
                .text_size(px(48.0))
                .line_height(px(52.0))
                .font_weight(WEIGHT_EXTRABOLD)
                .text_color(p.text_primary)
                .child(i18n::tr_with(
                    if likes {
                        "share:titleLikes"
                    } else {
                        "share:titleWatchlist"
                    },
                    &name,
                )),
        )
        .child(
            div()
                .mt(px(12.0))
                .text_size(px(16.0))
                .font_weight(WEIGHT_MEDIUM)
                .text_color(p.text_secondary)
                .child(summary(counts)),
        )
        .child(
            div()
                .mt(px(8.0))
                .max_w(px(576.0))
                .text_size(px(14.0))
                .line_height(px(22.0))
                .text_color(p.text_tertiary)
                .child(format!(
                    "{} {}",
                    i18n::tr_with("share:readOnlyNote", &name),
                    i18n::tr("share:liveNote")
                )),
        )
}

/// `ShareJoinCard` connecté : ce qu'un membre fait de la liste.
fn member_card(likes: bool) -> Div {
    let p = theme::palette();
    panel()
        .p(px(24.0))
        .child(
            div()
                .text_size(px(16.0))
                .font_weight(WEIGHT_BOLD)
                .text_color(p.text_primary)
                .child(t!("share:memberTitle")),
        )
        .child(
            div()
                .mt(px(6.0))
                .text_size(px(14.0))
                .line_height(px(22.0))
                .text_color(p.text_tertiary)
                .child(i18n::tr(if likes {
                    "share:memberLeadLikes"
                } else {
                    "share:memberLeadWatchlist"
                })),
        )
}

pub fn header(owner: &str, likes: bool, counts: &Counts, width: f32) -> impl IntoElement {
    let side_by_side = width >= SIDE_BY_SIDE;
    let card = member_card(likes);
    div()
        .relative()
        .pt(px(8.0))
        .flex()
        .gap(px(if side_by_side { 48.0 } else { 32.0 }))
        .when(side_by_side, |row| row.items_start().justify_between())
        .when(!side_by_side, |column| column.flex_col())
        .child(titles(owner, likes, counts))
        .child(if side_by_side {
            div().flex_none().w(px(352.0)).child(card)
        } else {
            div().w_full().child(card)
        })
}
