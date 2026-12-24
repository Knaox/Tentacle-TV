//! Ce que « Pour vous » DIT quand ses recommandations ne sont pas toutes là : les écrans entiers (pas de clé
//! TMDB, personnalisation coupée), UN bandeau d'état à la fois (le premier vrai gagne : c'est le moteur qui
//! le choisit, `RecoBanner`), et la forme de la page à la toute première visite.
//! Un constat, jamais une alerte : ni couleur d'avertissement, ni reproche.
use gpui::{AnyElement, Context, Div, SharedString, Window, div, prelude::*, px};
use tentacle_client::{RecoBanner, RecoPageView};
use tentacle_gpui_kit::cards::{CardShape, CardSize};
use tentacle_gpui_kit::components::{Button, ButtonSize, ButtonVariant, panel, skeleton, title};
use tentacle_gpui_kit::icons::{Icon, icon};
use tentacle_gpui_kit::theme::{self, Scope, TitleSize, scoped};
use tentacle_gpui_kit::{bench, i18n, page, rail, route};

/// La cible du bouton de l'administrateur (`ADMIN_TMDB_KEY_PATH`).
const ADMIN_TMDB_KEY_PATH: &str = "/admin/metadata#tmdb";
const PERSONALIZATION_PATH: &str = "/settings/personalization";

/// Le titre de la page, quand elle n'a rien de personnel à mettre à la une.
pub fn compact_header(window: &Window) -> Div {
    let width = page::width(window) - page::PAD_LEFT - page::PAD_RIGHT;
    div().pt(px(34.0)).pl(page::PAD_LEFT).pr(page::PAD_RIGHT).child(
        title(i18n::tr("swipe:sectionForYou"), TitleSize::D1)
            .max_width(width)
            .color(theme::palette().text_primary),
    )
}

/// Un bouton-lien (pilule de 36, filet) ; `large` : le geste d'un écran entier.
fn cta(id: &'static str, label: String, large: bool, path: &'static str) -> Button {
    Button::new(id, label)
        .variant(if large {
            ButtonVariant::Solid
        } else {
            ButtonVariant::Soft
        })
        .size(if large { ButtonSize::Medium } else { ButtonSize::Small })
        .on_click(move |_, _, cx| route::navigate(path, cx))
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
        .px(px(22.0))
        .py(px(18.0))
        .rounded(px(18.0))
        .bg(p.surface_1)
        .relative()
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
        .children(can_set.then(|| {
            cta(
                "reco.tmdbOffCta",
                i18n::tr("reco:tmdbOffCta"),
                false,
                ADMIN_TMDB_KEY_PATH,
            )
        }))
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
            .min_h(page::height(window) * 0.6)
            .flex()
            .flex_col()
            .child(compact_header(window))
    };
    // Le constat, sous le titre, aux gouttières de la page.
    let said = || div().mt(px(26.0)).pl(page::PAD_LEFT).pr(page::PAD_RIGHT);
    if !view.tmdb_configured {
        let off = div().max_w(px(720.0)).child(tmdb_off(view.can_set_tmdb_key));
        return Some(frame().child(said().child(off)).into_any_element());
    }
    if view.state.as_deref() == Some("disabled") {
        let body = div()
            .max_w(px(620.0))
            .text_size(px(16.5))
            .line_height(px(25.0))
            .text_color(p.text_secondary)
            .child(i18n::tr("reco:disabledBody"));
        let action = cta(
            "reco.disabledCta",
            i18n::tr("reco:disabledCta"),
            true,
            PERSONALIZATION_PATH,
        );
        return Some(
            frame()
                .child(said().child(body).child(div().flex().mt(px(22.0)).child(action)))
                .into_any_element(),
        );
    }
    None
}

