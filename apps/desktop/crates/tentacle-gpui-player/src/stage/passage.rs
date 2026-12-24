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
use crate::chrome::poster::Here;

/// Le fondu de l'attente sur la première image du film.
const UNVEIL: Duration = Duration::from_millis(260);
/// Le plus long qu'une sortie attende l'image du film.
const PATIENCE: Duration = Duration::from_millis(120);
/// Une attente plus courte ne se dit pas : l'image d'où le film s'ouvre reste en pleine lumière, et la vidéo prend le
/// relais sans qu'elle ait bougé d'un ton. Au-delà, elle baisse doucement, et le titre paraît.
const DAYLIGHT: Duration = Duration::from_millis(600);
const NIGHTFALL: Duration = Duration::from_millis(700);
/// La largeur, en pixels, de l'image qui se replie.
const STILL: usize = 1920;

#[derive(Default)]
pub(super) struct Passage {
    gate: Option<page::ArrivalClaim>,
    /// Depuis quand le film est attendu ; à la première image, là où en était la tombée du jour.
    since: Option<Instant>,
    night: Option<f32>,
    /// L'attente était à l'écran à l'image d'avant ; depuis quand elle se fond.
    veiled: bool,
    unveiled: Option<Instant>,
    /// La place de la vidéo dans la fenêtre.
    area: Size<Pixels>,
    /// L'image du film est demandée : on sort dès qu'elle est là.
    going: bool,
}

impl PlayerStage {
    /// La page du film naît : elle dira elle-même quand elle peut se montrer.
    pub(super) fn enter_passage(&mut self, cx: &mut Context<Self>) {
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
    ) -> Option<f32> {
        self.passage.area = area;
        if !started || page::transition_in_progress(cx) {
            self.tell_ready(area, window, cx);
            self.passage.veiled = true;
            self.passage.unveiled = None;
            self.passage.night = None;
            return Some(1.0);
        }
        if !self.passage.veiled {
            return None;
        }
        if self.passage.unveiled.is_none() {
            self.passage.night = Some(self.night(window));
        }
        let since = *self.passage.unveiled.get_or_insert_with(Instant::now);
        let left = 1.0 - since.elapsed().as_secs_f32() / UNVEIL.as_secs_f32();
        if left <= 0.0 || device::reduced_motion() {
            self.passage.veiled = false;
            // L'image d'où l'on venait est rendue : elle ne sert plus.
            self.arrived.here = Here::default();
            self.film.backdrop.here = Here::default();
            return None;
        }
        window.request_animation_frame();
        Some(left * left * (3.0 - 2.0 * left))
    }

    /// Où en est la tombée du jour sur l'attente. Le film arrivé, elle s'arrête là où elle en est : l'attente se fond.
    pub(super) fn night(&self, window: &mut Window) -> f32 {
        if let Some(night) = self.passage.night {
            return night;
        }
        // Sans passage (un banc, une séance reprise) : l'attente d'avant, tout de suite lisible.
        let Some(since) = self.passage.since else { return 1.0 };
        let waited = since.elapsed().saturating_sub(DAYLIGHT);
        let fallen = (waited.as_secs_f32() / NIGHTFALL.as_secs_f32()).min(1.0);
        if fallen < 1.0 {
            window.request_animation_frame();
        }
        fallen * fallen * (3.0 - 2.0 * fallen)
    }

    /// Le voyage peint-il encore l'image de l'attente ?
    pub(super) fn carried(&self, cx: &App) -> bool {
        let shown = self.passage.gate.is_none_or(|gate| gate.revealed(cx));
        arrival::sailing() && !shown && self.film.backdrop.here.0.is_some()
    }

    /// L'attente se montre avec une image : celle d'où l'on vient, sinon celle de la carte, décodée.
    fn tell_ready(&self, area: Size<Pixels>, window: &Window, cx: &mut Context<Self>) {
        let Some(gate) = self.passage.gate else { return };
        let there = |url: &Option<String>| {
            let url = url.as_deref();
            url.is_some_and(|url| images::decoded(url, area, false, window, cx).is_some())
        };
        let ready =
            self.film.backdrop.here.0.is_some() || there(&self.film.backdrop.near) || there(&self.film.backdrop.full);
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
