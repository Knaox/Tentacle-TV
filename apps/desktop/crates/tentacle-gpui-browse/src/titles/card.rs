//! LA CARTE d'un titre HORS bibliothèque — `ExternalResultCard.tsx` (recherche, saga) et `RecoCard`
//! d'un titre absent (« Pour vous », l'accueil) : l'affiche (ou ses initiales, jamais un carré
//! vide), la pastille de l'extension (« À la demande » sur une recommandation), la note de la
//! communauté au repos, le titre et sa petite ligne. Un clic mène à la page de l'extension qui
//! montre le titre (`href`).
//!
//! Au survol : le voile des cartes, les étoiles, puis le plateau — « Demander » en tête dans les
//! mots de l'extension, Ma liste à l'arrivée, J'aime, « Ne plus me proposer » d'une
//! recommandation (`card_hover.rs`) ; rien au centre de l'affiche. Sans page où aller (aucune
//! extension ne sait montrer le titre), la carte ne promet rien : ni survol, ni clic, et sa ligne
//! le dit (« indisponible »). La mini-carte d'aperçu l'enveloppe (`search/external/preview.rs`).
use gpui::{AnyElement, App, SharedString, Window, div, prelude::*, px, size};
use tentacle_client::{CardMarkers, ExtBadge, ExternalCardVariant, TitleRequestOffer};
use tentacle_gpui_kit::cards::frame::{self, FrameSpec, Scale, card_frame};
use tentacle_gpui_kit::cards::hover::hover_shell;
use tentacle_gpui_kit::cards::markers::{RatingPlace, rating_badge};
use tentacle_gpui_kit::cards::tray::Click;
use tentacle_gpui_kit::images::ImageBox;
use tentacle_gpui_kit::theme::{self, TextScaleExt};
use tentacle_gpui_kit::{bench, i18n, motion, route};

use super::badge::{media_badge, on_demand_badge};
use super::card_hover::{HoverAbout, hover_group};
use super::store;

/// Ce qu'une carte montre.
pub struct ExternalCard<'a> {
    /// Son nom dans l'arbre (et son repère de banc).
    pub id: SharedString,
    pub title: &'a str,
    pub subtitle: Option<&'a str>,
    pub image_url: Option<&'a str>,
    /// La page de l'extension qui montre le titre ; `None` : la carte ne mène nulle part.
    pub href: Option<&'a str>,
    /// La pastille : celle de l'état lu, sinon celle du résultat.
    pub badge: Option<&'a ExtBadge>,
    /// L'offre de demande de l'extension, et son geste.
    pub request: Option<(&'a TitleRequestOffer, Click)>,
    /// La clé TMDB (« movie:603 ») : la note, Ma liste à l'arrivée, J'aime.
    pub key: Option<&'a str>,
    /// `Reco` : la pastille « À la demande », « Ne plus me proposer ».
    pub variant: ExternalCardVariant,
    /// La note de la communauté (TMDB), au repos.
    pub rating: Option<f64>,
    pub dismiss: Option<Click>,
    /// La largeur de l'affiche (2:3).
    pub width: f32,
}

/// Les initiales d'un titre sans affiche : la première lettre de ses deux premiers mots.
fn initials(title: &str) -> String {
    title
        .split_whitespace()
        .filter_map(|word| word.chars().find(|letter| letter.is_alphanumeric()))
        .take(2)
        .flat_map(char::to_uppercase)
        .collect()
}

