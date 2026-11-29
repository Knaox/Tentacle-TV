//! LA CARTE d'un titre HORS bibliothèque — `ExternalResultCard.tsx` : l'affiche (ou ses
//! initiales, jamais un carré vide), la pastille de l'extension, le titre et sa petite ligne.
//! Un clic mène à la page de l'extension qui montre le titre (`href`).
//!
//! Au repos la pastille suit l'état que l'extension donne du titre (« Demandé » dès la demande
//! faite). Au survol : le voile des cartes et le plateau, « Demander » en tête dans les mots de
//! l'extension — rien au centre de l'affiche.
//! Écart : ni les étoiles, ni « Ma liste à l'arrivée », ni « J'aime » (le moteur ne sert pas
//! encore ces gestes par identifiant TMDB). La mini-carte d'aperçu l'enveloppe (`search/external/preview.rs`).
use gpui::{AnyElement, App, SharedString, Window, div, prelude::*, px, size};
use tentacle_client::{ExtBadge, TitleRequestOffer};
use tentacle_gpui_kit::cards::frame::{self, FrameSpec, Scale, card_frame};
use tentacle_gpui_kit::cards::hover::hover_shell;
use tentacle_gpui_kit::cards::tray::{Click, TraySize, request_tray};
use tentacle_gpui_kit::images::ImageBox;
use tentacle_gpui_kit::theme::{self, TextScaleExt};
use tentacle_gpui_kit::{bench, motion, route};

use super::badge::media_badge;

/// Ce qu'une carte montre.
pub struct ExternalCard<'a> {
    /// Son nom dans l'arbre (et son repère de banc).
    pub id: SharedString,
    pub title: &'a str,
    pub subtitle: Option<&'a str>,
    pub image_url: Option<&'a str>,
    /// La page de l'extension qui montre le titre.
    pub href: &'a str,
    /// La pastille : celle de l'état lu, sinon celle du résultat.
    pub badge: Option<&'a ExtBadge>,
    /// L'offre de demande de l'extension, et son geste ; `None` : pas de plateau.
    pub request: Option<(&'a TitleRequestOffer, Click)>,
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
    // Le survol en TRANSITION, comme les cartes de la bibliothèque (échelle, ombre, voile).
    let (level, track) = motion::hover(
        card.id.clone(),
        (theme::DURATION_CARD, theme::DURATION_CARD),
        theme::ease_css(),
        window,
        cx,
    );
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
    // La pastille s'efface sous le plateau (`opacity-0` au survol d'une carte à plateau).
    let badge_opacity = if card.request.is_some() { 1.0 - level } else { 1.0 };
    if let Some(badge) = card.badge {
        layers.push(
            div()
                .absolute()
                .left(s.px(8.0))
                .top(s.px(8.0))
                .opacity(badge_opacity)
                .child(media_badge(badge))
                .into_any_element(),
        );
    }
    if let (Some((offer, click)), true) = (card.request, level > 0.001) {
        let label = format!("{} — {}", offer.label, card.title);
        let tray = request_tray(&card.id, s, TraySize::Sm, label, click, window, cx);
        layers.push(hover_shell(s, false, level, [tray.into_any_element()]).into_any_element());
    }
    let spec = FrameSpec {
        size: size(px(width), px(height)),
        hover: level,
        opacity: 1.0,
    };
    let href = card.href.to_owned();
    // Le cadre du kit se pose en ABSOLU sur la carte (il déborde au survol sans rien pousser) : la carte
    // lui réserve sa place, puis la légende ; le cadre, peint en dernier, porte son ombre sur elle.
    div()
        .id(card.id.clone())
        .relative()
        .children(bench::probe(card.id))
        .w(px(width))
        .cursor_pointer()
        .on_hover(move |hovered, window, cx| track(hovered, window, cx))
        .on_click(move |_, _, cx| route::navigate(href.as_str(), cx))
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
        .children(card.subtitle.map(|subtitle| {
            div()
                .text_scale(theme::TEXT_XS)
                .text_color(p.text_tertiary)
                .truncate()
                .child(subtitle.to_owned())
        }))
        .child(card_frame(spec, layers))
        .into_any_element()
}
