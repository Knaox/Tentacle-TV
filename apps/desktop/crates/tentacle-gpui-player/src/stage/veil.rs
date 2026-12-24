//! CE QUI SE VOIT d'une attente : l'image du film et ses couches, son titre, son ruban, la phrase et les gestes d'une
//! attente longue. Le déroulé est dans `wait` ; le dessin, dans `chrome/loading` et `chrome/still`.

use gpui::{
    AnyElement, Bounds, Context, Div, Entity, InteractiveElement, IntoElement, ParentElement, Pixels, SharedString,
    Size, StatefulInteractiveElement, Styled, Window, div, point, px,
};
use tentacle_core::playback::problems::ProblemActionKey;
use tentacle_gpui_kit::{bench, images, motion, t};

use super::PlayerStage;
use super::wait::{Look, Step, smooth};
use crate::chrome::View;
use crate::chrome::buttons::pill;
use crate::chrome::loading::{Loading, Scene, loading};
use crate::chrome::still::{Still, between, drift, give_back, ground, stills, video_frame};
use crate::chrome::timeline::Painting;
use crate::chrome::tokens::shade;
use crate::contract::PlayerPhase;
use crate::session::WatchSession;

/// La grande image couvre la petite en ce temps (secondes).
const SHARPEN: f32 = 0.32;
/// Rien dessous : elle paraît plus vite.
const APPEAR: f32 = 0.16;

impl PlayerStage {
    /// Où en est l'ouverture.
    pub(super) fn step(&self, cx: &Context<Self>) -> Step {
        let Some(playing) = &self.playing else {
            return Step::Asking;
        };
        let state = playing.player.read(cx).state();
        if state.started {
            return Step::Shown;
        }
        match state.phase {
            PlayerPhase::Loading => Step::Agreed,
            PlayerPhase::Ready if state.video.is_some() => Step::Decoded,
            PlayerPhase::Ready => Step::Open,
            _ if matches!(playing.session.read(cx).watch, Some(Ok(_))) => Step::Known,
            _ => Step::Asking,
        }
    }

    /// Le cadre où l'image se range : toute la fenêtre, puis celui de la vidéo dès qu'elle est là.
    fn framed(&self, area: Size<Pixels>, look: Look, cx: &Context<Self>) -> Bounds<Pixels> {
        let whole = Bounds::new(point(px(0.0), px(0.0)), area);
        let video = self.playing.as_ref().and_then(|playing| {
            let video = playing.player.read(cx).state().video.as_ref()?;
            (video.height > 0).then(|| video.width as f32 / video.height as f32)
        });
        match video {
            Some(aspect) if look.framed > 0.0 => between(whole, video_frame(area, aspect), look.framed),
            _ => whole,
        }
    }

    /// L'image du film : celle d'où l'on vient, ou la petite de la carte, puis la grande par-dessus.
    fn scene(&mut self, area: Size<Pixels>, look: Look, window: &mut Window, cx: &mut Context<Self>) -> Scene {
        let backdrop = self.film.backdrop.clone();
        let full = backdrop.full.as_deref().and_then(|url| match backdrop.whole {
            true => images::whole_picture(url, window, cx),
            false => images::picture(url, area, window, cx),
        });
        let near = backdrop
            .near
            .as_deref()
            .filter(|near| Some(*near) != backdrop.full.as_deref())
            .and_then(|url| images::picture(url, area, window, cx));
        let here = backdrop.here.0.as_ref().map(|picture| picture.image.clone());
        let first = here.or(near);
        let now = std::time::Instant::now();
        let sharpened = full.as_ref().map_or(0.0, |_| {
            let since = *self.passage.wait.sharp.get_or_insert(now);
            let over = first.is_some() || self.passage.parting.is_some();
            let span = if over { SHARPEN } else { APPEAR };
            smooth(now.saturating_duration_since(since).as_secs_f32() / span)
        });
        let coloured = if self.film.bare() {
            let since = *self.passage.wait.sharp.get_or_insert(now);
            smooth(now.saturating_duration_since(since).as_secs_f32() / SHARPEN)
        } else {
            0.0
        };
        let frame = self.framed(area, look, cx);
        let under = self.passage.parting.clone().map(|image| {
            let pixels = image.size(0);
            let aspect = pixels.width.0 as f32 / (pixels.height.0 as f32).max(1.0);
            (image, video_frame(area, aspect))
        });
        // Sur la dernière image de l'épisode quitté, celle du suivant se fond ; ailleurs, l'image est là d'emblée.
        let alpha = if under.is_some() { sharpened } else { 1.0 };
        let chained = under.is_some();
        // Fondue, elle ne sert plus : l'opacité se compte couche par couche, elle se reverrait au travers à la fin.
        let under = under.filter(|_| alpha < 1.0);
        // De même la petite image sous la grande ; et sur l'épisode quitté, une seule couche se fond. Sans rien dessous,
        // elle paraît sur les couleurs du film.
        let first = first.filter(|_| sharpened < 1.0);
        let mut layers: Vec<Still> = first.into_iter().map(|image| Still { image, alpha: 1.0 }).collect();
        let grown = if chained { 1.0 } else { sharpened };
        layers.extend(full.map(|image| Still { image, alpha: grown }));
        Scene {
            under,
            alpha,
            layers,
            frame,
            scale: drift(look.age),
            // Son image arrive : la nuit de la page d'où l'on vient. Ses couleurs ne se savent qu'avec elle — on montrerait
            // celles du film d'avant (un aplat vert, brun, 24/12). Elles sont pour un titre qui n'a aucune image.
            ground: motion::mix_rgba(shade(1.0), ground(), coloured),
            backed: look.covers(),
        }
    }

