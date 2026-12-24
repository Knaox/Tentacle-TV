//! QUEL VOYAGE pour cette navigation : d'où part la page qui s'ouvre, où retourne celle qu'on quitte. Retenu par visite
//! de l'historique : la même fiche ouverte deux fois, de deux cartes, se replie chaque fois dans la bonne.
use std::collections::HashMap;

use gpui::{App, Window};
use tentacle_gpui_kit::arrival::{self, Origin};
use tentacle_gpui_kit::device;

use super::geometry::Frame;
use super::state::Voyage;
use super::{Layer, Leg, Role};

/// Sans image de scène, la page d'un titre s'ouvre comme si elle en avait une : neuf dixièmes de la fenêtre.
const SCENE_SHARE: f32 = 0.9;

/// D'où une page s'est ouverte.
#[derive(Clone, Debug)]
enum Source {
    Card(Origin),
    /// De la grande image de la page d'avant (« Lire » d'une fiche, de la scène de l'accueil).
    Scene,
}

#[derive(Default)]
pub(crate) struct Origins(HashMap<u64, Source>);

/// Le titre qu'une adresse ouvre, et son rôle. PUR.
fn opens(path: &str) -> Option<(Role, &str)> {
    let title = |prefix: &str| path.strip_prefix(prefix).filter(|id| !id.is_empty());
    title("/media/")
        .map(|id| (Role::Title, id))
        .or_else(|| title("/watch/").map(|id| (Role::Film, id)))
}

/// Le film joue dans sa petite fenêtre (`arrival::film_apart`), et l'on va au lecteur ou l'on en vient : c'est elle qui
/// bouge. Un geste, un mouvement. PUR.
fn flies_alone(from: &str, to: &str, apart: bool) -> bool {
    let film = |path: &str| opens(path).is_some_and(|(role, _)| role == Role::Film);
    apart && (film(from) || film(to))
}

pub(super) fn window_frame(window: &Window) -> Frame {
    let size = window.viewport_size();
    Frame::new(0.0, 0.0, size.width.into(), size.height.into())
}

/// La scène d'une page qui n'a pas encore dit la sienne.
pub(super) fn scene_frame(window: Frame) -> Frame {
    Frame {
        h: window.h * SCENE_SHARE,
        ..window
    }
}

impl Origins {
    /// Le voyage de cette navigation, s'il y en a un à faire ; `now` : celui qui se jouait encore.
    pub fn sail(&mut self, leg: Leg, now: Option<Voyage>, window: &Window, cx: &mut App) -> Option<Voyage> {
        self.0.retain(|visit, _| leg.alive.contains(visit));
        let (left, reached) = leg.visits;
        let whole = window_frame(window);
        // Les tuiles de la page quittée ne parlent plus, qu'on en parte ou non.
        let title = opens(leg.to).map(|(_, id)| id);
        let tile = arrival::take_source(title.unwrap_or_default(), window);
        // L'origine se retient même quand rien ne bouge : le mouvement peut être rendu avant le retour.
        if reached > left
            && let Some(id) = title
        {
            let card = arrival::take_origin(cx, id).or(tile).map(Source::Card);
            // Un film s'ouvre toujours de sa page, même sans image.
            let page = opens(leg.from).is_some_and(|(role, _)| role == Role::Title);
            let scene = || (page || leg.left.is_some()).then_some(Source::Scene);
            if let Some(source) = card.or_else(scene) {
                self.0.insert(reached, source);
            }
        }
        if flies_alone(leg.from, leg.to, arrival::film_apart()) {
            arrival::set_left_picture(None);
            return None;
        }
        // Le film garde l'image d'où il s'est ouvert : son attente la montre, sans la moindre coupure.
        let films = opens(leg.to).is_some_and(|(role, _)| role == Role::Film);
        let kept = matches!(self.0.get(&reached), Some(Source::Scene)) && films;
        arrival::set_left_picture(leg.left.clone().filter(|_| kept));
        if device::reduced_motion() {
            return None;
        }
        if let Some(now) = now.filter(|now| now.turns(leg.from, leg.to)) {
            return Some(now.turned());
        }
        // En avant, la page s'ouvre depuis sa source ; en arrière, celle qu'on quitte y retourne.
        let back = reached < left;
        let (opened, _) = opens(if back { leg.from } else { leg.to })?;
        // Un film qu'on quitte sans son image (un geste de retour, mpv trop lent) : rien à replier qu'une boîte noire.
        if opens(leg.from).is_some_and(|(role, _)| role == Role::Film) && leg.left.is_none() {
            return None;
        }
        let source = self.0.get(if back { &left } else { &reached })?;
        let place = |role: Role| match role {
            Role::Film => whole,
            _ => scene_frame(whole),
        };
        let picture = leg.left.as_ref().map(|picture| Frame::of(picture.scene));
        // La page quittée a défilé : sa scène n'est presque plus à l'écran, c'est elle, telle qu'on la voit, qui bouge.
        let shown = picture.filter(|scene| scene.seen_in(whole) > 0.5);
        let voyage = match (source, back) {
            (Source::Card(origin), false) => {
                let cards = Layer::new(Role::Cards, Frame::of(origin.bounds), 1.0);
                let page = Layer::new(opened, place(opened), 0.0);
                Voyage::new(cards, page, None, origin.radius).with_poster(Frame::of(origin.rest))
            }
            (Source::Card(origin), true) => {
                let page = Layer::new(opened, shown.unwrap_or(whole), 1.0);
                let cards = Layer::new(Role::Cards, Frame::of(origin.rest), 0.0);
                Voyage::new(page, cards, leg.left.filter(|_| shown.is_some()), origin.radius)
            }
            (Source::Scene, false) => {
                let page = Layer::new(Role::Title, shown.unwrap_or(scene_frame(whole)), 1.0);
                let strip = leg.strip.filter(|_| opened == Role::Film);
                Voyage::new(page, Layer::new(opened, place(opened), 0.0), leg.left, gpui::px(0.0)).with_strip(strip)
            }
            (Source::Scene, true) => {
                let page = Layer::new(opened, shown.unwrap_or(whole), 1.0);
                let scene = Layer::new(Role::Title, scene_frame(whole), 0.0);
                Voyage::new(page, scene, leg.left, gpui::px(0.0))
            }
        };
        Some(voyage.along(leg.from, leg.to))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_title_or_its_film_is_a_place_to_sail_to() {
        assert_eq!(opens("/media/42"), Some((Role::Title, "42")));
        assert_eq!(opens("/watch/42"), Some((Role::Film, "42")));
        assert!(opens("/media/").is_none() && opens("/library/42").is_none() && opens("/").is_none());
    }

    #[test]
    fn a_film_in_its_own_window_moves_alone() {
        // Qui anime ? L'incrustation, dans les deux sens, d'où que l'on vienne — la page ne voyage pas en plus.
        for page in ["/media/42", "/", "/library/7", "/octave"] {
            assert!(flies_alone(page, "/watch/42", true), "retour au lecteur depuis {page}");
            assert!(flies_alone("/watch/42", page, true), "réduire vers {page}");
            // Sans incrustation : la page devient le film, et le film se replie.
            assert!(!flies_alone(page, "/watch/42", false) && !flies_alone("/watch/42", page, false));
        }
        // Pendant qu'il joue à part, les autres pages voyagent comme d'habitude.
        assert!(!flies_alone("/", "/media/42", true) && !flies_alone("/media/42", "/", true));
    }
}
