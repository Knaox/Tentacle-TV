//! L'ÉTAT d'un voyage et ce qui le fait avancer, image par image.
use std::time::{Duration, Instant};

use gpui::{Pixels, Window};
use tentacle_gpui_kit::arrival::{self, Picture, Strip};
use tentacle_gpui_kit::comeback;
use tentacle_gpui_kit::glass;
use tentacle_gpui_kit::motion::spring::{Clock, GRAND, RETURN, Spring, Sprung, VOYAGE};

use super::fade::Fader;
use super::geometry::Frame;
use super::log::Log;
use super::moving::Moving;
use super::sail::window_frame;
use super::{Layer, Role};

/// Les fondus, en secondes. Une page s'ouvre : le cadre se remplit, la page y paraît, les cartes s'éteignent.
const HERO_IN: f32 = 0.09;
const PAGE_IN: f32 = 0.16;
const CARDS_OUT: f32 = 0.13;
/// Elle se replie : elle s'éteint, sa carte reparaît sous l'image ; les voisines sont là d'emblée.
const PAGE_OUT: f32 = 0.13;
const HERO_OUT: f32 = 0.15;
const CARDS_IN: f32 = 0.06;
/// Le film, plus posé.
const FILM_IN: f32 = 0.24;
/// La part du trajet où l'image cède la place à la carte ; celle où le film paraît sur l'image qui s'ouvre.
const HANDS_OVER: f32 = 0.5;
const FILM_SHOWS: f32 = 0.3;
/// Les verres natifs de la page quittée s'éteignent SUR PLACE, leur habit dessous : elle ne bouge qu'après. Un verre qui
/// suivrait la caméra se verrait à côté de sa page. Les fondus, eux, partent à l'image du geste.
const HELD: Duration = Duration::from_millis(33);
/// Les images où le ruban arrivé couvre encore celui du lecteur.
const STRIP_COVERS: u8 = 3;
/// Jusqu'à cette part du trajet, la page qui se replie couvre encore presque toute la fenêtre.
const STILL_COVERED: f32 = 0.3;
/// La part du trajet où la page d'arrivée monte le reste d'elle-même (ses sections) : le cadre ne bouge plus d'un
/// point, une image perdue ne se voit pas.
const NEARLY_THERE: f32 = 0.985;

pub(crate) struct Voyage {
    pub(super) leaving: Layer,
    pub(super) arriving: Layer,
    /// La grande image, et ce qu'on en voit.
    pub(super) picture: Option<Picture>,
    pub(super) hero: Fader,
    /// Le ruban de la page quittée, en route vers celui du lecteur ; arrivé, les images où il le couvre encore.
    pub(super) strip: Option<Strip>,
    covering: u8,
    /// Le trajet, de 0 à 1.
    pub(super) along: Sprung,
    pub(super) frame: Moving,
    /// L'affiche de la carte (elle seule, quand la carte est ouverte), et ses coins.
    pub(super) poster: Frame,
    pub(super) radius: f32,
    path: (String, String),
    clock: Clock,
    /// Sa première image ; `turned` : il bougeait déjà.
    since: Option<Instant>,
    turned: bool,
    /// Ce qu'on voit encore de ces verres.
    pub(super) glass_left: f32,
    /// La page d'arrivée est prête à se montrer ; elle sait qu'elle peut se compléter.
    ready: bool,
    told: bool,
    log: Log,
}

impl Voyage {
    pub fn new(leaving: Layer, arriving: Layer, picture: Option<Picture>, radius: Pixels) -> Self {
        // Partie d'une page qui montre l'image, l'image est déjà là ; partie des cartes, elle se découvre.
        let hero = if leaving.role == Role::Cards { 0.0 } else { 1.0 };
        Self {
            leaving,
            arriving,
            picture,
            strip: None,
            covering: 0,
            hero: Fader::at(hero),
            along: Sprung::toward(0.0, 1.0),
            frame: Moving::toward(leaving.place, arriving.place),
            poster: if leaving.role == Role::Cards {
                leaving.place
            } else {
                arriving.place
            },
            radius: radius.into(),
            path: Default::default(),
            clock: Clock::new(),
            since: None,
            turned: false,
            glass_left: 1.0,
            ready: false,
            told: false,
            log: Log::new("voyage"),
        }
    }

