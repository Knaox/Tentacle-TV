//! LES GESTES d'une carte, dans l'ordre du modèle partagé (rendu par le moteur, `CardOverlay`) : lire,
//! demander, Ma liste, favori, vu, puis les extras. Une seule liste, trois habits : le volet aux couleurs du
//! film, la vidéo en graphite, l'affiche d'une grille. Rien n'est décidé ici.
use gpui::{AnyElement, App, Div, Rgba, SharedString, Window, div, prelude::*, px};
use tentacle_client::{CardOverlay, CardTrayExtra, DeviceItemState, keep_button_look};

use crate::cards::frame::Scale;
use crate::cards::keep_mark::{in_flight_dot, keep_glyph};
use crate::cards::preview::panel::{Round, button};
use crate::cards::tray::{Click, TrayAction, slot, toggle_glyph, toggle_label_key};
use crate::components::{Button, ButtonSize, ButtonVariant};
use crate::theme;
use crate::{Icon, i18n};

/// L'habit.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Dress {
    /// Le volet d'une carte ouverte : les couleurs de son film.
    Flap,
    /// Sur une VIDÉO : « Lire » blanc, les ronds gris, jamais de violet.
    Video,
}

/// Le titre, ce qu'on en sait.
#[derive(Clone, Copy)]
pub struct About<'a> {
    pub name: &'a str,
    pub episode: bool,
    /// `[Ma liste, favori, vu]`, gestes en vol compris.
    pub states: [bool; 3],
    pub device: Option<DeviceItemState>,
}

struct Gesture {
    action: TrayAction,
    part: &'static str,
    glyph: Icon,
    label: String,
    on: bool,
    in_flight: bool,
}

/// Les gestes en ronds, après « Lire » et « Demander ». PUR.
fn rounds(overlay: &CardOverlay, about: &About<'_>) -> Vec<Gesture> {
    let mut gestures = Vec::new();
    for kind in overlay.toggles.iter().copied() {
        let on = about.states[slot(kind)];
        gestures.push(Gesture {
            action: TrayAction::Toggle(kind),
            part: kind.as_str(),
            glyph: toggle_glyph(kind, on),
            label: i18n::tr(toggle_label_key(kind, on)),
            on,
            in_flight: false,
        });
    }
    // Le bouton hors ligne dit ce que l'appareil garde (L-14, règle du moteur) ; le geste ne change pas.
    let keep = keep_button_look(about.device, about.episode);
    for extra in overlay.extras.iter().copied() {
        let (action, part, glyph, key) = match extra {
            CardTrayExtra::Offline => (TrayAction::Offline, "offline", keep_glyph(keep.done), keep.label_key),
            CardTrayExtra::Details => (TrayAction::Details, "details", Icon::Info, "cards:moreInfo"),
            CardTrayExtra::Dismiss => (TrayAction::Dismiss, "dismiss", Icon::EyeSlash, "cards:dismiss"),
        };
        let offline = extra == CardTrayExtra::Offline;
        gestures.push(Gesture {
            action,
            part,
            glyph,
            label: i18n::tr(key),
            on: offline && keep.on_device,
            in_flight: offline && keep.in_flight,
        });
        // Sur l'appareil en entier : « Retirer de cet appareil » juste après (M-14).
        if offline && keep.on_device {
            gestures.push(Gesture {
                action: TrayAction::RemoveFromDevice,
                part: "remove",
                glyph: Icon::Trash,
                label: i18n::tr("offline:remove"),
                on: false,
                in_flight: false,
            });
        }
    }
    gestures
}

/// Le côté d'un rond, pour que la rangée tienne dans `room` à côté d'un premier bouton. PUR.
fn side(room: f32, first: f32, count: usize) -> f32 {
    let count = count.max(1) as f32;
    ((room - first - GAP * count) / count).clamp(SMALLEST, 36.0).floor()
}

const GAP: f32 = 6.0;
/// La largeur à compter pour « Lire » ou « Reprendre » en petit.
const FIRST: f32 = 84.0;
const FIRST_RESUME: f32 = 120.0;
/// « Lire » sans ses mots.
const SHORT: f32 = 34.0;
/// Le plus petit rond facile à viser.
const SMALLEST: f32 = 28.0;

/// `count` ronds tiennent-ils à côté d'un premier bouton, dans `room` ? PUR.
fn fits(room: f32, first: f32, count: usize) -> bool {
    first + count as f32 * (SMALLEST + GAP) <= room
}

fn look(dress: Dress, gesture: &Gesture, side: f32) -> Round {
    let p = theme::palette();
    let white = |a: f32| theme::hex_alpha(0xFFFFFF, a);
    let (rest, hover, ink): (Rgba, Rgba, Rgba) = match dress {
        Dress::Flap => (
            p.cta_secondary_bg,
            p.cta_secondary_bg_hover,
            if gesture.on { p.accent } else { p.text_primary },
        ),
        // Allumé : le glyphe plein et un fond plus clair, pas une couleur.
        Dress::Video => (white(if gesture.on { 0.32 } else { 0.2 }), white(0.36), white(1.0)),
    };
    Round {
        side,
        rest,
        hover,
        face: None,
        glyph: gesture.glyph,
        glyph_size: (side * 0.48).round(),
        ink,
        label: gesture.label.clone(),
    }
}

