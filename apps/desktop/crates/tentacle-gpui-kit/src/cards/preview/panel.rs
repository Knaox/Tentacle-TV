//! Le BANDEAU de la mini-carte — `PreviewPanel`, `PreviewInfoLines`, `previewPanel.css`,
//! `previewActions.css` : le plateau (lecture en tête, « Plus d'infos » poussé à droite), le logo
//! ou le nom avec les étoiles, puis deux lignes d'infos. Les faits viennent du moteur
//! (`PreviewPanel`) ; ici on ne fait que les poser.
use gpui::{App, Div, Rgba, SharedString, Stateful, Window, div, prelude::*, px};
use tentacle_client::{CardOverlay, CardStatusKind, CardTrayExtra, DeviceItemState, keep_button_look};

use super::metrics::MiniMetrics;
use crate::cards::frame::Scale;
use crate::cards::keep_mark::{ON_MEDIA_SUCCESS, in_flight_dot, keep_glyph};
use crate::cards::markers::{ON_ACCENT_INK, ON_MEDIA_ACCENT};
use crate::cards::tip;
use crate::cards::tray::{Click, TrayAction, slot};
use crate::theme::{self};
use crate::{Icon, i18n, icon};

fn white(alpha: f32) -> Rgba {
    theme::hex_alpha(0xFFFFFF, alpha)
}

/// Un bouton rond du plateau de la mini-carte (`.card-preview-btn`) : sa taille, ses fonds, son
/// glyphe, son libellé.
pub(super) struct Round {
    pub side: f32,
    pub rest: Rgba,
    pub hover: Rgba,
    /// Un fond en dégradé posé par-dessus (« Demander » d'une case d'extension, au ton de marque).
    pub face: Option<gpui::Background>,
    pub glyph: Icon,
    pub glyph_size: f32,
    pub ink: Rgba,
    pub label: String,
}

pub(super) fn button(
    id: SharedString,
    look: Round,
    on_click: Click,
    window: &mut Window,
    cx: &mut App,
) -> Stateful<Div> {
    let Round {
        side,
        rest,
        hover,
        face,
        glyph,
        glyph_size,
        ink,
        label,
    } = look;
    let (pressing, press) = crate::motion::press(SharedString::from(format!("{id}.press")), window, cx);
    // Le survol en TRANSITION (160 ms), jamais un saut de couleur.
    let (level, track) = crate::motion::hover(
        id.clone(),
        (theme::DURATION_HOVER, theme::DURATION_HOVER),
        theme::ease_css(),
        window,
        cx,
    );
    let mark = crate::bench::probe(id.clone());
    let button = div()
        .id(id)
        .relative()
        .children(mark)
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        // La taille et l'appui (`--press-scale` en transition) : `motion::press_round` plus bas.
        .rounded(theme::RADIUS_PILL)
        .bg(crate::motion::mix_rgba(rest, hover, level))
        .when_some(face, |button, face| button.bg(face))
        .on_hover(move |hovered, window, cx| track(hovered, window, cx))
        .cursor_pointer()
        .tooltip(tip::text(label))
        .on_click(move |event, window, cx| {
            cx.stop_propagation();
            on_click(event, window, cx);
        })
        .child(icon(glyph, px(glyph_size), ink));
    crate::motion::press_round(button, side, pressing, press)
}