    pub fn with_poster(mut self, poster: Frame) -> Self {
        self.poster = poster;
        self
    }

    pub fn with_strip(mut self, strip: Option<Strip>) -> Self {
        self.strip = strip;
        self
    }

    pub fn along(mut self, from: &str, to: &str) -> Self {
        self.path = (from.to_owned(), to.to_owned());
        self.log = Log::new(self.name());
        self
    }

    fn name(&self) -> &'static str {
        match (self.leaving.role, self.arriving.role) {
            (Role::Cards, Role::Title) => "la carte devient la page",
            (Role::Title, Role::Cards) => "la page retourne dans sa carte",
            (_, Role::Film) => "la page devient le film",
            (Role::Film, _) => "le film se replie",
            _ => "d'une scène à l'autre",
        }
    }

    /// Cette navigation défait-elle celle-ci ?
    pub fn turns(&self, from: &str, to: &str) -> bool {
        self.path.0 == to && self.path.1 == from
    }

    /// Le même voyage, retourné : tout repart d'où il est, avec sa vitesse.
    pub fn turned(mut self) -> Self {
        std::mem::swap(&mut self.leaving, &mut self.arriving);
        self.strip = None;
        let (from, to) = std::mem::take(&mut self.path);
        self.along = Sprung {
            value: 1.0 - self.along.value,
            velocity: -self.along.velocity,
            target: 1.0,
        };
        self.frame.turn(self.arriving.place);
        self.ready = false;
        self.told = false;
        self.turned = true;
        self.along(&to, &from)
    }

    pub fn ready(&self) -> bool {
        self.ready
    }

    /// La page d'arrivée est prête : elle paraît où qu'en soit le cadre.
    pub fn arrives(&mut self) {
        self.ready = true;
    }

    /// La page d'arrivée peut monter le reste d'elle-même : plus rien ne se voit bouger. Vrai UNE fois.
    pub fn settles(&mut self) -> bool {
        // Des cartes n'ont rien à compléter ; la page où un film se replie reprend sa propre image tout de suite.
        let whole = self.arriving.role == Role::Cards || self.leaving.role == Role::Film;
        let there = self.ready && (whole || self.along.value >= NEARLY_THERE);
        there && !std::mem::replace(&mut self.told, true)
    }

    fn spring(&self) -> Spring {
        match (self.leaving.role, self.arriving.role) {
            (_, Role::Film) | (Role::Film, _) => GRAND,
            (_, Role::Cards) => RETURN,
            _ => VOYAGE,
        }
    }

    /// Une image de plus ; faux quand on est arrivé.
    pub fn advance(&mut self, at: Instant, window: &Window) -> bool {
        self.log.note(at);
        let dt = self.clock.tick(at);
        // La page s'est complétée à une image D'AVANT : sans le cadre, elle montre déjà la même chose.
        let complete = self.told;
        self.follow(window_frame(window));
        let since = *self.since.get_or_insert(at);
        self.glass_left = match self.turned {
            true => 0.0,
            false => glass::leaves(at.saturating_duration_since(since), HELD),
        };
        if self.glass_left <= 0.0 {
            self.glide(dt);
        }
        self.fade(dt);
        !(complete && self.frame.rests() && self.along.value > 0.99 && self.settled() && self.strip_handed())
    }

    /// Le ruban arrivé reste posé sur celui du lecteur le temps qu'il se peigne : né à cette image, il est d'abord gris.
    fn strip_handed(&mut self) -> bool {
        if self.strip.is_none() || self.covering >= STRIP_COVERS {
            return true;
        }
        arrival::set_strip_flies(false);
        self.covering += 1;
        false
    }

    /// Où l'on arrive : la page le dit elle-même, et peut changer d'avis en route (elle défile, la fenêtre change).
    fn follow(&mut self, window: Frame) {
        match self.arriving.role {
            Role::Film => self.arriving.place = window,
            Role::Title => {
                let told = arrival::picture().filter(|picture| Frame::of(picture.scene).stands());
                if let Some(told) = told {
                    self.arriving.place = Frame::of(told.scene);
                    // Le film garde son image jusqu'au bout : celle de la page se fond par-dessus.
                    if self.leaving.role != Role::Film {
                        self.picture = Some(told);
                    }
                }
            }
            Role::Cards => {
                if let Some((place, radius)) = comeback::landing(self.arriving.place.bounds()) {
                    self.arriving.place = Frame::of(place);
                    self.poster = self.arriving.place;
                    self.radius = radius.into();
                }
            }
        }
        self.frame.aim(self.arriving.place);
    }

    fn glide(&mut self, dt: f32) {
        let spring = self.spring();
        // Vers une carte, la largeur va plus vite : le cadre est déjà une affiche quand il s'y pose.
        let width = match self.arriving.role {
            Role::Cards => Spring::new(spring.response * 0.78, spring.damping),
            _ => spring,
        };
        self.frame.step(spring, width, dt);
        self.along.step(spring, dt);
    }

    /// Une règle tient tous les fondus : à tout instant un calque PLEIN couvre ce qui bouge. Jamais deux calques à demi
    /// transparents l'un sur l'autre — le fond s'y verrait.
    fn fade(&mut self, dt: f32) {
        let far = self.along.value;
        match (self.leaving.role, self.arriving.role) {
            (Role::Cards, Role::Title) => {
                if self.ready {
                    self.hero.go(1.0);
                    if self.hero.value() > 0.4 {
                        self.arriving.fade.go(1.0);
                    }
                }
                self.leaving.fade.go(if self.hero.full() { 0.0 } else { 1.0 });
                self.steps(dt, (HERO_IN, CARDS_OUT, PAGE_IN));
            }
            (_, Role::Cards) => {
                self.leaving.fade.go(0.0);
                if self.ready && far < STILL_COVERED {
                    // Tout l'écran est encore couvert : les cartes sont là d'un coup, pas à travers un voile.
                    self.arriving.fade = Fader::at(1.0);
                } else if self.ready {
                    self.arriving.fade.go(1.0);
                }
                if self.arriving.fade.full() && far > HANDS_OVER {
                    self.hero.go(0.0);
                }
                self.steps(dt, (HERO_OUT, PAGE_OUT, CARDS_IN));
            }
            (from, _) => {
                let covered = from != Role::Cards && self.picture.is_some();
                if self.ready && far > FILM_SHOWS {
                    self.arriving.fade.go(1.0);
                }
                // L'image tient l'écran : la page quittée s'éteint tout de suite. Sinon, une fois couverte.
                if covered || self.arriving.fade.full() {
                    self.leaving.fade.go(0.0);
                }
                self.steps(dt, (HERO_IN, PAGE_OUT, FILM_IN));
            }
        }
    }

    fn steps(&mut self, dt: f32, (hero, leaving, arriving): (f32, f32, f32)) {
        self.hero.step(hero, dt);
        self.leaving.fade.step(leaving, dt);
        self.arriving.fade.step(arriving, dt);
    }

    fn settled(&self) -> bool {
        let handed = self.arriving.role != Role::Cards || self.hero.gone();
        self.arriving.fade.full() && self.leaving.fade.gone() && handed
    }

    /// Arrivé : le bilan au journal.
    pub fn land(&self) {
        self.log.write();
    }
}

#[cfg(test)]
#[path = "state_tests.rs"]
mod tests;
