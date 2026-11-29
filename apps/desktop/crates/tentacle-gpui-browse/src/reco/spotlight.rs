//! « À LA UNE CE SOIR » — la tête de « Pour vous » (`RecoSpotlight.tsx`, D-17) : LA bannière de
//! l'accueil (`home::hero::stage` : cadre, halo, fond et son travelling, fondu enchaîné au
//! changement de titre, voiles), et dedans ce que la une écrit (`SpotlightContent`) — surtitre et
//! correspondance, titre, faits (année, durée, genres, note), résumé, gestes ; à droite « Ou bien »
//! (`side.rs`). Calme par construction : aucune rotation ; le fond ne change qu'au clic d'une
//! alternative. Les faits viennent de la carte du titre (`card_of`), comme la référence lit sa fiche.
use gpui::{Div, Stateful, div, prelude::*, px};
use tentacle_client::{CardModel, RecoSpotlightItem};
use tentacle_gpui_kit::theme::{self, FONT_DISPLAY, WEIGHT_BOLD, WEIGHT_MEDIUM, WEIGHT_SEMIBOLD};
use tentacle_gpui_kit::{Icon, arrival, bench, i18n, icon, route};

/// `.titre-banniere` : `clamp(1.75rem, 3.6vw, 3.25rem)`, interligne 1,02 (corps réduit de 4,5 %
/// faute d'interlettrage, comme la bannière de l'accueil).
fn title_size(viewport_width: f32) -> f32 {
    (viewport_width * 0.036).clamp(28.0, 52.0)
}

/// Le surtitre et la correspondance (`HeroEyebrow`) — D-44 : la correspondance se dit comme sur les
/// cartes de CEF (`RecoReasonText` : « · 93 % pour vous » à l'encre d'accent), plus d'aplat violet
/// (décision réversible, rapport de `parcourir`).
fn kicker(item: &RecoSpotlightItem) -> Div {
    let p = theme::palette_of(theme::ThemeMode::Dark);
    div()
        .mb(px(14.0))
        .flex()
        .flex_wrap()
        .items_center()
        .gap(px(8.0))
        .text_size(px(12.0))
        .line_height(px(16.0))
        .font_weight(WEIGHT_SEMIBOLD)
        .child(
            div()
                .text_color(p.on_media_primary)
                .child(i18n::tr("reco:spotlightKicker").to_uppercase()),
        )
        .children(item.match_percent.map(|percent| {
            div()
                .flex()
                .gap(px(8.0))
                .child(div().text_color(p.on_media_secondary).child("·"))
                .child(div().text_color(p.brand_accent).child(i18n::tr_with(
                    "reco:spotlightMatch",
                    &[("match", format!("{}", percent as i64))],
                )))
        }))
}

/// LA raison (`SpotlightContent` : l'étincelle à l'accent clair, la phrase en 16 demi-gras).
fn reason(item: &RecoSpotlightItem) -> Option<Div> {
    let p = theme::palette_of(theme::ThemeMode::Dark);
    let words = super::reason::card_words(item.why.as_ref(), item.reason.as_ref())?;
    Some(
        div()
            .mb(px(10.0))
            .flex()
            .items_start()
            .gap(px(8.0))
            .text_size(px(16.0))
            .line_height(px(24.0))
            .font_weight(WEIGHT_SEMIBOLD)
            .text_color(p.on_media_primary)
            .child(
                div()
                    .mt(px(3.0))
                    .child(icon(Icon::Sparkle, px(18.0), p.brand_accent_light)),
            )
            .child(words),
    )
}

/// Les faits : `[année, durée, genres (deux)].join("  ·  ")`, la note (étoile de la marque),
/// « À la demande » hors bibliothèque.
fn facts(item: &RecoSpotlightItem, card: Option<&CardModel>) -> Div {
    let p = theme::palette_of(theme::ThemeMode::Dark);
    let media = card.map(|card| &card.item);
    let year = item
        .year
        .map(|year| year as i64)
        .or(media.and_then(|media| media.production_year).map(i64::from));
    let genres = media
        .and_then(|media| media.genres.as_ref())
        .map(|genres| genres.iter().take(2).cloned().collect::<Vec<_>>().join(" · "))
        .filter(|genres| !genres.is_empty());
    let meta: Vec<String> = [
        year.map(|year| year.to_string()),
        card.and_then(|card| card.runtime_label.clone()),
        genres,
    ]
    .into_iter()
    .flatten()
    .collect();
    let rating = media.and_then(|media| media.community_rating).or(item.vote_average);
    div()
        .mb(px(12.0))
        .flex()
        .flex_wrap()
        .items_center()
        .gap_x(px(12.0))
        .gap_y(px(6.0))
        .text_size(px(14.0))
        .line_height(px(20.0))
        .text_color(p.on_media_secondary)
        .children((!meta.is_empty()).then(|| div().child(meta.join("  ·  "))))
        .children(rating.map(|rating| {
            div()
                .flex()
                .items_center()
                .gap(px(4.0))
                .font_weight(WEIGHT_SEMIBOLD)
                .text_color(p.on_media_primary)
                .child(icon(Icon::StarFill, px(14.0), p.brand_accent))
                .child(format!("{rating:.1}"))
        }))
        .children(item.jellyfin_item_id.is_none().then(|| {
            div()
                .px(px(10.0))
                .py(px(2.0))
                .rounded(theme::RADIUS_PILL)
                .border_1()
                .border_color(p.on_media_muted)
                .text_size(px(11.0))
                .line_height(px(16.0))
                .font_weight(WEIGHT_SEMIBOLD)
                .child(i18n::tr("reco:onDemandBadge").to_uppercase())
        }))
}

