//! Le PLATEAU d'actions d'une carte — `CardActionTray.tsx`, `CardTrayParts.tsx`,
//! `CardTrayPrimaryButton.tsx` : des ronds sur le voile de l'affiche, dans l'ordre du modèle partagé (rendu par le
//! MOTEUR, `CardOverlay`) — « Lire » discret ou « Demander » en tête, puis Ma liste → favori →
//! vu, puis les extras (hors ligne, fiche, « Ne plus me proposer »). Rien n'est décidé ici.
use gpui::{App, ClickEvent, Div, Rgba, SharedString, Stateful, Window, div, prelude::*};
use tentacle_client::{CardOpen, CardOverlay, CardStatusKind, CardTrayExtra, DeviceItemState, keep_button_look};

use super::frame::Scale;
use super::keep_mark::{ON_MEDIA_SUCCESS, in_flight_dot, keep_glyph};
use super::markers::{on_accent_ink, on_media_accent};
use super::tray_button::{Look, Tone, tray_button};
use crate::theme;
use crate::{Icon, i18n};

/// La taille des ronds : `Sm` sur une affiche (28 / 14), `Md` dans le coin d'une vignette (32 / 16).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TraySize {
    Sm,
    #[default]
    Md,
}

impl TraySize {
    pub(super) fn button(self) -> f32 {
        match self {
            Self::Sm => 28.0,
            Self::Md => 32.0,
        }
    }

    pub(super) fn glyph(self) -> f32 {
        match self {
            Self::Sm => 14.0,
            Self::Md => 16.0,
        }
    }
}

/// Un geste du plateau.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TrayAction {
    Play,
    Request,
    Toggle(CardStatusKind),
    Offline,
    /// « Retirer de cet appareil » (M-14) : la carte qui s'ouvre, d'un titre gardé en entier.
    RemoveFromDevice,
    Details,
    Dismiss,
    /// Dérouler la carte et jouer sa bande-annonce (`still`).
    Trailer,
}

pub type Click = Box<dyn Fn(&ClickEvent, &mut Window, &mut App)>;

/// L'indice d'un état dans `[Ma liste, favori, vu]`.
pub fn slot(kind: CardStatusKind) -> usize {
    match kind {
        CardStatusKind::Watchlist => 0,
        CardStatusKind::Favorite => 1,
        CardStatusKind::Watched => 2,
    }
}

/// La clé (espace `cards`) du libellé d'un interrupteur (`card_toggle_label_key` du moteur).
pub fn toggle_label_key(kind: CardStatusKind, active: bool) -> &'static str {
    match (kind, active) {
        (CardStatusKind::Watchlist, false) => "cards:addToWatchlist",
        (CardStatusKind::Watchlist, true) => "cards:removeFromWatchlist",
        (CardStatusKind::Favorite, false) => "cards:addToFavorites",
        (CardStatusKind::Favorite, true) => "cards:removeFromFavorites",
        (CardStatusKind::Watched, false) => "cards:markWatched",
        (CardStatusKind::Watched, true) => "cards:markUnwatched",
    }
}

/// Le glyphe d'une bascule (`ToggleGlyph`) : plein quand elle est allumée.
pub fn toggle_glyph(kind: CardStatusKind, active: bool) -> Icon {
    match (kind, active) {
        (CardStatusKind::Watchlist, false) => Icon::BookmarkSimple,
        (CardStatusKind::Watchlist, true) => Icon::BookmarkSimpleFill,
        (CardStatusKind::Favorite, false) => Icon::Heart,
        (CardStatusKind::Favorite, true) => Icon::HeartFill,
        (CardStatusKind::Watched, false) => Icon::CheckCircle,
        (CardStatusKind::Watched, true) => Icon::CheckCircleFill,
    }
}

/// Ce que le plateau dit d'un titre : sa taille, son nom (dans les libellés), et s'il s'agit
/// d'un épisode (le libellé du hors ligne en dépend).
#[derive(Clone, Copy, Debug)]
pub struct TrayTitle<'a> {
    pub size: TraySize,
    pub title: &'a str,
    pub episode: bool,
    /// `[Ma liste, favori, vu]`, gestes en vol compris.
    pub states: [bool; 3],
    /// Ce que l'appareil garde du titre : le bouton hors ligne le dit (L-14).
    pub device: Option<DeviceItemState>,
}

