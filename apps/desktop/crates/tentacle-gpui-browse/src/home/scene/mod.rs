//! LA SCÈNE de l'accueil (« Mue ») : la bannière et « Reprendre » ne font qu'un. Le décor du titre montré
//! occupe tout le haut de la page et passe sous la colonne ; son titre, géant, ses faits, ses gestes ; au
//! pied, les reprises en bande de vignettes. En CHOISIR une change le décor, le titre et les couleurs de
//! toute la page ; un second clic la lit. Rien à reprendre : la bande porte les titres du bandeau.
//!
//! La source du bandeau (un réglage du compte) dit sur quoi la scène s'ouvre et ce qui TOURNE. Elle tourne
//! toutes les 8 s, seulement à l'écran, quelqu'un devant (20 s sans geste : elle s'arrête), hors économie
//! de données ou d'énergie, jamais sous le curseur ; un titre choisi à la main reste.
mod buttons;
pub(crate) mod decor;
mod gestures;
pub(crate) mod glow;
mod keeping;
mod layout;
mod resume;
pub(crate) mod shade;
mod shot;
mod skeleton;
mod strip;
mod strip_arrows;
mod strip_menu;
mod title;
mod turning;
pub(crate) mod veils;
mod view;
pub(crate) mod words;
mod writes;

use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::rc::Rc;
use std::time::Instant;

use gpui::{Bounds, Context, Entity, Pixels, ScrollHandle, Subscription, Task, prelude::*};
use tentacle_client::{HeroSlide, HomePageModel};
use tentacle_gpui_kit::cards::Tween;
use tentacle_gpui_kit::cards::shared::{CardShared, shared};
use tentacle_gpui_kit::cards::tray::slot;
use tentacle_gpui_kit::rail::scroll::Glide;
use tentacle_gpui_kit::{comeback, page};

use decor::Decor;
use keeping::{Folding, Keeping};
use resume::Resume;
pub use skeleton::skeleton;
use strip_menu::StripMenu;
#[cfg(test)]
pub(crate) use title::tests::card as card_for_tests;
use title::{SceneTitle, SceneTitles};
use writes::Writes;

/// Ce que la scène garde pour quand on y revient : le titre choisi.
const KEPT: &str = "scene";

pub struct Scene {
    slides: Vec<HeroSlide>,
    /// La page a répondu : on sait ce que dit le bandeau.
    known: bool,
    /// Le bandeau montre les reprises (son réglage, ou faute de recommandations) : il suit la bande.
    follows: bool,
    /// Les reprises ; `None` : la rangée est masquée dans la mise en page.
    resume: Option<(Entity<Resume>, Subscription)>,
    titles: SceneTitles,
    /// Le titre montré, et depuis quand (l'entrée de ses mots).
    shown: Option<String>,
    since: Option<Instant>,
    /// Choisi à la main : rien ne tourne plus jusqu'à la prochaine visite.
    chosen: bool,
    /// `[Ma liste, favori, vu]` des titres touchés ici, gestes en vol compris.
    states: HashMap<String, [bool; 3]>,
    /// Les recommandations écartées ici.
    dismissed: Vec<String>,
    decor: Entity<Decor>,
    /// La lueur derrière chaque ligne : les faits, puis le résumé (`glow`).
    glows: [Tween; words::LINES],
    shared: Entity<CardShared>,
    /// La rotation : sa minuterie, le dernier geste, le pointeur posé sur ce qui se clique.
    turn: Option<Task<()>>,
    last_input: Instant,
    pointed: bool,
    /// La hauteur au dernier rendu (la scène est-elle à l'écran ?).
    height: Pixels,
    /// « Noter », déplié, et le cran survolé.
    rating: bool,
    star: Option<u8>,
    strip: ScrollHandle,
    /// La souris est à la bande ; `strip_under` : d'après GPUI, donc hors de ses flèches (`strip_arrows`).
    strip_hovered: bool,
    strip_under: bool,
    strip_glide: Option<Glide>,
    menu: Option<StripMenu>,
    /// Ce qui retient la bande, et le départ de la main, le temps de grâce (`keeping`).
    keeping: Keeping,
    release: Option<Task<()>>,
    /// Où sont les mots, les boutons et la bande : la main y est chez elle.
    hands: Rc<Cell<Option<Bounds<Pixels>>>>,
    /// Les vignettes en train de partir.
    folding: Vec<Folding>,
    writes: Rc<RefCell<Writes>>,
    _shared: Subscription,
}

impl Scene {
    pub fn new(cx: &mut Context<Self>) -> Self {
        let shared = shared(cx);
        let chosen = comeback::kept::<String>(KEPT, cx);
        Self {
            slides: Vec::new(),
            known: false,
            follows: true,
            resume: None,
            titles: SceneTitles::default(),
            chosen: chosen.is_some(),
            shown: chosen,
            since: None,
            states: HashMap::new(),
            dismissed: Vec::new(),
            decor: cx.new(Decor::new),
            glows: [Tween::at(0.0); words::LINES],
            _shared: cx.observe(&shared, |_, _, cx| cx.notify()),
            shared,
            turn: None,
            last_input: Instant::now(),
            pointed: false,
            height: gpui::px(900.0),
            rating: false,
            star: None,
            strip: ScrollHandle::new(),
            strip_hovered: false,
            strip_under: false,
            strip_glide: None,
            menu: None,
            keeping: Keeping::default(),
            release: None,
            hands: Rc::default(),
            folding: Vec::new(),
            writes: Rc::default(),
        }
    }

