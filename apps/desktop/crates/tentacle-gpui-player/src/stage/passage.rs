//! LE PASSAGE entre la page et le film (`shell/voyage`), vu du lecteur :
//!
//! - **à l'entrée**, l'attente montre d'emblée l'image d'où le film s'ouvre (`Arrived::here`) et le dit à la coquille :
//!   elle peut paraître. Elle reste pleine tant que l'image s'ouvre à toute la fenêtre, puis, dès que mpv a sa première
//!   image, elle se fond sur le film. Rien n'est coupé, rien n'est retardé : la vidéo joue déjà dessous ;
//! - **à la sortie**, l'image du film à cet instant est demandée à mpv, d'un autre fil, et c'est elle qui se replie dans
//!   la page ou dans la carte. Pas là en `PATIENCE`, on sort sans elle.
use std::time::{Duration, Instant};

use gpui::{App, Bounds, Context, FutureExt, Pixels, Size, Window, point, px};
use tentacle_gpui_kit::arrival::{self, Picture};
use tentacle_gpui_kit::{device, images, page, route};

use super::PlayerStage;
use super::landing::Landing;
use super::wait::{Look, Step, Wait};
use crate::chrome::poster::Here;
use crate::chrome::still::give_back;

/// Le plus long qu'une sortie attende l'image du film.
const PATIENCE: Duration = Duration::from_millis(120);
/// Une page sans image (son serveur est lent) ne reste pas figée derrière l'attente : passé ce temps, l'attente se montre
/// sans elle, et l'image y paraît en fondu quand elle vient.
const BARE_AFTER: Duration = Duration::from_millis(180);
/// La largeur, en pixels, de l'image qui se replie.
pub(super) const STILL: usize = 1920;

#[derive(Default)]
pub(super) struct Passage {
    gate: Option<page::ArrivalClaim>,
    since: Option<Instant>,
    /// L'attente était à l'écran à l'image d'avant, et son déroulé.
    veiled: bool,
    pub(super) wait: Wait,
    /// La barre de l'attente, devenue celle du film qui vient d'arriver.
    pub(super) landing: Option<Landing>,
    /// L'épisode quitté : sa dernière image, où l'image du suivant vient se fondre.
    pub(super) parting: Option<std::sync::Arc<gpui::RenderImage>>,
    /// La lecture de l'épisode suivant est déjà en préparation.
    pub(super) next_prepared: bool,
    /// La place de la vidéo dans la fenêtre.
    area: Size<Pixels>,
    /// L'image du film est demandée : on sort dès qu'elle est là.
    going: bool,
}

impl Passage {
    /// L'image de l'épisode quitté ne sert plus.
    fn give_back(&mut self, cx: &mut App) {
        give_back(self.parting.take(), cx);
    }
}

impl PlayerStage {
    /// La page du film naît : elle dira elle-même quand elle peut se montrer.
    pub(super) fn enter_passage(&mut self, cx: &mut Context<Self>) {
        self.passage.give_back(cx);
        self.passage = Passage {
            gate: Some(page::claim_arrival(cx)),
            since: Some(Instant::now()),
            ..Passage::default()
        };
    }

