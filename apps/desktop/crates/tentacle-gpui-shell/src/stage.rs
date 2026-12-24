//! CE QUI SE VOIT DE LA PAGE, dans l'ordre : la page affichée, celle qu'on quitte par-dessus elle le temps de sa sortie —
//! ou les deux dans un voyage (`voyage`) —, le bandeau du haut d'une page défilée, la barre de défilement, le bouton
//! de retour, la colonne.
use std::time::Instant;

use gpui::{Context, Div, Window, div, prelude::*, px};
use tentacle_gpui_kit::motion::plane::{Shown, plane};
use tentacle_gpui_kit::motion::stack::stack;
use tentacle_gpui_kit::motion::{aside, homecoming};
use tentacle_gpui_kit::page;
use tentacle_gpui_kit::paint::ambient;
use tentacle_gpui_kit::paint::frost::crown;
use tentacle_gpui_kit::route::Chrome;

use crate::app::{Leaving, ShellRoot, cache_at_birth};
use crate::page_layers::{PageLayer, column_layer, window_grip};
use crate::voyage::Pages;

/// La plaque d'une page quittée : l'aplat et SES lumières, calées sur celles de la racine (toute la fenêtre).
fn plate(leaving: &Leaving, window: &Window, cx: &Context<ShellRoot>) -> Div {
    let viewport = window.viewport_size();
    let lights = ambient::layer(leaving.backdrop, cx).map(|layer| {
        div()
            .absolute()
            .top(-leaving.place.top)
            .left(if leaving.bled { px(0.0) } else { -leaving.place.left })
            .w(viewport.width)
            .h(viewport.height)
            .child(layer)
    });
    div()
        .absolute()
        .inset_0()
        .overflow_hidden()
        .bg(ambient::ink())
        .children(lights)
}

/// La page quittée : elle ne parle plus pour l'app, et se rejoue de son cache.
fn left_page(leaving: &Leaving) -> PageLayer<'_> {
    PageLayer {
        host: &leaving.page,
        cached: true,
        place: leaving.place,
        bleeds: leaving.bled,
        video: leaving.was_stage,
        left: true,
        backdrop: None,
    }
}

