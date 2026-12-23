//! La BANNIÈRE de l'accueil (« À la une ») — `HeroBillboard` du web : le décor commun (`stage` :
//! cadre, fond et travelling, halo, fondu enchaîné, voiles), ce que le moteur en écrit, ses
//! actions, et la rotation des titres (8 s, flèches, tirets).
//!
//! La rotation ne tourne que bannière À L'ÉCRAN et quelqu'un devant (20 s sans geste : elle
//! s'arrête, ce qui est en cours va au bout ; le moindre geste la relance sur-le-champ) — ce qui
//! n'est pas affiché ne consomme rien. Le décor est réutilisable (« Pour vous », D-17) :
//! `stage::{HeroStage, StageSlide, frame_size, section}`.
pub(crate) mod actions;
mod content;
mod controls;
pub(crate) mod motion;
mod reco_actions;
pub(crate) mod stage;
mod view;

use std::time::Instant;

use gpui::{ClickEvent, Context, Entity, IntoElement, Pixels, Render, Subscription, Window, div, prelude::*};
use tentacle_client::{
    CardStatusKind, DiscoveryIntent, DiscoveryRecoIntent, HeroPlay, HeroSlide, RecoFeedbackAction, UserDataToggle,
};
use tentacle_gpui_kit::cards::tray::slot;
use tentacle_gpui_kit::{engine, page, route, theme};

use actions::{Click, HeroAction};
use stage::{HeroStage, StageSlide, TravelEnded};

pub struct HeroBanner {
    slides: Vec<HeroSlide>,
    /// `[Ma liste, favori, vu]` de chaque diapositive, gestes en vol compris.
    states: Vec<[bool; 3]>,
    index: usize,
    stage: Entity<HeroStage>,
    /// Le travelling est allé au bout sans que la rotation reparte (personne, hors écran).
    resting: bool,
    /// Le dernier geste dans la fenêtre (souris, clavier).
    last_input: Instant,
    /// La hauteur du cadre au dernier rendu (bannière à l'écran ?).
    frame_height: Pixels,
    _stage: [Subscription; 2],
}

fn states_of(slide: &HeroSlide) -> [bool; 3] {
    let mut states = [false; 3];
    for kind in &slide.card.markers.statuses {
        states[slot(*kind)] = true;
    }
    states
}

fn stage_slide(slide: &HeroSlide) -> StageSlide {
    StageSlide {
        key: slide.item.id.clone(),
        image_url: slide.image_url.clone(),
        halo_url: slide.halo_url.clone(),
    }
}

impl HeroBanner {
    pub fn new(slides: Vec<HeroSlide>, cx: &mut Context<Self>) -> Self {
        let stage = cx.new(HeroStage::new);
        let mut banner = Self {
            states: slides.iter().map(states_of).collect(),
            slides,
            index: 0,
            _stage: [
                cx.observe(&stage, |_, _, cx| cx.notify()),
                cx.subscribe(&stage, |banner, _, _: &TravelEnded, cx| banner.travel_ended(cx)),
            ],
            stage,
            resting: false,
            last_input: Instant::now(),
            frame_height: motion::frame_height(None),
        };
        banner.show_current(cx);
        banner
    }

    /// Le décor montre la diapositive courante, et charge d'avance la suivante.
    fn show_current(&mut self, cx: &mut Context<Self>) {
        let Some(slide) = self.slides.get(self.index).map(stage_slide) else {
            return;
        };
        let next = (self.slides.len() > 1)
            .then(|| self.slides.get((self.index + 1) % self.slides.len()).map(stage_slide))
            .flatten();
        self.stage.update(cx, |stage, cx| {
            stage.show(slide, cx);
            stage.preload(next);
        });
    }