/// Le plateau d'une carte ; `on` fabrique le geste de chaque bouton.
pub fn action_tray(
    id: &str,
    s: Scale,
    about: TrayTitle<'_>,
    overlay: &CardOverlay,
    on: impl Fn(TrayAction) -> Option<Click>,
    window: &mut Window,
    cx: &mut App,
) -> Div {
    let TrayTitle {
        size,
        title,
        episode,
        states,
        device,
    } = about;
    // Le libellé du bouton hors ligne est celui de `CardDownloadAction` (« Télécharger l'épisode », « Sur cet
    // appareil — voir les téléchargements »), pas celui de la feuille d'actions : la règle du moteur.
    let keep = keep_button_look(device, episode);
    let white = theme::palette().on_media_primary;
    let soft = theme::hex_alpha(0xFFFFFF, 0.32);
    let plain = |ink: Rgba| Tone {
        rest: None,
        hover: soft,
        ink,
        hover_ink: ink,
    };
    let mut buttons: Vec<Stateful<Div>> = Vec::new();
    let name = |part: &str| SharedString::from(format!("{id}.{part}"));
    if let (true, Some(play), Some(click)) = (overlay.play_in_tray, overlay.play.as_ref(), on(TrayAction::Play)) {
        let label = format!("{} — {title}", i18n::tr(&format!("cards:{}", play.label_key)));
        let tone = plain(white);
        buttons.push(tray_button(
            name("play"),
            (s, size),
            Look {
                glyph: Icon::PlayFill,
                tone,
                label,
            },
            click,
            window,
            cx,
        ));
    }
    if let (true, Some(click)) = (overlay.request, on(TrayAction::Request)) {
        // « Demander » (ton `brand`) : l'accent posé sur média.
        let label = format!("{} — {title}", i18n::tr("requests:requestMissing"));
        let tone = Tone {
            rest: Some(on_media_accent()),
            hover: on_media_accent(),
            ink: on_accent_ink(),
            hover_ink: on_accent_ink(),
        };
        buttons.push(tray_button(
            name("request"),
            (s, size),
            Look {
                glyph: Icon::PlusBold,
                tone,
                label,
            },
            click,
            window,
            cx,
        ));
    }
    for kind in overlay.toggles.iter().copied() {
        let Some(click) = on(TrayAction::Toggle(kind)) else {
            continue;
        };
        let active = states[slot(kind)];
        let glyph = toggle_glyph(kind, active);
        let ink = if active { on_media_accent() } else { white };
        let label = i18n::tr(toggle_label_key(kind, active));
        buttons.push(tray_button(
            name(kind.as_str()),
            (s, size),
            Look {
                glyph,
                tone: plain(ink),
                label,
            },
            click,
            window,
            cx,
        ));
    }
    for extra in overlay.extras.iter().copied() {
        let (action, glyph, key, part) = match extra {
            CardTrayExtra::Offline => (TrayAction::Offline, keep_glyph(keep.done), keep.label_key, "offline"),
            CardTrayExtra::Details => (TrayAction::Details, Icon::Info, "cards:moreInfo", "details"),
            CardTrayExtra::Dismiss => (TrayAction::Dismiss, Icon::EyeSlash, "cards:dismiss", "dismiss"),
        };
        // « Plus d'infos » sans geste propre laisse passer le clic à la carte, qui ouvre la fiche.
        let passes = extra == CardTrayExtra::Details && overlay.open == CardOpen::Details;
        let Some(click) =
            on(action).or_else(|| passes.then(|| Box::new(|_: &ClickEvent, _: &mut Window, _: &mut App| {}) as Click))
        else {
            continue;
        };
        // Le bouton hors ligne est à 80 % au repos, plein au survol (`text-white/80 hover:text-white`) ; sur
        // l'appareil, le vert CONSTANT des pastilles posées sur média.
        let offline = extra == CardTrayExtra::Offline;
        let tone = match (offline, keep.on_device) {
            (true, true) => plain(ON_MEDIA_SUCCESS),
            (true, false) => Tone {
                rest: None,
                hover: soft,
                ink: theme::hex_alpha(0xFFFFFF, 0.8),
                hover_ink: white,
            },
            _ => plain(white),
        };
        let button = tray_button(
            name(part),
            (s, size),
            Look {
                glyph,
                tone,
                label: i18n::tr(key),
            },
            click,
            window,
            cx,
        );
        buttons.push(if offline && keep.in_flight {
            button.child(in_flight_dot(s))
        } else {
            button
        });
    }
    if let Some(click) = on(TrayAction::Trailer) {
        buttons.push(trailer_button(name("trailer"), (s, size), click, window, cx));
    }
    capsule(s, buttons)
}

/// « Bande-annonce », au bout du plateau d'une carte tranquille.
pub(super) fn trailer_button(
    id: SharedString,
    size: (Scale, TraySize),
    click: Click,
    window: &mut Window,
    cx: &mut App,
) -> Stateful<Div> {
    let white = theme::palette().on_media_primary;
    let tone = Tone {
        rest: None,
        hover: theme::hex_alpha(0xFFFFFF, 0.32),
        ink: white,
        hover_ink: white,
    };
    let look = Look {
        glyph: Icon::MonitorPlay,
        tone,
        label: i18n::tr("common:trailer"),
    };
    tray_button(id, size, look, click, window, cx)
}

/// L'écart de deux ronds d'un plateau.
pub const TRAY_GAP: f32 = 5.0;

/// Le plateau : ses ronds côte à côte, à même le voile de l'affiche (`.gt`).
pub(super) fn capsule(s: Scale, buttons: Vec<Stateful<Div>>) -> Div {
    div()
        .flex()
        .flex_none()
        .items_center()
        .gap(s.px(TRAY_GAP))
        .children(buttons)
}

/// Le plateau se resserre sur une affiche étroite, sans jamais déborder ; jamais sous 24 points par rond. PUR.
pub(super) fn tray_scale(width: f32, count: usize) -> f32 {
    let count = count.max(1) as f32;
    let wanted = count * TraySize::Sm.button() + (count - 1.0) * TRAY_GAP;
    ((width - 12.0) / wanted).clamp(24.0 / 28.0, 1.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_narrow_poster_tightens_its_tray() {
        assert_eq!(tray_scale(178.0, 4), 1.0);
        // Cinq ronds sur l'affiche d'une petite fenêtre.
        let tight = tray_scale(150.0, 5);
        assert!((24.0 / 28.0..1.0).contains(&tight));
        assert_eq!(tray_scale(80.0, 9), 24.0 / 28.0);
    }
}