/// La rangée de gestes, dans `room` points. `id` : le préfixe de leurs noms (`<id>.play`…) ; `on` : le
/// geste de chacun, `None` s'il n'en a pas ici.
pub fn row(
    (id, dress): (&str, Dress),
    (overlay, about): (&CardOverlay, About<'_>),
    room: f32,
    on: impl Fn(TrayAction) -> Option<Click>,
    window: &mut Window,
    cx: &mut App,
) -> Div {
    let name = |part: &str| SharedString::from(format!("{id}.{part}"));
    let mut row = div().flex().flex_none().items_center().gap(px(GAP));
    let offered: Vec<(Gesture, Click)> = rounds(overlay, &about)
        .into_iter()
        .filter_map(|gesture| on(gesture.action).map(|click| (gesture, click)))
        .collect();
    let mut first = 0.0;
    // Une carte ouverte lit toujours : le clic, lui, ouvre la fiche.
    if let (Some(play), Some(click)) = (overlay.play.as_ref(), on(TrayAction::Play)) {
        let words = i18n::tr(&format!("cards:{}", play.label_key));
        let label = format!("{words} — {}", about.name);
        first = if play.label_key == "resume" {
            FIRST_RESUME
        } else {
            FIRST
        };
        if fits(room, first, offered.len()) {
            let variant = match dress {
                Dress::Flap => ButtonVariant::Play,
                Dress::Video => ButtonVariant::White,
            };
            let button = Button::new(name("play"), words)
                .variant(variant)
                .size(ButtonSize::Small);
            row = row.child(button.icon(Icon::PlayFill).title(label).on_click(stopping(click)));
        } else {
            // Une vignette étroite : « Lire » perd ses mots, pas sa place.
            first = SHORT;
            // Le dégradé du film dans un volet, le blanc sur une vidéo.
            let (ground, hover, ink) = match dress {
                Dress::Flap => (None, None, theme::palette().cta_brand_fg),
                Dress::Video => (Some(0xFFFFFF), Some(0xE4E4E8), theme::hex(0x131315)),
            };
            let fill = |color: Option<u32>| color.map_or(theme::hex_alpha(0xFFFFFF, 0.0), theme::hex);
            let look = Round {
                side: SHORT,
                rest: fill(ground),
                hover: fill(hover),
                face: (dress == Dress::Flap).then(theme::cta_brand_gradient),
                glyph: Icon::PlayFill,
                glyph_size: 16.0,
                ink,
                label,
            };
            row = row.child(button(name("play"), look, click, window, cx));
        }
    }
    if let (true, Some(click)) = (overlay.request, on(TrayAction::Request)) {
        first += FIRST;
        row = row.child(
            Button::new(name("request"), i18n::tr("requests:requestMissing"))
                .variant(if dress == Dress::Flap {
                    ButtonVariant::Play
                } else {
                    ButtonVariant::Grey
                })
                .size(ButtonSize::Small)
                .icon(Icon::PlusBold)
                .on_click(stopping(click)),
        );
    }
    let side = side(room, first, offered.len());
    let rounds: Vec<AnyElement> = offered
        .into_iter()
        .map(|(gesture, click)| {
            let round = button(name(gesture.part), look(dress, &gesture, side), click, window, cx);
            let round = if gesture.in_flight {
                round.child(in_flight_dot(Scale(1.0)))
            } else {
                round
            };
            round.into_any_element()
        })
        .collect();
    row.children(rounds)
}

/// Le clic d'un bouton n'est pas celui de la carte.
fn stopping(click: Click) -> impl Fn(&gpui::ClickEvent, &mut Window, &mut App) + 'static {
    move |event, window, cx| {
        cx.stop_propagation();
        click(event, window, cx);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_narrow_card_drops_the_words_of_play_before_a_gesture() {
        // Une vignette de 272 : « Reprendre » et cinq ronds n'y tiennent pas, « ▶ » et cinq ronds si.
        assert!(!fits(252.0, FIRST_RESUME, 5));
        assert!(fits(252.0, SHORT, 5) && side(252.0, SHORT, 5) >= 28.0);
    }

    #[test]
    fn the_rounds_shrink_before_they_overflow_and_stay_easy_to_hit() {
        // Le volet de la maquette : 261 points, « Lire » et trois ronds.
        assert_eq!(side(261.0, FIRST, 3), 36.0);
        for (first, count) in [(FIRST, 5), (FIRST_RESUME, 4)] {
            let side = side(261.0, first, count);
            assert!(
                side >= 28.0 && first + count as f32 * (side + GAP) <= 262.0,
                "{first} {count} : {side}"
            );
        }
    }
}
