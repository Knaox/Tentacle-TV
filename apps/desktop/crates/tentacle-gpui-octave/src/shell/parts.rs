//! Les trois morceaux du cadre d'Octave, chacun dans sa vue : le rail, la page au centre, la file à droite. Un
//! défilement ne redessine que ce qui défile ; un changement d'Octave les redessine tous.
use gpui::{AnyElement, AnyView, Context, StyleRefinement, Window, div, prelude::*, px};
use tentacle_gpui_kit::carry::{self, pane};
use tentacle_gpui_kit::page;

use super::{OctavePage, queue_panel, sidebar};
use crate::theme as oc;

pub(super) struct Parts {
    pub(super) main: pane::Pane,
    rail: AnyView,
    queue: AnyView,
}

impl Parts {
    pub(super) fn new(cx: &mut Context<OctavePage>) -> Self {
        let page = cx.entity();
        Self {
            main: pane::Pane::new("octave-main", &page::scroll(cx), OctavePage::main, cx),
            rail: pane::filling_part(&page, OctavePage::rail, cx),
            queue: pane::filling_part(&page, OctavePage::queue, cx),
        }
    }

    pub(super) fn rail(&self) -> impl IntoElement + use<> {
        let place = StyleRefinement::default().w(oc::SIDEBAR_WIDTH).h_full().flex_none();
        carry::carry_in(self.rail.clone(), place)
    }

    pub(super) fn queue(&self) -> AnyElement {
        let content = carry::carry_in(self.queue.clone(), StyleRefinement::default().size_full());
        queue_panel::island(content)
    }
}

impl OctavePage {
    fn main(&mut self, _: &mut Window, _: &mut Context<Self>) -> AnyElement {
        div()
            .pb(oc::DOCK_ROOM)
            .when(self.scrollable, |content| content.pr(px(page::SCROLLBAR_WIDTH)))
            .child(self.view.clone())
            .into_any_element()
    }

    fn rail(&mut self, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let playlists = self.playlists.get().map(Vec::as_slice).unwrap_or_default();
        crate::data::playlist_add::remember(playlists, cx);
        sidebar::sidebar(playlists, window, cx).into_any_element()
    }

    fn queue(&mut self, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let (player, queue) = (self.player.clone(), self.player.read(cx).queue.clone());
        let close = move |cx: &mut gpui::App| {
            player.update(cx, |player, cx| {
                player.queue_open = false;
                cx.notify();
            });
        };
        queue_panel::queue_panel(&queue, close, window, cx).into_any_element()
    }
}