    /// Les titres de la bannière ont changé (la page s'est rafraîchie) : mêmes titres, rien ne bouge.
    pub fn set_slides(&mut self, slides: Vec<HeroSlide>, cx: &mut Context<Self>) {
        if self.slides == slides {
            return;
        }
        let same_titles = self.slides.len() == slides.len()
            && self
                .slides
                .iter()
                .zip(&slides)
                .all(|(old, new)| old.item.id == new.item.id);
        self.states = slides.iter().map(states_of).collect();
        self.slides = slides;
        if !same_titles {
            self.index = 0;
        }
        self.show_current(cx);
        cx.notify();
    }

    /// La rotation peut-elle repartir ? Plusieurs titres, et la règle du MOTEUR (`billboard_activity`,
    /// `billboardActivity.ts`) : bannière à l'écran, quelqu'un devant, hors économie de données (H-10).
    fn rotating(&self, cx: &Context<Self>) -> bool {
        let placement = tentacle_client::BillboardPlacement {
            // Le halo se monte à part (`stage`) : seule la rotation se décide ici.
            near: true,
            on_screen: page::scroll_top(cx) < self.frame_height + theme::TOPNAV_HEIGHT,
            idle: tentacle_client::billboard_idle(self.last_input.elapsed().as_secs_f64() * 1000.0),
            // Le bureau ne mesure pas la qualité du lien : `auto` ne coupe rien, `on` coupe.
            // L'économie d'ÉNERGIE du système (M-8) fige la bannière comme l'économie de données.
            data_saver: tentacle_client::resolve_data_saver(
                tentacle_gpui_kit::device::get(tentacle_client::DATA_SAVER_STORAGE_KEY, cx).as_deref(),
                false,
            ) || tentacle_gpui_kit::device::power_saving(),
        };
        self.slides.len() > 1 && tentacle_client::billboard_activity(placement).rotating
    }

    /// Le travelling est au bout : la diapositive suivante, sinon le repos jusqu'au prochain geste.
    fn travel_ended(&mut self, cx: &mut Context<Self>) {
        if self.rotating(cx) {
            self.step(1, cx);
        } else {
            self.resting = true;
        }
    }

    /// Quelqu'un a bougé : une rotation au repos repart SUR-LE-CHAMP (`useBillboardRotation`).
    fn wake(&mut self, cx: &mut Context<Self>) {
        self.last_input = Instant::now();
        if self.resting && self.rotating(cx) {
            self.resting = false;
            self.step(1, cx);
        }
    }

    /// Montre une autre diapositive : celle d'avant reste pleine sous le fondu enchaîné.
    fn go_to(&mut self, index: usize, cx: &mut Context<Self>) {
        if index >= self.slides.len() || index == self.index {
            return;
        }
        self.index = index;
        self.resting = false;
        self.show_current(cx);
        cx.notify();
    }

    fn step(&mut self, delta: isize, cx: &mut Context<Self>) {
        let count = self.slides.len() as isize;
        if count > 0 {
            self.go_to((self.index as isize + delta).rem_euclid(count) as usize, cx);
        }
    }

    fn act(&mut self, action: HeroAction, cx: &mut Context<Self>) {
        let Some(slide) = self.slides.get(self.index) else {
            return;
        };
        // La carte de la diapositive remise à la page ouverte (titre et décor tout de suite), si
        // l'adresse vise bien son titre (un épisode à reprendre n'est pas la carte de sa série).
        let hand_over = |id: &str, cx: &mut Context<Self>| {
            if slide.card.item.id == id {
                tentacle_gpui_kit::arrival::hand_over(cx, id, slide.card.clone());
            }
        };
        match action {
            HeroAction::Play => match &slide.text.play {
                HeroPlay::Watch(id) => {
                    hand_over(id, cx);
                    route::navigate(format!("/watch/{id}").as_str(), cx)
                }
                HeroPlay::Detail(id) => {
                    hand_over(id, cx);
                    route::navigate(format!("/media/{id}").as_str(), cx)
                }
            },
            HeroAction::Details => {
                hand_over(&slide.text.detail_id, cx);
                route::navigate(format!("/media/{}", slide.text.detail_id).as_str(), cx)
            }
            HeroAction::Toggle(kind) => self.toggle(kind, cx),
            HeroAction::Offline => tentacle_gpui_kit::cards::keep_offline(&slide.item, cx),
            HeroAction::Dismiss => self.dismiss(cx),
        }
    }