    /// Ce qu'on voit de l'attente à cette image : `None`, plus rien.
    pub(super) fn veil(
        &mut self,
        started: bool,
        area: Size<Pixels>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Option<Look> {
        self.passage.area = area;
        // Le film ne s'ouvre d'une image que si la page d'avant en avait une. Sinon, rien ne l'amène : dès que la vidéo est
        // là, elle se montre.
        let sailing = page::transition_in_progress(cx) && self.film.backdrop.here.0.is_some();
        if !started || sailing {
            self.passage.veiled = true;
        }
        if !self.passage.veiled {
            return None;
        }
        self.tell_ready(started, area, window, cx);
        let (now, calm) = (Instant::now(), device::reduced_motion());
        // Le voyage porte encore l'image : l'attente commence quand elle est posée.
        if sailing {
            self.passage.wait.hold();
        }
        let step = if started && !sailing {
            Step::Shown
        } else {
            self.step(cx)
        };
        let look = self.passage.wait.look(now, step, calm);
        if look.is_none() {
            self.passage.veiled = false;
            self.passage.wait = Wait::default();
            self.passage.give_back(cx);
            // L'image d'où l'on venait est rendue : elle ne sert plus.
            self.arrived.here = Here::default();
            self.film.backdrop.here = Here::default();
            self.let_go_of_the_still(cx);
            return None;
        }
        match look.and_then(|look| Some((look.painted, look.lands?))) {
            Some((painted, seen)) => {
                (self.passage.landing).get_or_insert_with(|| Landing::from(painted, seen));
            }
            None => self.passage.landing = None,
        }
        // L'image avance, la barre se remplit : une attente vit. Elle seule redemande des images.
        window.request_animation_frame();
        look
    }

    /// La scène, en points.
    pub(super) fn area(&self) -> Size<Pixels> {
        self.passage.area
    }

    /// Le voyage peint-il encore l'image de l'attente ?
    pub(super) fn carried(&self, cx: &App) -> bool {
        let shown = self.passage.gate.is_none_or(|gate| gate.revealed(cx));
        arrival::sailing() && !shown && self.film.backdrop.here.0.is_some()
    }

    /// L'attente se montre avec une image : celle d'où l'on vient, sinon celle de la carte, décodée ; ou déjà celle du film.
    fn tell_ready(&self, started: bool, area: Size<Pixels>, window: &Window, cx: &mut Context<Self>) {
        let Some(gate) = self.passage.gate else { return };
        let there = |url: &Option<String>| {
            let url = url.as_deref();
            url.is_some_and(|url| images::decoded(url, area, false, window, cx).is_some())
        };
        let backdrop = &self.film.backdrop;
        let full = match &backdrop.full {
            Some(url) if backdrop.whole => matches!(images::status(url, cx), images::ImageStatus::Ready { .. }),
            full => there(full),
        };
        let late = self.passage.since.is_some_and(|since| since.elapsed() > BARE_AFTER);
        let ready = late || started || backdrop.here.0.is_some() || self.film.bare() || there(&backdrop.near) || full;
        gate.report(page::Arrival { ready, instant: false }, cx);
    }

    /// Sortir : revenir d'où l'on vient (la route quittée ferme la lecture) ; sans passé, l'accueil. L'image du film se
    /// replie dans la page : elle se demande d'abord, et un second appui n'attend pas.
    pub(crate) fn leave(&mut self, cx: &mut Context<Self>) {
        let take = self
            .playing
            .as_ref()
            .map(|playing| playing.player.read(cx))
            .filter(|player| player.state().started && !self.passage.going && !device::reduced_motion())
            .and_then(|player| player.frame_aside());
        let Some(take) = take else {
            self.passage.going = false;
            go_back(cx);
            return;
        };
        self.passage.going = true;
        let executor = cx.background_executor().clone();
        let still = executor.spawn(async move { take().map(|shot| shot.small(STILL)) });
        cx.spawn(async move |stage, cx| {
            let still = still.with_timeout(PATIENCE, &executor).await.ok().flatten();
            let _ = stage.update(cx, |stage, cx| {
                // Un second appui est déjà sorti.
                if !std::mem::take(&mut stage.passage.going) {
                    return;
                }
                if let Some((width, height, pixels)) = still {
                    stage.show_still(images::render_image_from_bgra(width, height, pixels));
                }
                go_back(cx);
            });
        })
        .detach();
    }

    fn show_still(&self, image: Option<std::sync::Arc<gpui::RenderImage>>) {
        let Some(image) = image else { return };
        let window = Bounds::new(point(px(0.0), px(0.0)), self.passage.area);
        let pixels = image.size(0).map(|side| side.0 as f32);
        let scale = (f32::from(window.size.width) / pixels.width).min(f32::from(window.size.height) / pixels.height);
        arrival::show_picture(Picture {
            image,
            bounds: window,
            whole: Bounds::centered_at(window.center(), pixels.map(|side| px(side * scale))),
            scene: window,
            ground: gpui::rgb(0x0000_0000),
            film: true,
        });
    }
}

fn go_back(cx: &mut Context<PlayerStage>) {
    if !route::back(cx) {
        route::replace("/", cx);
    }
}
