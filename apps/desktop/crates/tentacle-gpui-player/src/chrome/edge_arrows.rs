//! LES FLÈCHES DE BORD du rayon des épisodes et de ses saisons : au survol de la bande, du côté qui déborde.
//!
//! **Une flèche ne s'en va jamais sous la souris** (25/12, Damien : « on clique dessus et il disparaît dès le hover, il
//! revient »). Elle couvre la bande dont le survol la fait paraître : posée dessus, la souris n'était plus « dans » la
//! bande, la flèche partait, rendait le survol, revenait — l'appui et le relâché ne tombaient plus sur le même bouton.
//! Sa zone tient donc le survol d'après sa PLACE (`motion::hover_held`), comme les rangées de l'accueil (`rail/arrow`).
//!
//! Sa zone est plus large que son rond et prend toute la hauteur : on vise sans regarder, et la carte dessous n'en sait
//! rien. Au bout de la bande la flèche s'efface, mais la zone où elle était reste sous la souris qui n'a pas bougé : un
//! clic de trop ne lance pas le dernier épisode.

use gpui::{
    AnyElement, App, Bounds, ClickEvent, InteractiveElement, IntoElement, ParentElement, ScrollHandle, SharedString,
    StatefulInteractiveElement, Styled, Window, div, point, prelude::FluentBuilder, px, size,
};
use tentacle_gpui_kit::motion::HoverTrack;
use tentacle_gpui_kit::rail::arrow::{Hot, holds, hot_in, recheck_by};
use tentacle_gpui_kit::rail::scroll::ScrollSide;
use tentacle_gpui_kit::{Icon, bench, icon, motion, theme};

use super::tokens::{HOVER, fg, ink, ink_hover};

/// Une bande déborde au-delà de ceci (`EDGE_EPSILON`).
const EPSILON: f32 = 4.0;
/// Du bord de la fenêtre au rond.
const ASIDE: f32 = 8.0;
/// En dessous, rien ne se voit.
const SEEN: f32 = 0.001;

/// Les flèches d'une bande : leurs noms (à gauche, à droite), le côté de leur rond, la largeur de leur zone.
#[derive(Clone, Copy, Debug)]
pub struct Arrows {
    pub ids: (&'static str, &'static str),
    pub disc: f32,
    pub zone: f32,
}

/// Celles des images : la zone finit un peu après la marge de la page.
pub const CARDS: Arrows = Arrows {
    ids: ("player-cards-left", "player-cards-right"),
    disc: 44.0,
    zone: 60.0,
};
/// Celles des saisons, sur leur ligne.
pub const SEASONS: Arrows = Arrows {
    ids: ("player-seasons-left", "player-seasons-right"),
    disc: 28.0,
    zone: 44.0,
};

/// Ce que les flèches couvrent d'une bande : `height` points de haut, à `top` de son bord. Lu là où la bande EST.
#[derive(Clone)]
pub struct Frame {
    pub band: ScrollHandle,
    pub top: f32,
    pub height: f32,
}

impl Frame {
    fn hot(&self, zone: f32, window: &Window) -> Hot {
        let band = self.band.bounds();
        let image = Bounds::new(
            point(band.origin.x, band.origin.y + px(self.top)),
            size(band.size.width, px(self.height)),
        );
        hot_in(window.mouse_position(), image, zone)
    }
}

/// Où l'on en est, à cette image : ce qu'on voit des flèches, la zone sous la souris, et l'écoute à poser sur la bande.
pub struct EdgeHover {
    level: f32,
    hot: Hot,
    frame: Frame,
    pub track: HoverTrack,
}

impl Arrows {
    /// Le survol de la bande que les flèches bordent.
    pub fn hover(&self, frame: Frame, window: &mut Window, cx: &mut App) -> EdgeHover {
        let hot = frame.hot(self.zone, window);
        let key = SharedString::from(format!("{}.shown", self.ids.0));
        let (level, track) = motion::hover_held(
            key,
            hot.is_some(),
            (theme::DURATION_HOVER, theme::DURATION_HOVER),
            theme::ease_css(),
            window,
            cx,
        );
        EdgeHover {
            level,
            hot,
            frame,
            track,
        }
    }