    /// L'écran d'attente, à cette image de son déroulé.
    pub(super) fn loading_layer(
        &mut self,
        view: &View,
        session: &Entity<WatchSession>,
        look: Look,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Div {
        let title = {
            let session = session.read(cx);
            let watch = session.watch.as_ref().and_then(|watch| watch.as_ref().ok());
            watch.map(|watch| SharedString::from(watch.title.clone()))
        };
        // Une image fixe, pas un voyage : elle est peinte d'ici.
        let scene = (!self.carried(cx)).then(|| self.scene(view.size, look, window, cx));
        let phrase = look.tells.then(|| self.wait_phrase(cx));
        let actions = if look.helps { self.wait_actions(cx) } else { Vec::new() };
        let back = self.back_corner(window, cx);
        loading(
            Loading {
                size: view.size,
                scene,
                title: title.or_else(|| self.arrived.title.clone()),
                logo: self.film.heading.logo.clone(),
                subtitle: (self.film.heading.subtitle.clone()).or_else(|| self.arrived.subtitle.clone()),
                ribbon: self.film.ribbon.clone(),
                painting: Painting {
                    painted: look.painted,
                    breath: look.breath,
                },
                words: look.words,
                shade: look.shade,
                band: look.band,
                phrase,
                actions,
            },
            window,
        )
        .child(back)
    }

    /// La dernière image du film, restée à l'écran pendant qu'il se rouvre (qualité, piste, coupure).
    pub(super) fn held_layer(&self, look: Look, area: Size<Pixels>, cx: &Context<Self>) -> Option<Div> {
        let image = self.held_picture(cx)?;
        let pixels = image.size(0);
        let frame = video_frame(area, pixels.width.0 as f32 / (pixels.height.0 as f32).max(1.0));
        Some(stills(vec![Still { image, alpha: 1.0 }], frame, 1.0, shade(1.0), look.covers()).opacity(look.still))
    }

    pub(super) fn held_picture(&self, cx: &Context<Self>) -> Option<std::sync::Arc<gpui::RenderImage>> {
        self.playing.as_ref()?.session.read(cx).held.clone()
    }

    /// La vidéo a repris : l'image tenue est rendue.
    pub(super) fn let_go_of_the_still(&self, cx: &mut Context<Self>) {
        if let Some(playing) = &self.playing {
            playing
                .session
                .update(cx, |session, cx| give_back(session.held.take(), cx));
        }
    }

    /// Le serveur prépare-t-il ce flux ?
    pub(super) fn is_prepared(&self, cx: &Context<Self>) -> bool {
        (self.playing.as_ref()).is_some_and(|playing| playing.session.read(cx).transcoded())
    }

    /// Ce qui se passe, dit simplement.
    pub(super) fn wait_phrase(&self, cx: &Context<Self>) -> SharedString {
        let session = self.playing.as_ref().map(|playing| playing.session.read(cx));
        let watch = session.and_then(|session| session.watch.as_ref()?.as_ref().ok());
        let episode = watch.is_some_and(|watch| watch.is_episode);
        let prepared = self.is_prepared(cx);
        match self.step(cx) {
            Step::Asking | Step::Known => t!("player:chrome.wait.asking"),
            Step::Agreed if prepared && episode => t!("player:chrome.wait.preparingEpisode"),
            Step::Agreed if prepared => t!("player:chrome.wait.preparingFilm"),
            Step::Agreed => t!("player:chrome.wait.opening"),
            Step::Open | Step::Decoded | Step::Shown => t!("player:chrome.wait.loading"),
        }
        .into()
    }

    /// Ce qu'on peut faire quand c'est trop long : les gestes d'un échec, avant qu'il y en ait un.
    pub(super) fn wait_actions(&self, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let act = |key: ProblemActionKey| {
            cx.listener(move |stage: &mut Self, _: &gpui::ClickEvent, window, cx| {
                stage.passage.wait = super::wait::Wait::default();
                stage.on_problem_action(key, window, cx);
            })
        };
        let button = |id: &'static str, label: String, primary: bool| {
            pill(div().id(id), SharedString::from(label), primary).children(bench::probe(id))
        };
        let mut actions = Vec::new();
        if self.can_lower(cx) {
            let lower = button("player.wait-lower", t!("errors:actionLowerQuality"), true);
            actions.push(lower.on_click(act(ProblemActionKey::LowerQuality)).into_any_element());
        }
        let first = actions.is_empty();
        let retry = button("player.wait-retry", t!("player:retry"), first);
        actions.push(retry.on_click(act(ProblemActionKey::Retry)).into_any_element());
        let leave = button("player.wait-leave", t!("player:back"), false);
        actions.push(
            leave
                .on_click(cx.listener(|stage, _, _, cx| stage.leave(cx)))
                .into_any_element(),
        );
        actions
    }
}
