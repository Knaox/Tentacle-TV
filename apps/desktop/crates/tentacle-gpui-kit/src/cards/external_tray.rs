//! Le PLATEAU d'un titre HORS bibliothèque — `ExternalHoverOverlay.tsx` : la même capsule que les
//! cartes de la bibliothèque, dans l'ordre que le MOTEUR rend (`ExternalCardOverlay`, la règle de
//! `externalCardOverlay.ts`) : « Demander » en tête, seul en couleur et dans les mots de
//! l'extension, puis « Ma liste à l'arrivée », « J'aime » (posé à l'arrivée), puis les extras
//! (« Ne plus me proposer » d'une recommandation, « Plus d'infos » sous un aperçu). Rien n'est
//! décidé ici : un bouton sans geste (`on` rend `None`) ne paraît pas.
use gpui::{App, Div, SharedString, Stateful, Window};
use tentacle_client::{CardTrayExtra, ExternalCardOverlay};

use super::frame::Scale;
use super::markers::{on_accent_ink, on_media_accent};
use super::tray::{Click, TraySize, capsule};
use super::tray_button::{Look, Tone, tray_button};
use crate::theme;
use crate::{Icon, i18n};

/// Un geste du plateau d'un titre absent.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ExternalTrayAction {
    Request,
    Watchlist,
    Favorite,
    Dismiss,
    Details,
}

/// Ce que le plateau dit du titre : sa taille, son nom, les mots de l'offre de l'extension, et
/// l'état des deux bascules (gestes en vol compris).
#[derive(Clone, Copy, Debug)]
pub struct ExternalTrayTitle<'a> {
    pub size: TraySize,
    pub title: &'a str,
    /// Les mots de l'extension (« Demander ») ; `None` : rien à demander (déjà fait).
    pub request: Option<&'a str>,
    pub watchlist: bool,
    pub favorite: bool,
}

/// La clé (espace `cards`) d'une bascule — ce que FERA le geste (`external_watchlist_label_key`).
fn toggle_label(action: ExternalTrayAction, active: bool) -> &'static str {
    match (action, active) {
        (ExternalTrayAction::Watchlist, false) => "cards:addToWatchlistOnArrival",
        (ExternalTrayAction::Watchlist, true) => "cards:removeFromWatchlistOnArrival",
        (_, false) => "cards:addToFavoritesOnArrival",
        (_, true) => "cards:removeFromFavoritesOnArrival",
    }
}

pub fn external_tray(
    id: &str,
    s: Scale,
    about: ExternalTrayTitle<'_>,
    overlay: &ExternalCardOverlay,
    on: impl Fn(ExternalTrayAction) -> Option<Click>,
    window: &mut Window,
    cx: &mut App,
) -> Div {
    let white = theme::palette().on_media_primary;
    let soft = theme::hex_alpha(0xFFFFFF, 0.32);
    let plain = |ink| Tone {
        rest: None,
        hover: soft,
        ink,
        hover_ink: ink,
    };
    let name = |part: &str| SharedString::from(format!("{id}.{part}"));
    let size = (s, about.size);
    let mut buttons: Vec<Stateful<Div>> = Vec::new();
    if let (Some(label), Some(click)) = (about.request, on(ExternalTrayAction::Request)) {
        // « Demander » (ton `brand`) : l'accent posé sur média.
        let tone = Tone {
            rest: Some(on_media_accent()),
            hover: on_media_accent(),
            ink: on_accent_ink(),
            hover_ink: on_accent_ink(),
        };
        let look = Look {
            glyph: Icon::PlusBold,
            tone,
            label: format!("{label} — {}", about.title),
        };
        buttons.push(tray_button(name("request"), size, look, click, window, cx));
    }
    let toggles = [
        (overlay.watchlist, ExternalTrayAction::Watchlist, about.watchlist),
        (overlay.favorite, ExternalTrayAction::Favorite, about.favorite),
    ];
    for (offered, action, active) in toggles {
        let Some(click) = on(action).filter(|_| offered) else {
            continue;
        };
        let glyph = match (action, active) {
            (ExternalTrayAction::Watchlist, false) => Icon::BookmarkSimple,
            (ExternalTrayAction::Watchlist, true) => Icon::BookmarkSimpleFill,
            (_, false) => Icon::Heart,
            (_, true) => Icon::HeartFill,
        };
        let ink = if active { on_media_accent() } else { white };
        let part = if action == ExternalTrayAction::Watchlist {
            "watchlist"
        } else {
            "favorite"
        };
        let look = Look {
            glyph,
            tone: plain(ink),
            label: i18n::tr(toggle_label(action, active)),
        };
        buttons.push(tray_button(name(part), size, look, click, window, cx));
    }
    for extra in overlay.extras.iter().copied() {
        let (action, glyph, key, part) = match extra {
            CardTrayExtra::Dismiss => (ExternalTrayAction::Dismiss, Icon::EyeSlash, "cards:dismiss", "dismiss"),
            CardTrayExtra::Details => (ExternalTrayAction::Details, Icon::Info, "cards:moreInfo", "details"),
            CardTrayExtra::Offline => continue,
        };
        let Some(click) = on(action) else {
            continue;
        };
        let look = Look {
            glyph,
            tone: plain(white),
            label: i18n::tr(key),
        };
        buttons.push(tray_button(name(part), size, look, click, window, cx));
    }
    capsule(s, buttons)
}