    /// Les flèches, dans un cadre qui a la place de `frame` : `scrolled` sur `reach`, et le geste de chacune.
    pub fn draw(
        &self,
        hover: &EdgeHover,
        (scrolled, reach): (f32, f32),
        window: &mut Window,
        cx: &mut App,
        go: impl Fn(ScrollSide) -> Click,
    ) -> Vec<AnyElement> {
        let mut out = Vec::new();
        for side in [ScrollSide::Left, ScrollSide::Right] {
            let more = continues(side, scrolled, reach);
            out.extend(self.arrow(side, more, hover, window, cx, go(side)));
        }
        // La place de la bande n'est connue qu'après la mise en page : née sous une souris arrêtée, elle se relit.
        let (frame, zone) = (hover.frame.clone(), self.zone);
        let read = move |window: &Window| frame.hot(zone, window);
        out.push(recheck_by(read, hover.hot, |window, _| window.refresh()).into_any_element());
        out
    }

    /// Un rond d'encre, à cheval sur la marge, dans sa zone.
    fn arrow(
        &self,
        side: ScrollSide,
        more: bool,
        hover: &EdgeHover,
        window: &mut Window,
        cx: &mut App,
        go: Click,
    ) -> Option<AnyElement> {
        let left = side == ScrollSide::Left;
        let id = if left { self.ids.0 } else { self.ids.1 };
        // La zone ne survit à sa flèche que sous la souris qui y était déjà.
        let kept = window.use_keyed_state(SharedString::from(format!("{id}.kept")), cx, |_, _| false);
        let covers = holds(side, more, hover.hot.filter(|_| *kept.read(cx)));
        kept.update(cx, |kept, _| *kept = covers && hover.hot == Some(side));
        let there = motion::transition(
            SharedString::from(format!("{id}.there")),
            more,
            HOVER,
            theme::ease_css(),
            window,
            cx,
        );
        let (aimed, track) = motion::hover(
            SharedString::from(format!("{id}.hover")),
            (HOVER, HOVER),
            theme::ease_css(),
            window,
            cx,
        );
        let seen = hover.level * there;
        // La zone est là dès que la bande continue, avant même que la flèche se voie : une main vive clique dans l'image
        // où elle arrive.
        if seen <= SEEN && !covers {
            return None;
        }
        let glyph = if left { Icon::CaretLeft } else { Icon::CaretRight };
        let disc = div()
            .relative()
            .size(px(self.disc))
            .flex()
            .items_center()
            .justify_center()
            .rounded(theme::RADIUS_PILL)
            .bg(motion::mix_rgba(ink(), ink_hover(), aimed))
            .opacity(seen)
            .child(icon(glyph, px(self.disc * 0.44), fg()));
        let place = div()
            .absolute()
            .top_0()
            .bottom_0()
            .w(px(self.zone))
            .flex()
            .items_center();
        let place = if left {
            place.left_0().pl(px(ASIDE))
        } else {
            place.right_0().pr(px(ASIDE)).justify_end()
        };
        if !covers {
            return Some(place.child(disc).into_any_element());
        }
        let place = place
            .id(id)
            // Rien dessous ne voit la souris ; la molette continue vers la bande.
            .block_mouse_except_scroll()
            .children(bench::probe(id))
            .on_hover(track)
            .on_click(move |event, window, cx| {
                cx.stop_propagation();
                go(event, window, cx);
            })
            .when(more, |place| place.cursor_pointer())
            .child(disc);
        Some(place.into_any_element())
    }
}

pub type Click = Box<dyn Fn(&ClickEvent, &mut Window, &mut App)>;

/// La bande continue-t-elle de ce côté ? PUR.
fn continues(side: ScrollSide, scrolled: f32, reach: f32) -> bool {
    match side {
        ScrollSide::Left => scrolled > EPSILON,
        ScrollSide::Right => scrolled < reach - EPSILON,
    }
}

#[cfg(test)]
#[path = "edge_arrows_tests.rs"]
mod tests;