/// Une pilule de 48 (`PressableGlass` de la bannière).
fn pill(name: &'static str) -> Stateful<Div> {
    div()
        .id(name)
        .children(bench::probe(name))
        .relative()
        .flex()
        .flex_none()
        .items_center()
        .h(px(48.0))
        .rounded(theme::RADIUS_PILL)
        .text_size(px(16.0))
        .line_height(px(24.0))
        .whitespace_nowrap()
        .cursor_pointer()
}

/// Les gestes : « Lire » (un film se lance, une série ouvre sa fiche ; « Reprendre » s'il est en
/// cours), « Voir la fiche », et « Ne plus me proposer » en texte, à part.
fn actions(item: &RecoSpotlightItem, card: Option<&CardModel>, on_dismiss: impl Fn(&mut gpui::App) + 'static) -> Div {
    let p = theme::palette_of(theme::ThemeMode::Dark);
    let row = div().flex().flex_wrap().items_center().gap(px(10.0));
    let row = match item.jellyfin_item_id.clone() {
        Some(id) => {
            let play_path = match item.media_type.as_str() {
                "tv" => format!("/media/{id}"),
                _ => format!("/watch/{id}"),
            };
            let resume = item.media_type != "tv" && card.is_some_and(|card| card.progress_percent > 0.0);
            let detail_path = format!("/media/{id}");
            row.child(
                pill("reco.spotlight.play")
                    .group("spotlight-play")
                    .gap(px(10.0))
                    .px(px(28.0))
                    .font_weight(WEIGHT_BOLD)
                    .text_color(p.cta_brand_fg)
                    .bg(theme::cta_brand_gradient())
                    .shadow(theme::elev_2())
                    .child(
                        div()
                            .absolute()
                            .inset_0()
                            .rounded(theme::RADIUS_PILL)
                            .group_hover("spotlight-play", |style| style.bg(theme::hex_alpha(0x000000, 0.1))),
                    )
                    .child(icon(Icon::PlayFill, px(20.0), p.cta_brand_fg))
                    .child(i18n::tr(if resume { "cards:resume" } else { "cards:play" }))
                    .on_click({
                        let card = card.cloned();
                        let id = id.clone();
                        move |_, _, cx| {
                            // Un film : le lecteur montre aussitôt son titre et son décor (`kit::arrival`).
                            if let Some(card) = card.clone().filter(|_| play_path.starts_with("/watch/")) {
                                arrival::hand_over(cx, &id, card);
                            }
                            route::navigate(play_path.as_str(), cx)
                        }
                    }),
            )
            .child(
                pill("reco.spotlight.detail")
                    .gap(px(8.0))
                    .px(px(24.0))
                    .font_weight(WEIGHT_SEMIBOLD)
                    .text_color(p.on_media_primary)
                    .bg(theme::hex_alpha(0x0B0B0C, 0.58))
                    .hover(|style| style.bg(theme::hex_alpha(0x0B0B0C, 0.74)))
                    .border_1()
                    .border_color(theme::hex_alpha(0xFFFFFF, 0.16))
                    .child(icon(Icon::Info, px(20.0), p.on_media_primary))
                    .child(i18n::tr("reco:heroOpenDetail"))
                    .on_click(move |_, _, cx| route::navigate(detail_path.as_str(), cx)),
            )
        }
        None => row,
    };
    row.child(
        div()
            .id("reco.spotlight.dismiss")
            .children(bench::probe("reco.spotlight.dismiss"))
            .ml(px(4.0))
            .min_h(px(44.0))
            .flex()
            .items_center()
            .px(px(12.0))
            .rounded(theme::RADIUS_PILL)
            .text_size(px(14.0))
            .line_height(px(20.0))
            .font_weight(WEIGHT_MEDIUM)
            .text_color(p.on_media_secondary)
            .hover(|style| style.text_color(p.on_media_primary).underline())
            .cursor_pointer()
            .on_click(move |_, _, cx| on_dismiss(cx))
            .child(i18n::tr("reco:dismissAction")),
    )
}

/// Ce que la une écrit (`SpotlightContent`, `max-w-xl`) ; `card` : la carte du titre (ses faits,
/// son résumé), absente tant qu'elle n'est pas lue — le résumé arrive alors après le reste.
pub fn content(
    item: &RecoSpotlightItem,
    card: Option<&CardModel>,
    viewport_width: f32,
    on_dismiss: impl Fn(&mut gpui::App) + 'static,
) -> Div {
    let p = theme::palette_of(theme::ThemeMode::Dark);
    let size = title_size(viewport_width);
    let overview = card
        .and_then(|card| card.item.overview.clone())
        .filter(|overview| !overview.is_empty());
    div()
        .max_w(px(576.0))
        .child(kicker(item))
        .children(reason(item))
        .child(
            div()
                .mb(px(12.0))
                .font_family(FONT_DISPLAY)
                .font_weight(WEIGHT_BOLD)
                .text_size(px(size * 0.955))
                .line_height(px(size * 1.02))
                .text_color(p.on_media_primary)
                .line_clamp(2)
                .text_ellipsis()
                .child(item.title.clone()),
        )
        .child(facts(item, card))
        .children(overview.map(|overview| {
            div()
                .mb(px(20.0))
                .max_w(px(512.0))
                .line_clamp(2)
                .text_ellipsis()
                .text_size(px(14.0))
                .line_height(px(22.75))
                .text_color(p.on_media_secondary)
                .child(overview)
        }))
        .child(actions(item, card, on_dismiss))
}
