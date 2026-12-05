//! Le PLATEAU d'actions d'une carte — `CardActionTray.tsx`, `CardTrayParts.tsx`,
//! `CardTrayPrimaryButton.tsx` : une capsule sombre, dans l'ordre du modèle partagé (rendu par le
//! MOTEUR, `CardOverlay`) — « Lire » discret ou « Demander » en tête, puis Ma liste → favori →
//! vu, puis les extras (hors ligne, fiche, « Ne plus me proposer »). Rien n'est décidé ici.
use gpui::{App, ClickEvent, Div, Rgba, SharedString, Stateful, Window, div, prelude::*, px};
use tentacle_client::{CardOpen, CardOverlay, CardStatusKind, CardTrayExtra, DeviceItemState, keep_button_look};

use super::frame::Scale;
use super::keep_mark::{ON_MEDIA_SUCCESS, in_flight_dot, keep_glyph};
use super::markers::{ON_ACCENT_INK, ON_MEDIA_ACCENT};
use super::tray_button::{Look, TRAY_INK, Tone, tray_button};
use crate::theme;
use crate::{Icon, i18n};

/// La taille des boutons : `sm` sur une affiche (28 / 14), `md` dans le coin d'une vignette
/// (32 / 16), `preview` dans la mini-carte d'aperçu (34 / 17, `previewActions.css`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TraySize {
    Sm,
    #[default]
    Md,
    Preview,
}

impl TraySize {
    pub(super) fn button(self) -> f32 {
        match self {
            Self::Sm => 28.0,
            Self::Md => 32.0,
            Self::Preview => 34.0,
        }
    }

    pub(super) fn glyph(self) -> f32 {
        match self {
            Self::Sm => 14.0,
            Self::Md => 16.0,
            Self::Preview => 17.0,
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
pub(super) fn toggle_label_key(kind: CardStatusKind, active: bool) -> &'static str {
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
pub(super) fn toggle_glyph(kind: CardStatusKind, active: bool) -> Icon {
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
    let soft = theme::hex_alpha(0xFFFFFF, 0.1);
    let plain = |ink: Rgba| Tone {
        rest: None,
        hover: soft,
        ink,
        hover_ink: ink,
    };
    let mut buttons: Vec<Stateful<Div>> = Vec::new();
    let name = |part: &str| SharedString::from(format!("{id}.{part}"));
    if let (true, Some(play), Some(click)) = (overlay.play_in_tray, overlay.play.as_ref(), on(TrayAction::Play)) {
        // « Lire » discret (ton `quiet`) : un disque blanc, l'encre de la capsule.
        let label = format!("{} — {title}", i18n::tr(&format!("cards:{}", play.label_key)));
        let tone = Tone {
            rest: Some(white),
            hover: theme::hex(0xFFFFFF),
            ink: theme::hex(0x131315),
            hover_ink: theme::hex(0x131315),
        };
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
            rest: Some(ON_MEDIA_ACCENT),
            hover: theme::hex(0xEDA4F5),
            ink: ON_ACCENT_INK,
            hover_ink: ON_ACCENT_INK,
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
        let ink = if active { ON_MEDIA_ACCENT } else { white };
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
    capsule(s, buttons)
}

/// La capsule du plateau : ses boutons sur l'encre, l'ombre du web.
pub(super) fn capsule(s: Scale, buttons: Vec<Stateful<Div>>) -> Div {
    div()
        .flex()
        .flex_none()
        .items_center()
        .p(s.px(3.0))
        .gap(s.px(2.0))
        .rounded(theme::RADIUS_PILL)
        .bg(TRAY_INK)
        // `shadow-[inset_0_1px_0_rgba(255,255,255,0.1),0_6px_16px_rgba(0,0,0,0.45)]`.
        .shadow(vec![
            gpui::BoxShadow {
                color: theme::hex_alpha(0xFFFFFF, 0.1).into(),
                offset: gpui::point(px(0.0), px(1.0)),
                blur_radius: px(0.0),
                spread_radius: px(0.0),
                inset: true,
            },
            gpui::BoxShadow {
                color: theme::hex_alpha(0x000000, 0.45).into(),
                offset: gpui::point(px(0.0), px(6.0)),
                blur_radius: px(16.0),
                spread_radius: px(0.0),
                inset: false,
            },
        ])
        .children(buttons)
}

/// Le plateau d'un titre HORS bibliothèque (`ExternalHoverOverlay`) : « Demander » seul, au ton de
/// marque, dans les mots de l'extension (`label`).
pub fn request_tray(
    id: &str,
    s: Scale,
    size: TraySize,
    label: String,
    click: Click,
    window: &mut Window,
    cx: &mut App,
) -> Div {
    let tone = Tone {
        rest: Some(ON_MEDIA_ACCENT),
        hover: theme::hex(0xEDA4F5),
        ink: ON_ACCENT_INK,
        hover_ink: ON_ACCENT_INK,
    };
    let look = Look {
        glyph: Icon::PlusBold,
        tone,
        label,
    };
    let id = SharedString::from(format!("{id}.request"));
    capsule(s, vec![tray_button(id, (s, size), look, click, window, cx)])
}
