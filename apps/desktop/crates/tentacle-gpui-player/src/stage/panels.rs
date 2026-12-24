//! CE QUI S'OUVRE au-dessus du pied : le rayon des épisodes, le menu des pistes et de la qualité, les vitesses. Un seul à
//! la fois. Chacun monte en paraissant et redescend en partant ; rouvert ou refermé en route, il repart d'où il en est.

use std::time::{Duration, Instant};

use gpui::{
    AnyElement, App, Context, IntoElement, ParentElement, Pixels, StatefulInteractiveElement, Styled, Window, div, px,
};
use tentacle_gpui_kit::bar::{self, BarAction};
use tentacle_gpui_kit::{motion, t};

use super::PlayerStage;
use crate::chrome::panel::{option, panel, scroll, section};
use crate::chrome::quality::{PLAYBACK_RATES, format_rate};
use crate::chrome::shelf::{self, Shelf};
use crate::chrome::tokens::{PANEL_WIDTH, ease_lift, panel_bottom};
use crate::chrome::{Panel, View, choice};

/// Les vitesses n'ont qu'un mot par ligne : un panneau plus étroit.
const SPEED_WIDTH: Pixels = px(220.0);
/// L'entrée et la sortie, celle-ci plus vive : on a déjà choisi.
const OPEN: (Duration, Duration) = (Duration::from_millis(280), Duration::from_millis(150));
/// En dessous, rien ne se voit.
const SEEN: f32 = 0.001;
const ALL: [(Panel, &str); 3] = [
    (Panel::Episodes, "player-open-episodes"),
    (Panel::Settings, "player-open-settings"),
    (Panel::Speed, "player-open-speed"),
];

/// La place de ce qui flotte quand un panneau est ouvert : à côté de lui, ou au-dessus du rayon.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Room {
    pub beside: Option<Pixels>,
    pub above: Option<Pixels>,
}

impl PlayerStage {
    fn close_panel(&mut self, cx: &mut Context<Self>) {
        self.chrome.panel = None;
        cx.notify();
    }

    /// Les panneaux à l'écran : celui qu'on ouvre, et celui qui s'en va encore, chacun à son niveau. Une fois par image,
    /// avant tout dessin : le voile du rayon passe SOUS les commandes, le rayon par-dessus.
    pub(super) fn panel_levels(&self, window: &mut Window, cx: &mut Context<Self>) -> [(Panel, f32); 3] {
        ALL.map(|(which, key)| {
            let open = self.chrome.panel == Some(which);
            (
                which,
                motion::transition_in_out(key, open, OPEN, ease_lift(), window, cx),
            )
        })
    }

    /// Le voile du rayon des épisodes, s'il est là.
    pub(super) fn shelf_veil(&self, view: &View, levels: &[(Panel, f32); 3]) -> Option<impl IntoElement + use<>> {
        let dressed = self.chrome.presence.level(Instant::now(), 0);
        let (_, level) = levels.iter().find(|(which, _)| *which == Panel::Episodes)?;
        (*level > SEEN).then(|| shelf::veil(Shelf::of(view.size), level * dressed))
    }

    /// Les panneaux, chacun à son niveau. Ils s'effacent avec les commandes.
    pub(super) fn panel_layers(
        &mut self,
        view: &View,
        levels: [(Panel, f32); 3],
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Vec<AnyElement> {
        let dressed = self.chrome.presence.level(Instant::now(), 0);
        let mut layers = Vec::new();
        for (which, level) in levels {
            if level <= SEEN {
                if which == Panel::Settings {
                    self.rest_settings();
                }
                continue;
            }
            let body = match which {
                Panel::Episodes => self.episodes_shelf(view, level, window, cx),
                Panel::Settings => self.settings_panel(view, level, window, cx),
                Panel::Speed => self.speed_panel(view, level, window, cx).into_any_element(),
            };
            let layer = div().absolute().inset_0().opacity(dressed).child(body);
            layers.push(layer.into_any_element());
        }
        layers
    }

    /// Ce que laisse le panneau ouvert, le nôtre ou la discussion du groupe, à ce qui flotte au-dessus du pied.
    pub(super) fn room(&self, cx: &App) -> Room {
        let beside = |width: Pixels| Room {
            beside: Some(width),
            above: None,
        };
        match self.chrome.panel {
            Some(Panel::Settings) => beside(choice::WIDTH),
            Some(Panel::Speed) => beside(SPEED_WIDTH),
            Some(Panel::Episodes) => Room {
                beside: None,
                above: Some(panel_bottom() + px(Shelf::of(self.area()).height())),
            },
            None if bar::is_open(BarAction::GroupChat, cx) => beside(PANEL_WIDTH),
            None => Room::default(),
        }
    }

    /// Les onze vitesses, la courante cochée ; choisir referme le panneau.
    fn speed_panel(&self, view: &View, level: f32, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let rows: Vec<_> = PLAYBACK_RATES
            .into_iter()
            .enumerate()
            .map(|(rank, rate)| {
                let active = (rate - view.rate).abs() < 0.001;
                let label = div().child(format_rate(rate));
                option(window, cx, ("player-rate", rank), active, label, None).on_click(cx.listener(
                    move |stage, _, _, cx| {
                        if let Some(playing) = &stage.playing {
                            playing.player.update(cx, |player, _| player.set_rate(rate));
                        }
                        stage.close_panel(cx);
                    },
                ))
            })
            .collect();
        panel("player-speed", SPEED_WIDTH, view.size.height, level)
            .child(scroll("player-speed-scroll").child(section(t!("player:speed"), rows)))
    }
}