    /// « Ne plus me proposer » : la diapositive sort aussitôt, le moteur le dit (au serveur, ou en
    /// direct aux préférences du compte), et l'accueil comme « Pour vous » se redemanderont.
    fn dismiss(&mut self, cx: &mut Context<Self>) {
        let Some(key) = self.slides.get(self.index).and_then(|slide| slide.reco_key.clone()) else {
            return;
        };
        self.slides.remove(self.index);
        self.states.remove(self.index);
        if self.index >= self.slides.len() {
            self.index = 0;
        }
        self.show_current(cx);
        cx.notify();
        let client = engine::client(cx);
        cx.spawn(async move |_, cx| {
            let intent = DiscoveryIntent::Reco(DiscoveryRecoIntent::RecoFeedback {
                item_key: key,
                action: RecoFeedbackAction::Dismissed,
            });
            let _ = client.ask(intent).await;
            cx.update(|cx| {
                engine::invalidate(cx, &engine::QueryKey::new("home.page", &()));
                engine::invalidate(cx, &engine::QueryKey::new("reco.page", &()));
            });
        })
        .detach();
    }

    /// Ma liste, favori, vu : l'état bascule TOUT DE SUITE, le moteur l'écrit ; un refus le rend.
    fn toggle(&mut self, kind: CardStatusKind, cx: &mut Context<Self>) {
        let (index, at) = (self.index, slot(kind));
        let Some(slide) = self.slides.get(index) else {
            return;
        };
        let on = !self.states[index][at];
        self.states[index][at] = on;
        cx.notify();
        let (toggle, target) = match kind {
            CardStatusKind::Watchlist => (UserDataToggle::Watchlist, slide.card.list_target_id.clone()),
            CardStatusKind::Favorite => (UserDataToggle::Favorite, slide.card.list_target_id.clone()),
            CardStatusKind::Watched => (UserDataToggle::Played, slide.item.id.clone()),
        };
        let client = engine::client(cx);
        cx.spawn(async move |banner, cx| {
            let intent = tentacle_client::RemoteDataIntent::SetUserData {
                toggle,
                item_id: target,
                on,
            };
            let done = client.ask(tentacle_client::LibraryIntent::RemoteData(intent)).await;
            if done.is_err() {
                let _ = banner.update(cx, |banner, cx| {
                    if let Some(states) = banner.states.get_mut(index) {
                        states[at] = !on;
                    }
                    cx.notify();
                });
            }
        })
        .detach();
    }

    fn click(entity: &Entity<Self>, action: HeroAction) -> Click {
        let entity = entity.clone();
        Box::new(move |_: &ClickEvent, _: &mut Window, cx: &mut gpui::App| {
            entity.update(cx, |banner, cx| banner.act(action, cx));
        })
    }
}

impl Render for HeroBanner {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        if self.slides.is_empty() {
            return div().into_any_element();
        }
        let frame = stage::frame_size(window);
        self.frame_height = frame.height;
        // Tout geste dans la fenêtre réveille la rotation (`useIdle`).
        let entity = cx.entity();
        let watcher = gpui::canvas(
            |_, _, _| {},
            move |_, _, window, _| {
                let entity = entity.clone();
                window.on_mouse_event(move |_: &gpui::MouseMoveEvent, _, _, cx| {
                    entity.update(cx, |banner, cx| banner.wake(cx));
                });
            },
        )
        .absolute()
        .size_0();
        let content = self.content(f32::from(tentacle_gpui_kit::page::width(window)), window, cx);
        let stage = self.stage.clone();
        stage::section(stage.read(cx), frame, content, window)
            .child(watcher)
            .into_any_element()
    }
}