pub fn external_card(card: ExternalCard<'_>, window: &mut Window, cx: &mut App) -> AnyElement {
    let p = theme::palette();
    let (width, height) = (card.width, card.width * 1.5);
    let reco = card.variant == ExternalCardVariant::Reco;
    let openable = card.href.is_some();
    // Le survol en TRANSITION, comme les cartes de la bibliothèque (échelle, ombre, voile) ; une
    // carte qui ne mène nulle part ne s'agrandit pas.
    let (level, track) = motion::hover(
        card.id.clone(),
        (theme::DURATION_CARD, theme::DURATION_CARD),
        theme::ease_css(),
        window,
        cx,
    );
    let level = if openable { level } else { 0.0 };
    let s = Scale::of_hover(level);
    let poster: AnyElement = match card.image_url {
        // Chaque calque aux coins du cadre (`frame::clip`) : GPUI ne rogne qu'en rectangle.
        Some(url) => frame::clip()
            .image(
                ImageBox::new(SharedString::from(format!("{}.poster", card.id)), Some(url.to_owned()))
                    .display_size(size(px(width), px(height))),
            )
            .into_any_element(),
        None => frame::clip()
            .fill()
            .bg(p.fill_soft)
            .flex()
            .items_center()
            .justify_center()
            .text_scale(theme::HEADING_2)
            .text_color(p.text_secondary)
            .child(initials(card.title))
            .into_any_element(),
    };
    let mut layers = vec![poster];
    // La note de la communauté au repos ; le survol a ses étoiles.
    let markers = CardMarkers {
        community_rating: card.rating,
        user_score: None,
        statuses: Vec::new(),
        device: None,
    };
    layers.extend(
        rating_badge(
            format!("{}.rating", card.id),
            s,
            &markers,
            RatingPlace::BottomLeft,
            1.0 - level,
        )
        .map(IntoElement::into_any_element),
    );
    if reco {
        // « À la demande » (ou l'état que l'extension donne) reste au survol (`RecoCard`).
        let label = card
            .badge
            .map_or_else(|| i18n::tr("reco:onDemandBadge"), |badge| badge.label.clone());
        layers.push(on_demand_badge(s, label).into_any_element());
    } else if let Some(badge) = card.badge {
        // La pastille s'efface sous le survol d'un titre identifié (`ExternalResultCard` :
        // `overlayVisible && title`), qu'il offre « Demander » ou non.
        let overlaid = card.key.is_some() || card.request.is_some();
        let opacity = if overlaid { 1.0 - level } else { 1.0 };
        let badge = div()
            .absolute()
            .left(s.px(8.0))
            .top(s.px(8.0))
            .opacity(opacity)
            .child(media_badge(badge));
        layers.push(badge.into_any_element());
    }
    if openable && level > 0.001 {
        let about = HoverAbout {
            id: &card.id,
            title: card.title,
            key: card.key,
            variant: card.variant,
        };
        let group = hover_group(about, s, card.request, card.dismiss, window, cx);
        layers.push(hover_shell(s, false, level, group).into_any_element());
    }
    let spec = FrameSpec {
        size: size(px(width), px(height)),
        hover: level,
        opacity: 1.0,
    };
    // « 2023 — indisponible » : sans page où aller, la ligne le dit (`RecoCard`, `unavailableHint`).
    let subtitle = match (card.subtitle, openable) {
        (Some(line), true) => Some(line.to_owned()),
        (line, false) => Some(format!("{}{}", line.unwrap_or_default(), unavailable())),
        (None, true) => None,
    };
    let key = card.key.map(str::to_owned);
    let href = card.href.map(str::to_owned);
    // Le cadre du kit se pose en ABSOLU sur la carte (il déborde au survol sans rien pousser) : la carte
    // lui réserve sa place, puis la légende ; le cadre, peint en dernier, porte son ombre sur elle.
    div()
        .id(card.id.clone())
        .relative()
        .children(bench::probe(card.id))
        .w(px(width))
        .when(openable, |tile| tile.cursor_pointer())
        .on_hover(move |hovered, window, cx| {
            if let (true, Some(key)) = (*hovered, key.as_deref()) {
                // Le survol du moteur (une fois pour toutes les cartes), puis la note du compte.
                store::want(None::<String>, cx);
                store::learn_score(key, cx);
            }
            track(hovered, window, cx);
        })
        .when_some(href, |tile, href| {
            tile.on_click(move |_, _, cx| route::navigate(href.as_str(), cx))
        })
        .child(div().h(px(height)))
        .child(
            div()
                .mt(px(8.0))
                .text_scale(theme::TEXT_SM)
                .font_weight(theme::WEIGHT_SEMIBOLD)
                .text_color(p.text_primary)
                .truncate()
                .child(card.title.to_owned()),
        )
        .children(subtitle.map(|subtitle| {
            div()
                .text_scale(theme::TEXT_XS)
                .text_color(p.text_tertiary)
                .truncate()
                .child(subtitle)
        }))
        .child(card_frame(spec, layers))
        .into_any_element()
}

/// « — indisponible », collé à la petite ligne.
fn unavailable() -> String {
    format!(" — {}", i18n::tr("reco:unavailableHint"))
}