/// Le plateau de la mini-carte, dans l'ordre du moteur (surface `preview`).
pub fn preview_tray(
    id: &str,
    m: &MiniMetrics,
    overlay: &CardOverlay,
    (title, episode, states, device): (&str, bool, [bool; 3], Option<DeviceItemState>),
    on: impl Fn(TrayAction) -> Option<Click>,
    window: &mut Window,
    cx: &mut App,
) -> Div {
    let name = |part: &str| SharedString::from(format!("{id}.mini.{part}"));
    let mut tray = div().flex().flex_1().items_center().gap(px(m.button_gap));
    if let (true, Some(play), Some(click)) = (overlay.play_in_tray, overlay.play.as_ref(), on(TrayAction::Play)) {
        let label = format!("{} — {title}", i18n::tr(&format!("cards:{}", play.label_key)));
        // `[data-tray-primary]` : un disque blanc, l'encre `#0b0b0d`.
        tray = tray.child(button(
            name("play"),
            Round {
                side: m.primary,
                rest: white(1.0),
                hover: white(0.86),
                face: None,
                glyph: Icon::PlayFill,
                glyph_size: m.icon,
                ink: theme::hex(0x0B0B0D),
                label,
            },
            click,
            window,
            cx,
        ));
    }
    if let (true, Some(click)) = (overlay.request, on(TrayAction::Request)) {
        let label = format!("{} — {title}", i18n::tr("requests:requestMissing"));
        tray = tray.child(button(
            name("request"),
            Round {
                side: m.primary,
                rest: ON_MEDIA_ACCENT,
                hover: theme::hex(0xEDA4F5),
                face: None,
                glyph: Icon::PlusBold,
                glyph_size: m.icon,
                ink: ON_ACCENT_INK,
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
        let (glyph, key) = match (kind, active) {
            (CardStatusKind::Watchlist, false) => (Icon::BookmarkSimple, "cards:addToWatchlist"),
            (CardStatusKind::Watchlist, true) => (Icon::BookmarkSimpleFill, "cards:removeFromWatchlist"),
            (CardStatusKind::Favorite, false) => (Icon::Heart, "cards:addToFavorites"),
            (CardStatusKind::Favorite, true) => (Icon::HeartFill, "cards:removeFromFavorites"),
            (CardStatusKind::Watched, false) => (Icon::CheckCircle, "cards:markWatched"),
            (CardStatusKind::Watched, true) => (Icon::CheckCircleFill, "cards:markUnwatched"),
        };
        // Allumé : `[aria-pressed="true"]` à 22 %, l'accent posé sur média.
        let (rest, ink) = if active {
            (white(0.22), ON_MEDIA_ACCENT)
        } else {
            (white(0.13), white(0.95))
        };
        tray = tray.child(button(
            name(kind.as_str()),
            Round {
                side: m.button,
                rest,
                hover: white(if active { 0.22 } else { 0.2 }),
                face: None,
                glyph,
                glyph_size: m.icon,
                ink,
                label: i18n::tr(key),
            },
            click,
            window,
            cx,
        ));
    }
    for extra in overlay.extras.iter().copied() {
        // Le bouton hors ligne dit ce que l'appareil garde (L-14, règle du moteur) ; le geste ne change pas.
        let keep = keep_button_look(device, episode);
        let (action, glyph, key, part) = match extra {
            CardTrayExtra::Offline => (TrayAction::Offline, keep_glyph(keep.done), keep.label_key, "offline"),
            CardTrayExtra::Details => (TrayAction::Details, Icon::Info, "cards:moreInfo", "details"),
            CardTrayExtra::Dismiss => (TrayAction::Dismiss, Icon::EyeSlash, "cards:dismiss", "dismiss"),
        };
        let Some(click) = on(action) else {
            continue;
        };
        let offline = extra == CardTrayExtra::Offline;
        let control = button(
            name(part),
            Round {
                side: m.button,
                rest: white(0.13),
                hover: white(0.2),
                face: None,
                glyph,
                glyph_size: m.icon,
                ink: if offline && keep.on_device {
                    ON_MEDIA_SUCCESS
                } else {
                    white(0.95)
                },
                label: i18n::tr(key),
            },
            click,
            window,
            cx,
        );
        // « Plus d'infos » est poussé à droite (`margin-inline-start: auto`).
        tray = tray.child(match extra {
            CardTrayExtra::Details => control.ml_auto(),
            CardTrayExtra::Offline if keep.in_flight => control.child(in_flight_dot(Scale(1.0))),
            _ => control,
        });
        // Sur l'appareil en entier : « Retirer de cet appareil » juste après (M-14).
        if let (true, true, Some(click)) = (offline, keep.on_device, on(TrayAction::RemoveFromDevice)) {
            tray = tray.child(remove_button(name("remove"), m, click, window, cx));
        }
    }
    tray
}

/// La corbeille de la mini-carte, au gabarit de ses voisins.
fn remove_button(id: SharedString, m: &MiniMetrics, click: Click, window: &mut Window, cx: &mut App) -> Stateful<Div> {
    let look = Round {
        side: m.button,
        rest: white(0.13),
        hover: white(0.2),
        face: None,
        glyph: Icon::Trash,
        glyph_size: m.icon,
        ink: white(0.95),
        label: i18n::tr("offline:remove"),
    };
    button(id, look, click, window, cx)
}
