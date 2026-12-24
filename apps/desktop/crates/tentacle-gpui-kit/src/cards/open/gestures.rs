//! LES GESTES d'une carte ouverte, dans l'ordre du modèle partagé (rendu par le moteur, `CardOverlay`) : lire,
//! demander, Ma liste, favori, vu, puis les extras. Une seule rangée, un seul habit, aux couleurs du film : les mêmes
//! boutons au survol et pendant la bande-annonce. Rien n'est décidé ici.
use gpui::{AnyElement, App, Div, SharedString, Window, div, prelude::*, px};
use tentacle_client::{CardOverlay, CardTrayExtra, DeviceItemState, keep_button_look};

use crate::cards::frame::Scale;
use crate::cards::keep_mark::{in_flight_dot, keep_glyph};
use crate::cards::preview::panel::{Round, button};
use crate::cards::tray::{Click, TrayAction, slot, toggle_glyph, toggle_label_key};
use crate::components::{Button, ButtonSize, ButtonVariant};
use crate::theme;
use crate::{Icon, i18n};

/// Le titre, ce qu'on en sait.
#[derive(Clone, Copy)]
pub struct About<'a> {
    pub name: &'a str,
    pub episode: bool,
    /// `[Ma liste, favori, vu]`, gestes en vol compris.
    pub states: [bool; 3],
    pub device: Option<DeviceItemState>,
}

/// Un geste en rond : son nom dans la rangée, ce qu'il montre, ce qu'il fait.
pub struct RoundAct {
    pub part: SharedString,
    pub glyph: Icon,
    pub label: String,
    pub on: bool,
    pub in_flight: bool,
    pub click: Click,
}

/// Le premier geste, avec ses mots quand ils tiennent.
pub struct Lead {
    pub part: SharedString,
    pub words: String,
    pub label: String,
    pub glyph: Icon,
    /// La place à lui compter.
    pub width: f32,
    pub click: Click,
}

impl Lead {
    /// La place d'un petit bouton qui dit `words`. PUR.
    pub fn width_of(words: &str) -> f32 {
        56.0 + words.chars().count() as f32 * 7.4
    }
}

/// Les gestes en ronds d'un titre de la bibliothèque, après « Lire » et « Demander », ceux que `on` sait faire.
fn rounds(overlay: &CardOverlay, about: &About<'_>, on: &impl Fn(TrayAction) -> Option<Click>) -> Vec<RoundAct> {
    let mut acts = Vec::new();
    let mut offer = |action, part: &'static str, glyph, label, lit, in_flight| {
        if let Some(click) = on(action) {
            acts.push(RoundAct {
                part: part.into(),
                glyph,
                label,
                on: lit,
                in_flight,
                click,
            });
        }
    };
    for kind in overlay.toggles.iter().copied() {
        let lit = about.states[slot(kind)];
        let label = i18n::tr(toggle_label_key(kind, lit));
        offer(
            TrayAction::Toggle(kind),
            kind.as_str(),
            toggle_glyph(kind, lit),
            label,
            lit,
            false,
        );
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
        let (lit, in_flight) = (offline && keep.on_device, offline && keep.in_flight);
        offer(action, part, glyph, i18n::tr(key), lit, in_flight);
        // Sur l'appareil en entier : « Retirer de cet appareil » juste après (M-14).
        if offline && keep.on_device {
            let label = i18n::tr("offline:remove");
            offer(TrayAction::RemoveFromDevice, "remove", Icon::Trash, label, false, false);
        }
    }
    acts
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

/// `over` : la bande-annonce est derrière (0 à 1). Un fond sombre et une encre blanche, qui se lisent sur la neige
/// comme sur la nuit ; rien d'autre ne change.
fn look(gesture: &RoundAct, side: f32, over: f32) -> Round {
    let p = theme::palette();
    let mix = |rest, film| crate::motion::mix_rgba(rest, film, over);
    Round {
        side,
        rest: mix(p.cta_secondary_bg, theme::hex_alpha(0x141416, 0.62)),
        hover: mix(p.cta_secondary_bg_hover, theme::hex_alpha(0x2C2C30, 0.8)),
        face: None,
        glyph: gesture.glyph,
        glyph_size: (side * 0.48).round(),
        ink: if gesture.on {
            p.accent
        } else {
            mix(p.text_primary, theme::hex(0xFFFFFF))
        },
        label: gesture.label.clone(),
    }
}

