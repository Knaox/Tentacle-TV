//! LE GLISSEMENT des colonnes : quel profil est désigné (le pointeur, sinon le clavier), et de quelle
//! répartition à quelle autre la rangée est en route (600 ms, `.who a { transition: flex-grow .6s }`).
//! Mouvement réduit : la répartition est posée d'un coup.
use std::time::{Duration, Instant};

use gpui::{Context, Window};
use tentacle_gpui_kit::{device, theme};

use super::screen::WhoIsWatching;
use super::strips::{self, Focus};

const SLIDE: Duration = Duration::from_millis(600);
/// Le profil choisi prend toute la fenêtre : plus vif, le rideau d'arrivée le suit.
const OPEN: Duration = Duration::from_millis(380);

#[derive(Default)]
pub(super) struct Glide {
    hovered: Option<usize>,
    /// La dernière touche venait du clavier : son profil est désigné.
    keyboard: bool,
    toward: Option<Focus>,
    from: Vec<f32>,
    since: Option<Instant>,
}

impl WhoIsWatching {
    pub(super) fn focus_of(&self) -> Focus {
        let tiles = self.listing.get().map_or(&[][..], |listing| &listing.tiles);
        if let Some(chosen) = self
            .entering
            .as_ref()
            .and_then(|id| tiles.iter().position(|tile| &tile.id == id))
        {
            return Focus::Alone(chosen);
        }
        match self.glide.hovered {
            Some(index) if index < tiles.len() => Focus::Lit(index),
            _ if self.glide.keyboard => Focus::Lit(self.focused.min(tiles.len().saturating_sub(1))),
            _ => Focus::None,
        }
    }

    /// Le profil choisi s'ouvre : où il en est, de 0 à 1.
    pub(super) fn opening_part(&self) -> f32 {
        let part = self
            .glide
            .since
            .map_or(1.0, |since| since.elapsed().as_secs_f32() / OPEN.as_secs_f32());
        theme::ease_out()(part.min(1.0))
    }

    /// Ce qu'il lui reste à s'ouvrir.
    pub(super) fn opening_left(&self) -> Duration {
        let since = self.glide.since.filter(|_| self.entering.is_some());
        since.map_or(Duration::ZERO, |since| OPEN.saturating_sub(since.elapsed()))
    }

    /// Les largeurs des colonnes à CETTE image ; en demande une autre tant qu'elles bougent.
    pub(super) fn widths_now(&mut self, count: usize, room: f32, window: &Window) -> Vec<f32> {
        let focus = self.focus_of();
        let goal = strips::widths(count, focus, room);
        if self.glide.toward != Some(focus) {
            let first = self.glide.toward.is_none();
            self.glide.from = if first {
                goal.clone()
            } else {
                self.glide_at(self.glide.toward.unwrap_or(focus), count, room)
            };
            self.glide.since = (!first && !device::reduced_motion()).then(Instant::now);
            self.glide.toward = Some(focus);
        }
        let now = self.glide_at(focus, count, room);
        if self.glide.since.is_some() {
            window.request_animation_frame();
        }
        now
    }

    fn glide_at(&mut self, focus: Focus, count: usize, room: f32) -> Vec<f32> {
        let goal = strips::widths(count, focus, room);
        let Some(since) = self.glide.since else {
            return goal;
        };
        let length = if matches!(focus, Focus::Alone(_)) { OPEN } else { SLIDE };
        let t = since.elapsed().as_secs_f32() / length.as_secs_f32();
        if t >= 1.0 {
            self.glide.since = None;
            return goal;
        }
        strips::between(&self.glide.from, &goal, theme::ease_out()(t))
    }

    pub(super) fn hover(&mut self, index: usize, on: bool, cx: &mut Context<Self>) {
        let next = if on {
            Some(index)
        } else {
            self.glide.hovered.filter(|hovered| *hovered != index)
        };
        if next != self.glide.hovered {
            self.glide.hovered = next;
            if on {
                self.glide.keyboard = false;
                self.focused = index;
            }
            cx.notify();
        }
    }

    /// Une flèche : la première désigne le profil du moment, les suivantes avancent.
    pub(super) fn move_focus(&mut self, next: usize, cx: &mut Context<Self>) {
        if self.glide.keyboard || self.glide.hovered.is_some() {
            self.focused = next;
        }
        self.glide.keyboard = true;
        self.glide.hovered = None;
        self.show_focused();
        cx.notify();
    }
}
