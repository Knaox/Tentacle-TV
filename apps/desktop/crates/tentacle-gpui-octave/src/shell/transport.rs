//! Le transport : aléatoire, précédent, Lecture/Pause (le dégradé des gestes), suivant, répétition ; un état
//! ACTIF à la couleur vive, avec son point dessous. Et les boutons ronds de la barre de lecture (36 px,
//! secondaire → primaire au survol).

use gpui::{Div, ElementId, Stateful, div, prelude::*, px};
use tentacle_gpui_kit::components::{self, ButtonSize, ButtonVariant, IconButton};
use tentacle_gpui_kit::icons::{Icon, icon};
use tentacle_gpui_kit::t;

use crate::player::actions;
use crate::player::runtime::OctavePlayer;
use crate::theme as oc;

/// Un bouton rond de 36 px (`h-9 w-9 rounded-full`), d'une icône ; `on` : actif à la teinte franche.
pub fn round_button(
    id: impl Into<ElementId>,
    glyph: Icon,
    size: f32,
    on: bool,
    enabled: bool,
    tip: String,
) -> Stateful<Div> {
    let night = oc::palette();
    let p = night.base;
    let color = if on { night.accent } else { p.text_secondary };
    let group: ElementId = id.into();
    let name = group.to_string();
    let button = div()
        .id(group)
        .group(name.clone())
        .relative()
        .flex()
        .flex_none()
        .size_9()
        .items_center()
        .justify_center()
        .rounded_full()
        .tooltip(components::tip(tip))
        .children(tentacle_gpui_kit::bench::probe(name.clone()))
        .child({
            let glyph = icon(glyph, px(size), color);
            if on || !enabled {
                glyph
            } else {
                glyph.group_hover(name.clone(), move |style| style.text_color(p.text_primary))
            }
        })
        .children(on.then(|| {
            // Le point d'un état actif (`absolute bottom-0.5 h-1 w-1 bg-octave-accent`).
            div()
                .absolute()
                .bottom(px(2.0))
                .size_1()
                .rounded_full()
                .bg(night.accent)
        }));
    if enabled {
        button.cursor_pointer()
    } else {
        button.opacity(0.4)
    }
}

/// Le bouton Lecture/Pause (`.btn.r.k`) : 44 dans la barre, 56 à l'écoute.
fn play_button(wants_play: bool, enabled: bool, big: bool) -> IconButton {
    let glyph = if wants_play { Icon::PauseFill } else { Icon::PlayFill };
    IconButton::new(if big { "octave-play-lg" } else { "octave-play" }, glyph)
        .variant(ButtonVariant::Play)
        .size(if big { ButtonSize::Large } else { ButtonSize::Medium })
        .disabled(!enabled)
        .title(t!(if wants_play {
            "music:player.pause"
        } else {
            "music:player.play"
        }))
        .on_click(|_, _, cx| actions::simple("toggle", cx))
}

/// Le transport ; `big` : celui du lecteur « en cours » (`size="lg"` : Lecture 64, gestes 24 et 20, `gap-6`).
pub fn transport(player: &OctavePlayer, big: bool) -> Div {
    let (skip, toggle, gap) = if big { (24.0, 20.0, 12.0) } else { (18.0, 17.0, 4.0) };
    let has_track = player.snapshot.current.is_some();
    let shuffle = player.queue.shuffle;
    let repeat = player.queue.repeat.as_str();
    let repeat_tip = match repeat {
        "all" => t!("music:player.repeatAll"),
        "one" => t!("music:player.repeatOne"),
        _ => t!("music:player.repeatOff"),
    };
    div()
        .flex()
        .items_center()
        .justify_center()
        .gap(px(gap))
        .child(
            round_button(
                "octave-shuffle",
                Icon::Shuffle,
                toggle,
                shuffle,
                true,
                t!(if shuffle {
                    "music:player.shuffleOff"
                } else {
                    "music:player.shuffleOn"
                }),
            )
            .on_click(|_, _, cx| actions::toggle_shuffle(cx)),
        )
        .child(
            round_button(
                "octave-previous",
                Icon::SkipBackFill,
                skip,
                false,
                has_track,
                t!("music:player.previous"),
            )
            .when(has_track, |button| {
                button.on_click(|_, _, cx| actions::simple("previous", cx))
            }),
        )
        .child(play_button(player.snapshot.wants_play, has_track, big))
        .child(
            round_button(
                "octave-next",
                Icon::SkipForwardFill,
                skip,
                false,
                has_track,
                t!("music:player.next"),
            )
            .when(has_track, |button| {
                button.on_click(|_, _, cx| actions::simple("next", cx))
            }),
        )
        .child(
            round_button(
                "octave-repeat",
                if repeat == "one" {
                    Icon::RepeatOnce
                } else {
                    Icon::Repeat
                },
                toggle,
                repeat != "off",
                true,
                repeat_tip,
            )
            .on_click(|_, _, cx| actions::cycle_repeat(cx)),
        )
}
