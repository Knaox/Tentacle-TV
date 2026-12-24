//! LA PAGE d'Octave, en vue à elle : la vue de l'adresse dans le défilement de la page. Elle ne se redessine que
//! pour ce qu'elle montre — un titre qui change, une pochette, un cœur, un survol —, jamais pour l'heure qui
//! passe.
use gpui::{AnyView, Context, IntoElement, Render, ScrollHandle, Subscription, Window, div, prelude::*, px};
use tentacle_gpui_kit::page;
use tentacle_gpui_kit::route::Route;

use crate::paths::View;
use crate::player::runtime::{self, OctavePlayer};
use crate::theme as oc;
use crate::views;

/// Sous cette largeur, la file ouverte passe PAR-DESSUS la page au lieu de la pousser.
const PUSHED_FROM: f32 = 1040.0;

/// Ce que la file ouverte prend à la page, à droite.
pub fn pushed(window: &Window, cx: &gpui::App) -> gpui::Pixels {
    let open = runtime::existing(cx).is_some_and(|player| player.read(cx).queue_open);
    let listening = tentacle_gpui_kit::route::current(cx).path == crate::paths::LISTENING;
    if open && !listening && f32::from(page::width(window)) >= PUSHED_FROM {
        oc::QUEUE_WIDTH
    } else {
        px(0.0)
    }
}

/// Ce qu'une page lit du lecteur : le titre en cours, joue-t-il, d'où vient la file.
type Heard = (Option<String>, bool, Option<String>);

fn heard(player: &OctavePlayer) -> Heard {
    (
        player.snapshot.current.as_ref().map(|track| track.key.clone()),
        player.snapshot.wants_play,
        player.queue.context_id.clone(),
    )
}

pub struct Body {
    view: AnyView,
    route: Route,
    scroll: ScrollHandle,
    heard: Heard,
    queue_open: bool,
    /// La portée a changé (Octave passe hors ligne, ou en revient) : la page se refait au prochain rendu.
    rebuild: bool,
    _subscriptions: Vec<Subscription>,
}

impl Body {
    pub fn new(route: &Route, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let player = runtime::get(cx);
        let subscriptions = vec![
            cx.observe(&player, |body, player, cx| {
                let player = player.read(cx);
                let (now, open) = (heard(player), player.queue_open);
                if (&now, open) != (&body.heard, body.queue_open) {
                    (body.heard, body.queue_open) = (now, open);
                    cx.notify();
                }
            }),
            crate::data::art::observe(cx),
            crate::data::likes::observe(cx),
            crate::components::track_menu::observe(cx),
            crate::components::fade::observe(cx),
            crate::data::scope::observe(cx, |body, cx| {
                body.rebuild = true;
                cx.notify();
            }),
            tentacle_gpui_kit::session::observe_faces(cx, |_, cx| cx.notify()),
        ];
        let (heard, queue_open) = {
            let player = player.read(cx);
            (heard(player), player.queue_open)
        };
        Self {
            view: views::build(route, window, cx),
            route: route.clone(),
            scroll: page::scroll(cx),
            heard,
            queue_open,
            rebuild: false,
            _subscriptions: subscriptions,
        }
    }
}

impl Render for Body {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        if std::mem::take(&mut self.rebuild) {
            // La vue de l'adresse, refaite pour la nouvelle portée (une page qu'elle ne sert plus mène à
            // l'accueil : `views::build`).
            self.view = views::build(&self.route, window, cx);
        }
        let listening = View::of(&self.route.path) == View::Listening;
        div()
            .id("octave-main")
            .size_full()
            .overflow_y_scroll()
            .track_scroll(&self.scroll)
            .pl(page::bleed())
            .pr(page::bleed_right() + pushed(window, cx))
            .child(
                div()
                    .w_full()
                    .when(!listening, |content| content.pb(oc::DOCK_ROOM))
                    .child(self.view.clone()),
            )
    }
}
