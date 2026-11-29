//! Ce que « Pour vous » DIT quand ses recommandations ne sont pas toutes là — `Recommendations.tsx`
//! (les écrans entiers), `RecoTmdbOff.tsx` (pas de clé TMDB), `RecoStatusBanner.tsx` (UN bandeau
//! d'état à la fois, le premier vrai gagne : c'est le moteur qui le choisit, `RecoBanner`).
//! Un constat, jamais une alerte : ni couleur d'avertissement, ni reproche.
use gpui::{AnyElement, Div, SharedString, Stateful, Window, div, prelude::*, px};
use tentacle_client::{RecoBanner, RecoPageView};
use tentacle_gpui_kit::icons::{Icon, icon};
use tentacle_gpui_kit::theme::{self, TextScaleExt, WEIGHT_BOLD, WEIGHT_MEDIUM};
use tentacle_gpui_kit::{bench, i18n, route};

/// La cible du bouton de l'administrateur (`ADMIN_TMDB_KEY_PATH`).
const ADMIN_TMDB_KEY_PATH: &str = "/admin/metadata#tmdb";
const PERSONALIZATION_PATH: &str = "/settings/personalization";

/// Le titre de la page (`text-2xl font-bold`).
pub fn page_title() -> Div {
    div()
        .text_scale(theme::TEXT_2XL)
        .font_weight(WEIGHT_BOLD)
        .text_color(theme::palette().text_primary)
        .child(i18n::tr("reco:pageTitle"))
}

/// L'en-tête compact (`row-gutter pb-2 pt-8`) : la page n'a rien de personnel à mettre à la une.
pub fn compact_header() -> Div {
    div()
        .px(theme::ROW_GUTTER_DESKTOP)
        .pt(px(32.0))
        .pb(px(8.0))
        .child(page_title())
}

/// Un bouton-lien du gabarit `cta-primary` (pilule, filet, `font-medium`) ; `py` : sa marge.
fn cta(id: &'static str, label: String, py: f32, path: &'static str) -> Stateful<Div> {
    cta_shape(id, label, py).on_click(move |_, _, cx| route::navigate(path, cx))
}

/// La forme du bouton, sans son geste.
fn cta_shape(id: &'static str, label: String, py: f32) -> Stateful<Div> {
    let p = theme::palette();
    div()
        .id(id)
        .children(bench::probe(id))
        .flex_none()
        .px(px(16.0))
        .py(px(py))
        .rounded(theme::RADIUS_PILL)
        .border_1()
        .border_color(p.cta_primary_border)
        .bg(p.cta_primary_bg)
        .hover(|style| style.bg(p.cta_primary_bg_hover))
        .text_size(px(14.0))
        .line_height(px(20.0))
        .font_weight(WEIGHT_MEDIUM)
        .text_color(p.cta_primary_fg)
        .cursor_pointer()
        .child(label)
}

/// `RecoTmdbOff` : les recommandations ne sont pas activées (pas de clé TMDB) ; le bouton vers la
/// clé pour un administrateur en session personnelle, la phrase « qui peut les activer » sinon.
pub fn tmdb_off(can_set: bool) -> Div {
    let p = theme::palette();
    let hint = if can_set {
        "reco:tmdbOffAdminHint"
    } else {
        "reco:tmdbOffMemberHint"
    };
    div()
        .flex()
        .flex_wrap()
        .items_center()
        .gap_x(px(16.0))
        .gap_y(px(12.0))
        .px(px(16.0))
        .py(px(12.0))
        .rounded(px(12.0))
        .border_1()
        .border_color(p.border_subtle)
        .bg(p.fill_faint)
        .children(bench::probe("reco.tmdbOff"))
        .child(div().flex_none().child(icon(Icon::Sparkle, px(18.0), p.text_tertiary)))
        .child(
            div()
                .flex_1()
                .min_w(px(240.0))
                .text_size(px(14.0))
                .line_height(px(20.0))
                .child(div().text_color(p.text_primary).child(i18n::tr("reco:tmdbOffText")))
                .child(div().mt(px(2.0)).text_color(p.text_secondary).child(i18n::tr(hint))),
        )
        .children(can_set.then(|| cta("reco.tmdbOffCta", i18n::tr("reco:tmdbOffCta"), 8.0, ADMIN_TMDB_KEY_PATH)))
}