/// La rangée de gestes d'un titre de la bibliothèque, dans `fit.0` points ; `fit.1` :
/// la bande-annonce est derrière (0 à 1). `id` : le préfixe de leurs noms
/// (`<id>.play`…) ; `on` : le geste de chacun, `None` s'il n'en a pas ici.
pub fn row(
    id: &str,
    (overlay, about): (&CardOverlay, About<'_>),
    fit: (f32, f32),
    on: impl Fn(TrayAction) -> Option<Click>,
    window: &mut Window,
    cx: &mut App,
) -> Div {
    let acts = rounds(overlay, &about, &on);
    // Une carte ouverte lit toujours : le clic, lui, ouvre la fiche.
    let play = overlay.play.as_ref().and_then(|play| {
        let words = i18n::tr(&format!("cards:{}", play.label_key));
        Some(Lead {
            part: "play".into(),
            label: format!("{words} — {}", about.name),
            words,
            glyph: Icon::PlayFill,
            width: if play.label_key == "resume" {
                FIRST_RESUME
            } else {
                FIRST
            },
            click: on(TrayAction::Play)?,
        })
    });
    if let (true, Some(click)) = (overlay.request, on(TrayAction::Request)) {
        let words = i18n::tr("requests:requestMissing");
        let ask = Lead {
            part: "request".into(),
            label: format!("{words} — {}", about.name),
            width: Lead::width_of(&words),
            words,
            glyph: Icon::PlusBold,
            click,
        };
        return lay(id, play.into_iter().chain([ask]).collect(), acts, fit, window, cx);
    }
    lay(id, play.into_iter().collect(), acts, fit, window, cx)
}

/// Pose des gestes, dans `room` points : les premiers avec leurs mots (le premier est le principal), puis les
/// ronds, qui se resserrent. Quand tout ne tient pas, ce sont les mots qui partent, jamais un geste.
pub fn lay(
    id: &str,
    leads: Vec<Lead>,
    acts: Vec<RoundAct>,
    (room, over): (f32, f32),
    window: &mut Window,
    cx: &mut App,
) -> Div {
    let name = |part: &str| SharedString::from(format!("{id}.{part}"));
    let mut row = div().flex().flex_none().items_center().gap(px(GAP));
    let between = GAP * leads.len().saturating_sub(1) as f32;
    let wordy = leads.iter().map(|lead| lead.width).sum::<f32>() + between;
    let words = fits(room, wordy, acts.len());
    let first = if words {
        wordy
    } else {
        SHORT * leads.len() as f32 + between
    };
    for (rank, lead) in leads.into_iter().enumerate() {
        if words {
            let variant = if rank == 0 {
                ButtonVariant::Play
            } else {
                ButtonVariant::Grey
            };
            let button = Button::new(name(&lead.part), lead.words)
                .variant(variant)
                .size(ButtonSize::Small);
            row = row.child(button.icon(lead.glyph).title(lead.label).on_click(stopping(lead.click)));
            continue;
        }
        let look = Round {
            side: SHORT,
            rest: theme::hex_alpha(0xFFFFFF, 0.0),
            hover: theme::hex_alpha(0xFFFFFF, 0.0),
            face: Some(theme::cta_brand_gradient()),
            glyph: lead.glyph,
            glyph_size: 16.0,
            ink: theme::palette().cta_brand_fg,
            label: lead.label,
        };
        row = row.child(button(name(&lead.part), look, lead.click, window, cx));
    }
    let side = side(room, first, acts.len());
    let rounds: Vec<AnyElement> = acts
        .into_iter()
        .map(|act| {
            let look = look(&act, side, over);
            let round = button(name(&act.part), look, act.click, window, cx);
            let round = if act.in_flight {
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