/// Une phrase discrète, au-dessus des rangées.
fn hint(key: &str) -> Div {
    div()
        .pl(page::PAD_LEFT)
        .pr(page::PAD_RIGHT)
        .mb(px(34.0))
        .text_size(px(15.0))
        .line_height(px(22.0))
        .text_color(theme::palette().text_secondary)
        .child(i18n::tr(key))
}

/// Un panneau à geste : sa phrase et son bouton.
fn actionable(text: &str, action: Button) -> Div {
    div().pl(page::PAD_LEFT).pr(page::PAD_RIGHT).mb(px(40.0)).child(
        panel()
            .flex()
            .flex_wrap()
            .items_center()
            .gap_x(px(16.0))
            .gap_y(px(8.0))
            .px(px(22.0))
            .py(px(18.0))
            .child(
                div()
                    .flex_1()
                    .text_size(px(15.0))
                    .line_height(px(22.0))
                    .text_color(theme::palette().text_secondary)
                    .child(SharedString::from(i18n::tr(text))),
            )
            .child(action),
    )
}

/// `RecoStatusBanner` : le bandeau d'état de la page servie, au-dessus des rangées.
pub fn status_banner(view: &RecoPageView, cx: &mut gpui::Context<super::RecoPage>) -> Option<Div> {
    Some(match view.banner? {
        RecoBanner::TmdbOff => div()
            .pl(page::PAD_LEFT)
            .pr(page::PAD_RIGHT)
            .mb(px(40.0))
            .child(tmdb_off(view.can_set_tmdb_key)),
        RecoBanner::Disabled => actionable(
            "reco:disabledBanner",
            cta(
                "reco.disabledBannerCta",
                i18n::tr("reco:disabledBannerCta"),
                false,
                PERSONALIZATION_PATH,
            ),
        ),
        // « Choisir des titres » rouvre le démarrage à froid (`cold`).
        RecoBanner::Cold => actionable(
            "reco:coldBannerHint",
            super::cold::reopen(
                Button::new("reco.coldBannerCta", i18n::tr("reco:coldBannerCta")).size(ButtonSize::Small),
                cx,
            ),
        ),
        RecoBanner::Generating => hint("reco:generatingHint"),
        RecoBanner::Exploring => hint("reco:exploringHint"),
        RecoBanner::Warming => hint("reco:warmingHint"),
        RecoBanner::Preliminary => hint("reco:preliminaryHint"),
    })
}

/// La forme de la page à la toute première visite : la scène en creux, puis deux rangées.
pub fn page_skeleton(window: &mut Window, cx: &mut Context<super::RecoPage>) -> AnyElement {
    let line = f32::from(theme::title(TitleSize::D0, window).line_height);
    let at = super::scene::layout(f32::from(page::height(window)), line);
    page::scene_height(px(at.height), cx);
    let bar =
        |id: &'static str, width: f32, height: f32| skeleton(id, px(width), px(height), px(height.min(26.0) / 2.0));
    let scene = scoped(Scope::Dark, || {
        div()
            .relative()
            .w_full()
            .h(px(at.height))
            .bg(theme::palette().surface_0)
            .child(
                div()
                    .absolute()
                    .left(page::bleed() + page::PAD_LEFT)
                    .bottom(px(30.0))
                    .flex()
                    .flex_col()
                    .gap(px(18.0))
                    .child(bar("reco-wait-why", 320.0, 18.0))
                    .child(bar("reco-wait-title", 460.0, line * 0.8))
                    .child(bar("reco-wait-facts", 240.0, 16.0))
                    .child(bar("reco-wait-buttons", 330.0, 52.0)),
            )
    });
    let width = f32::from(rail::page_width(window));
    let rows =
        (0..2).map(|index| rail::row_skeleton(&format!("reco-{index}"), CardShape::Poster, CardSize::Medium, width));
    div()
        .min_h(page::height(window))
        .child(scene)
        .child(
            div()
                .pt(px(56.0))
                .pl(page::bleed())
                .pr(page::bleed_right())
                .children(rows),
        )
        .into_any_element()
}