/// L'écran entier quand il n'y a RIEN à montrer : le titre et le constat, centrés dans 60 % de la
/// fenêtre (`min-h-[60vh] justify-center`) — pas de clé TMDB, ou la personnalisation coupée.
pub fn full_screen(view: &RecoPageView, window: &Window) -> Option<AnyElement> {
    if !view.rows.is_empty() {
        return None;
    }
    let p = theme::palette();
    let frame = || {
        div()
            .min_h((window.viewport_size().height - theme::BAND_HEIGHT) * 0.6)
            .flex()
            .flex_col()
            .justify_center()
            .px(theme::ROW_GUTTER_DESKTOP)
            .child(page_title())
    };
    if !view.tmdb_configured {
        return Some(
            frame()
                .child(
                    div()
                        .mt(px(16.0))
                        .max_w(px(672.0))
                        .child(tmdb_off(view.can_set_tmdb_key)),
                )
                .into_any_element(),
        );
    }
    if view.state.as_deref() == Some("disabled") {
        let body = div()
            .mt(px(12.0))
            .max_w(px(576.0))
            .text_scale(theme::TEXT_BASE)
            .text_color(p.text_secondary)
            .child(i18n::tr("reco:disabledBody"));
        let action = div().flex().mt(px(20.0)).child(
            cta(
                "reco.disabledCta",
                i18n::tr("reco:disabledCta"),
                10.0,
                PERSONALIZATION_PATH,
            )
            .font_weight(theme::WEIGHT_SEMIBOLD)
            .px(px(20.0))
            .text_size(px(16.0))
            .line_height(px(24.0)),
        );
        return Some(frame().items_start().child(body).child(action).into_any_element());
    }
    None
}

/// Une phrase discrète (`row-gutter mb-6 text-sm text-content-tertiary`).
fn hint(key: &str) -> Div {
    div()
        .px(theme::ROW_GUTTER_DESKTOP)
        .mb(px(24.0))
        .text_size(px(14.0))
        .line_height(px(20.0))
        .text_color(theme::palette().text_tertiary)
        .child(i18n::tr(key))
}

/// Un bloc à geste (`rounded-tile bg-surface-2`), sa phrase et son bouton.
fn actionable(text: &str, action: Stateful<Div>) -> Div {
    let p = theme::palette();
    div().px(theme::ROW_GUTTER_DESKTOP).mb(px(24.0)).child(
        div()
            .flex()
            .flex_wrap()
            .items_center()
            .gap_x(px(16.0))
            .gap_y(px(8.0))
            .px(px(16.0))
            .py(px(12.0))
            .rounded(theme::RADIUS_XL)
            .bg(p.surface_2)
            .child(
                div()
                    .flex_1()
                    .text_size(px(14.0))
                    .line_height(px(20.0))
                    .text_color(p.text_secondary)
                    .child(SharedString::from(i18n::tr(text))),
            )
            .child(action),
    )
}

/// `RecoStatusBanner` : le bandeau d'état de la page servie, au-dessus des rangées.
pub fn status_banner(view: &RecoPageView, cx: &mut gpui::Context<super::RecoPage>) -> Option<Div> {
    Some(match view.banner? {
        RecoBanner::TmdbOff => div()
            .px(theme::ROW_GUTTER_DESKTOP)
            .mb(px(24.0))
            .child(tmdb_off(view.can_set_tmdb_key)),
        RecoBanner::Disabled => actionable(
            "reco:disabledBanner",
            cta(
                "reco.disabledBannerCta",
                i18n::tr("reco:disabledBannerCta"),
                6.0,
                PERSONALIZATION_PATH,
            ),
        ),
        // « Choisir des titres » rouvre le démarrage à froid (`cold`).
        RecoBanner::Cold => actionable(
            "reco:coldBannerHint",
            super::cold::reopen(cta_shape("reco.coldBannerCta", i18n::tr("reco:coldBannerCta"), 6.0), cx),
        ),
        RecoBanner::Generating => hint("reco:generatingHint"),
        RecoBanner::Exploring => hint("reco:exploringHint"),
        RecoBanner::Warming => hint("reco:warmingHint"),
        RecoBanner::Preliminary => hint("reco:preliminaryHint"),
    })
}

/// La forme de la page à la toute première visite (`RecoPageSkeleton`) : la une, trois rangées.
pub fn page_skeleton(window: &mut gpui::Window) -> gpui::AnyElement {
    use tentacle_gpui_kit::cards::CardShape;
    use tentacle_gpui_kit::cards::sizes::CardSize;
    let page_width = f32::from(tentacle_gpui_kit::rail::page_width(window));
    let frame = crate::home::hero::stage::frame_size(window);
    div()
        .min_h(window.viewport_size().height)
        .pb(px(80.0))
        .child(div().pt(px(24.0)).pb(px(40.0)).px(theme::ROW_GUTTER_DESKTOP).child(
            tentacle_gpui_kit::components::skeleton("reco-hero", frame.width, frame.height, px(20.0)),
        ))
        .children((0..3).map(|index| {
            tentacle_gpui_kit::rail::row_skeleton(
                &format!("reco-{index}"),
                CardShape::Poster,
                CardSize::Medium,
                page_width,
            )
        }))
        .into_any_element()
}