impl ShellRoot {
    /// `left_page_opacity` : la page quittée est encore à l'écran, à cette opacité.
    pub(crate) fn stage(
        &mut self,
        place: page::Place,
        left_page_opacity: Option<f32>,
        column_moves: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Div {
        let shell_route = self.chrome == Chrome::Shell;
        // Un profil vient d'être choisi : l'app monte à sa place, la colonne entre par la gauche.
        let home = homecoming::now().filter(|_| self.voyage.is_none());
        let aside = px(page::COLUMN_INSET) * 2.0 + place.left;
        // La colonne revient quand un film se replie.
        let column_shown = self.voyage.as_ref().and_then(|voyage| voyage.column(aside, window));
        let now = Instant::now();
        let entering = home.is_some() || homecoming::covered();
        // Ouvrir ou replier la colonne : elle change de largeur, la page glisse avec son bord.
        let column_grows = crate::column::advance(window, cx);
        let column_moves = column_moves || column_grows;
        self.push_page(place, window, cx);
        let moves = self.voyage.is_some() || left_page_opacity.is_some() || entering || self.page_born_in_draw;
        let glass = self.page_glass.step(moves, now);
        let column_glass = self
            .column_glass
            .step(entering || column_grows || column_shown.is_some(), now);
        if glass.min(column_glass) < 1.0 {
            window.request_animation_frame();
        }
        let glassy = |glass: f32| Shown { glass, ..Shown::PLAIN };
        let page = PageLayer {
            cached: self.cached(window),
            host: &self.page,
            place,
            bleeds: page::bleeds(),
            video: self.chrome == Chrome::Stage,
            left: false,
            backdrop: None,
        };
        let leaving = self.leaving.as_ref().zip(left_page_opacity);
        let mut stage = div().absolute().inset_0();
        let column_on_top = shell_route && leaving.is_none_or(|(l, _)| l.was_shell);
        if let Some((voyage, (leaving, _))) = self.voyage.as_ref().zip(leaving) {
            let pages = Pages {
                leaving: left_page(leaving).build().into_any_element(),
                arriving: page.build().occlude().into_any_element(),
            };
            stage = stage.child(voyage.layers(pages, window));
            // La colonne s'écarte quand le film s'ouvre.
            if leaving.was_shell && !shell_route {
                let aside = page::COLUMN_WIDTH + page::COLUMN_INSET * 2.0;
                let shown = voyage.column(px(aside), window).unwrap_or(Shown::PLAIN);
                stage = stage.child(plane(shown, column_layer(&self.nav, true)));
            }
        } else {
            // Dessous : la page d'arrivée. Par-dessus : la page quittée, sur sa plaque d'encre (sans elle, l'arrivée se
            // lirait à travers pendant le fondu). La colonne : dessus entre deux pages de la coquille ; AVEC la page
            // quittée vers une page nue ; SOUS la page nue qui s'efface.
            let page = page.build().when(leaving.is_some(), InteractiveElement::occlude);
            let mut layers = vec![if home.is_some() {
                page.into_any_element()
            } else {
                plane(glassy(glass), aside::page(page)).into_any_element()
            }];
            if shell_route && !column_on_top {
                layers.push(column_layer(&self.nav, true).into_any_element());
            }
            let arrived = layers.len();
            // Un clic va à la page qu'on VOIT : à celle qui s'efface tant qu'elle couvre l'autre, puis à l'arrivée.
            let covered = leaving.is_none_or(|(leaving, _)| leaving.exit.covers(now));
            if let Some((leaving, opacity)) = leaving {
                // Le fondu se fait sur la SCÈNE : rien ne se redessine, la page quittée ne change plus.
                let shown = Shown {
                    opacity,
                    frozen: true,
                    glass: leaving.exit.glass(now),
                    ..Shown::PLAIN
                };
                let layer = PageLayer {
                    backdrop: Some(plate(leaving, window, cx)),
                    ..left_page(leaving)
                };
                layers.push(plane(shown, layer.build().occlude()).into_any_element());
                if leaving.was_shell && !shell_route {
                    layers.push(plane(shown, column_layer(&self.nav, true)).into_any_element());
                }
            }
            let near = if covered { 0..layers.len() } else { 0..arrived };
            stage = stage.child(stack(layers, &near.collect::<Vec<_>>()));
        }
        // Ce que la coquille pose sur la page d'arrivée paraît avec elle.
        let arrives = Shown {
            opacity: self.voyage.as_ref().map_or(1.0, |voyage| voyage.arrived()),
            ..glassy(if home.is_some() { 1.0 } else { glass })
        };
        // Sous le bouton de retour, ce que la page défilée y ferait passer.
        if shell_route {
            stage = stage.child(plane(arrives, crown::over_page()));
        }
        // La gouttière de la barre de défilement (8 points), comme le web — pas sur la scène du lecteur.
        if self.chrome != Chrome::Stage {
            stage = stage.child(plane(arrives, crate::scrollbar::page_scrollbar(window, cx)));
        }
        if shell_route {
            let nav = self.nav.read(cx);
            let back = crate::comeback::button(&|path| nav.label_of(path, cx), cx);
            stage = stage
                .children(window_grip(cx))
                .children(back.map(|back| plane(arrives, back)));
        } else if self.chrome == Chrome::Bare && page::bleeds() {
            stage = stage.children(window_grip(cx));
        }
        let size = window.viewport_size();
        let column = (shell_route && (column_on_top || self.voyage.is_some())).then(|| {
            let layer = column_layer(&self.nav, !column_moves);
            if home.is_some() {
                return layer.into_any_element();
            }
            plane(column_shown.unwrap_or(glassy(column_glass)), layer).into_any_element()
        });
        let Some(home) = home else {
            return stage.children(column);
        };
        div()
            .absolute()
            .inset_0()
            .child(plane(home.app(size), stage))
            .children(column.map(|column| plane(home.column(size), column)))
    }

    /// La colonne a changé de largeur sous la même page : la page part de là où elle était.
    fn push_page(&mut self, place: page::Place, window: &mut Window, cx: &mut Context<Self>) {
        let now = (self.visit, window.viewport_size().width, place.left);
        let before = self.placed.replace(now);
        if let Some((visit, width, left)) = before
            && (visit, width) == (now.0, now.1)
            && left != place.left
            && self.chrome == Chrome::Shell
        {
            aside::shift(f32::from(left - place.left), page::bleeds(), window, cx);
        }
    }

    /// La page affichée se rejoue-t-elle de son cache ? Née PENDANT ce rendu (`follow_route`), elle se dessine une image
    /// SANS lui. GPUI ne retient, pour une vue en cache, que les entités consultées pour la PREMIÈRE fois de l'image
    /// pendant son rendu (`detect_accessed_entities` : une différence) — or une entité créée est déjà « consultée »
    /// (`EntityMap::insert`). Mise en cache dans l'image de sa naissance, la page et tout ce qu'elle a créé
    /// manquaient à l'ensemble de son hôte : dès l'image suivante la fenêtre ne les suivait plus, et leur
    /// `cx.notify()` (la réponse du moteur) ne redessinait RIEN — « Chargement… » pour toujours, la fiche vide en
    /// venant de l'accueil (besoin n° 18 de `comptes`, F-R1). L'image d'après, son premier rendu en cache les voit
    /// toutes.
    fn cached(&mut self, window: &Window) -> bool {
        let cached = !std::mem::take(&mut self.page_born_in_draw) || cache_at_birth();
        if !cached {
            window.request_animation_frame();
        }
        cached
    }
}