    /// La page est là (ou relue) : le bandeau, et la rangée « Reprendre » montrée ou non.
    pub fn set_page(&mut self, model: &HomePageModel, cx: &mut Context<Self>) {
        if self.slides != model.hero_slides {
            self.slides = model.hero_slides.clone();
        }
        self.known = true;
        let from_reco = model.hero_slides.iter().any(|slide| slide.reco_key.is_some());
        self.follows = model.hero_mode == "resume" || (model.reco_hero_kind.is_some() && !from_reco);
        self.show_resume(model.rows.iter().any(super::is_resume), cx);
    }

    /// Les reprises se demandent dès que la mise en page les annonce, sans attendre le bandeau.
    pub fn show_resume(&mut self, enabled: bool, cx: &mut Context<Self>) {
        if enabled && self.resume.is_none() {
            let resume = cx.new(Resume::new);
            let watch = cx.observe(&resume, |_, _, cx| cx.notify());
            self.resume = Some((resume, watch));
        } else if !enabled {
            self.resume = None;
        }
    }

    /// Le compte a changé : plus rien d'avant ne vaut.
    pub fn forget(&mut self, cx: &mut Context<Self>) {
        self.known = false;
        self.titles = SceneTitles::default();
        self.folding.clear();
        self.slides.clear();
        self.states.clear();
        self.dismissed.clear();
        self.chosen = false;
        self.shown = None;
        cx.notify();
    }

    /// Les titres du moment, et celui qu'on montre : le choisi, sinon le premier.
    fn sync(&mut self, cx: &mut Context<Self>) {
        // La scène s'ouvre une fois, sur le titre que le bandeau dit — jamais sur un autre d'abord.
        if !self.known {
            return;
        }
        let slides: Vec<HeroSlide> = self
            .slides
            .iter()
            .filter(|slide| slide.reco_key.as_ref().is_none_or(|key| !self.dismissed.contains(key)))
            .cloned()
            .collect();
        let titles = match &self.resume {
            Some((resume, _)) => {
                resume.update(cx, |resume, cx| {
                    resume.want_wide(|id| slides.iter().any(|slide| slide.item.id == id), cx);
                });
                let resume = resume.read(cx);
                SceneTitles::of(&resume.cards(), &slides, self.follows, |card| resume.wide(card))
            }
            None => SceneTitles::of(&[], &slides, self.follows, |_| None),
        };
        // Le moteur a relu un titre : ses marqueurs font foi, le geste d'ici est écrit.
        self.states.retain(|id, states| {
            let known = titles.find(id).map(SceneTitle::states);
            known.is_some_and(|known| known != *states)
        });
        let before = std::mem::replace(&mut self.titles, titles);
        self.part(&before);
        let shown = self.shown.as_ref().filter(|id| self.titles.find(id).is_some());
        if shown.is_none() {
            let first = self.titles.first().map(|title| title.id.clone());
            if first != self.shown {
                self.shown = first;
                self.since = None;
            }
        }
    }

    fn title(&self) -> Option<&SceneTitle> {
        self.titles.find(self.shown.as_deref()?)
    }

    fn states_of(&self, title: &SceneTitle) -> [bool; 3] {
        self.states.get(&title.id).copied().unwrap_or_else(|| title.states())
    }

    /// Les premières données ne sont pas encore là : ni titre, ni « rien à montrer ».
    pub fn waiting(&self, cx: &gpui::App) -> bool {
        let reading = |resume: &Entity<Resume>| resume.read(cx).loading();
        !self.known || (self.titles.is_empty() && self.resume.as_ref().is_some_and(|(resume, _)| reading(resume)))
    }

    /// Rien à mettre en scène : la page commence par ses rangées.
    pub fn is_empty(&self) -> bool {
        self.titles.is_empty()
    }

    /// Met les titres à jour, avant que la page décide de sa mise en page.
    pub fn refresh(&mut self, cx: &mut Context<Self>) {
        self.sync(cx);
    }

    /// Montre ce titre (décor, mots, couleurs).
    fn show(&mut self, id: &str, cx: &mut Context<Self>) {
        if self.shown.as_deref() == Some(id) {
            return;
        }
        self.turn_to(id.to_owned());
        cx.notify();
    }

    fn turn_to(&mut self, id: String) {
        self.shown = Some(id);
        self.since = Some(Instant::now());
        self.glows = [Tween::at(0.0); words::LINES];
        self.rating = false;
        self.star = None;
    }

    /// Un titre choisi à la main ; déjà montré, il se lit.
    fn pick(&mut self, id: &str, cx: &mut Context<Self>) {
        if self.shown.as_deref() == Some(id) {
            return self.play(cx);
        }
        self.chosen = true;
        self.turn = None;
        comeback::keep(KEPT, id.to_owned(), cx);
        self.show(id, cx);
    }

    fn on_screen(&self, cx: &Context<Self>) -> bool {
        page::scroll_top(cx) < self.height * 0.7
    }
}

impl SceneTitle {
    /// `[Ma liste, favori, vu]`, tels que le moteur les dit.
    fn states(&self) -> [bool; 3] {
        let mut states = [false; 3];
        for kind in &self.card.markers.statuses {
            states[slot(*kind)] = true;
        }
        states
    }
}
