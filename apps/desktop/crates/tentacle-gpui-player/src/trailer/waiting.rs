//! L'ATTENTE d'une bande-annonce : celle du film (`stage::wait`) — l'image d'où l'on vient en pleine lumière, une barre
//! qui se remplit de ce qui est vraiment prêt. Une bande-annonce n'est pas le film : pas de ruban.

use std::time::Instant;

use gpui::{Bounds, Context, Div, Pixels, Size, Window, point, px};
use tentacle_gpui_kit::{device, t};

use super::stage::{Shown, TrailerStage};
use crate::chrome::loading::{Loading, Scene, loading};
use crate::chrome::still::{Still, between, drift, ground, video_frame};
use crate::chrome::timeline::Painting;
use crate::contract::PlayerPhase;
use crate::stage::wait::Step;

impl TrailerStage {
    fn step(&self, started: bool, cx: &Context<Self>) -> Step {
        let state = self.player.read(cx).state();
        match (&self.shown, state.phase) {
            _ if started => Step::Shown,
            (Shown::Loading, _) if self.choices.is_empty() => Step::Asking,
            (Shown::Loading, _) => Step::Known,
            (_, PlayerPhase::Ready) if state.video.is_some() => Step::Decoded,
            (_, PlayerPhase::Ready) => Step::Open,
            _ => Step::Agreed,
        }
    }

    pub(super) fn waiting_layer(
        &mut self,
        area: Size<Pixels>,
        started: bool,
        now: Instant,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Option<Div> {
        if self.shown == Shown::Unavailable {
            self.waited = false;
            return None;
        }
        if !started {
            self.waited = true;
        }
        if !self.waited {
            return None;
        }
        let step = self.step(started, cx);
        let Some(look) = self.wait.look(now, step, false, device::reduced_motion()) else {
            self.waited = false;
            self.wait = Default::default();
            return None;
        };
        window.request_animation_frame();
        let whole = Bounds::new(point(px(0.0), px(0.0)), area);
        let video = self.player.read(cx).state().video.as_ref();
        let aspect = video
            .filter(|video| video.height > 0)
            .map(|video| video.width as f32 / video.height as f32);
        let frame = aspect.map_or(whole, |aspect| between(whole, video_frame(area, aspect), look.framed));
        let layers = self.here.iter().map(|picture| Still {
            image: picture.image.clone(),
            alpha: 1.0,
        });
        let layer = loading(
            Loading {
                size: area,
                scene: Some(Scene {
                    under: None,
                    alpha: 1.0,
                    layers: layers.collect(),
                    frame,
                    scale: drift(look.age),
                    ground: ground(),
                    backed: look.covers(),
                }),
                // Son titre est en haut, avec la sortie, dès la première image.
                title: None,
                logo: None,
                subtitle: None,
                ribbon: None,
                painting: Painting {
                    painted: look.painted,
                    breath: look.breath,
                },
                words: look.words,
                shade: look.shade,
                // La barre d'une bande-annonce se fond avec son image.
                band: look.lands.unwrap_or(look.band),
                phrase: look.tells.then(|| t!("player:chrome.wait.trailer").into()),
                actions: Vec::new(),
            },
            window,
        );
        Some(gpui::Styled::opacity(layer, look.still))
    }
}
