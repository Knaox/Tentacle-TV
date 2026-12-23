//! La RACINE de la fenêtre : la colonne à gauche, la page de la route à sa droite, le bouton de retour en
//! haut de la page, et la transition entre deux pages (`transition`). Une page sans colonne (la
//! connexion, « Qui regarde ? ») a la fenêtre entière, sous le bandeau des feux.
use std::collections::HashMap;
use std::time::Instant;

use gpui::{AnyView, App, Context, Entity, Pixels, Subscription, Window, div, prelude::*, px, relative};
use tentacle_gpui_kit::paint::ambient::{self, Backdrop};
use tentacle_gpui_kit::paint::frost;
use tentacle_gpui_kit::route::{self, Chrome, Route};
use tentacle_gpui_kit::{comeback, images, page, theme};

use crate::column::Column;
use crate::page_host::PageHost;
use crate::page_layers::{PageLayer, column_layer, lights_at, place_for, window_grip};
use crate::transition::Exit;

/// La page quittée, tenue à l'écran puis effacée par-dessus l'arrivée (`navigate.rs`).
pub(crate) struct Leaving {
    pub page: Entity<PageHost>,
    /// Elle était une page de la coquille (à droite de la colonne).
    pub was_shell: bool,
    /// Elle était la scène du lecteur.
    pub was_stage: bool,
    /// Sa place dans la fenêtre, et si elle passait sous la colonne : elle les garde pendant sa sortie.
    pub place: page::Place,
    pub bled: bool,
    /// Le fond qu'elle avait derrière elle (sa plaque le reprend pendant le fondu).
    pub backdrop: Backdrop,
    pub exit: Exit,
    /// Depuis quand elle attend l'arrivée.
    pub since: Instant,
}

pub struct ShellRoot {
    /// La navigation et la visite que la page affichée représente, et son adresse.
    pub(crate) generation: u64,
    pub(crate) visit: u64,
    pub(crate) route: Route,
    pub(crate) chrome: Chrome,
    pub(crate) page: Entity<PageHost>,
    pub(crate) nav: Entity<Column>,
    pub(crate) leaving: Option<Leaving>,
    /// Le défilement laissé à chaque visite de l'historique (rendu au retour).
    pub(crate) scrolls: HashMap<u64, Pixels>,
    /// La page d'arrivée est née PENDANT ce rendu : sa première image se fait SANS cache (voir
    /// `render`).
    pub(crate) page_born_in_draw: bool,
    /// Où sont posés les feux de macOS.
    lights: gpui::Point<Pixels>,
    /// Le focus de la racine, pris quand rien d'autre ne l'a : sans lui, une touche (« / ») n'atteint
    /// que la racine de la fenêtre, jamais celle de la coquille.
    focus: gpui::FocusHandle,
    _route: Subscription,
    _session: Subscription,
}

/// Banc seulement (`TENTACLE_BENCH_CACHE_AT_BIRTH`) : rejoue le défaut d'avant — la page mise en
/// cache dès l'image de sa naissance — pour le PROUVER (`poke`, `state.pageRenders`).
fn cache_at_birth() -> bool {
    cfg!(feature = "bench") && std::env::var_os("TENTACLE_BENCH_CACHE_AT_BIRTH").is_some()
}

/// Chaque page est une entité neuve à chaque navigation (comme une route React démontée) : ce
/// qu'elle retient est libéré en la quittant.
pub(crate) fn build_page(window: &mut Window, cx: &mut App) -> Entity<PageHost> {
    let page: AnyView = match route::build_page(window, cx) {
        Some(page) => page,
        // Une adresse qu'aucune zone ne connaît : la page introuvable de la référence.
        None => cx.new(|cx| crate::not_found::NotFound::new(cx)).into(),
    };
    PageHost::new(page, cx)
}

impl ShellRoot {
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        crate::column::fit(window);
        ambient::set_backdrop(shell_backdrop(route::chrome(cx)), cx);
        page::set_place(place_for(route::chrome(cx), false, false, window));
        let page = build_page(window, cx);
        let nav = cx.new(Column::new);
        // Les menus de la barre s'ancrent aux places de CETTE fenêtre ; ⌘K et Échap la retrouvent.
        crate::nav_places::set_main(window);
        crate::nav_menu::set_handle(nav.downgrade(), window.window_handle(), cx);
        Self {
            generation: route::generation(cx),
            visit: route::visit_id(cx),
            route: route::current(cx),
            chrome: route::chrome(cx),
            page,
            nav,
            leaving: None,
            scrolls: HashMap::new(),
            page_born_in_draw: false,
            lights: lights_at(route::chrome(cx)),
            focus: cx.focus_handle(),
            // Une navigation réveille la racine ; la page change au rendu (il lui faut la fenêtre).
            _route: route::observe(cx, |_, cx| cx.notify()),
            // La session change : les gardes sont relues au rendu suivant.
            _session: tentacle_gpui_kit::session::observe(cx, |_, cx| cx.notify()),
        }
    }
}

/// Le fond d'une page d'après son habillage : les lumières derrière une page à colonne, l'aplat seul
/// pour une page nue (qui peut demander les siennes en naissant : Octave).
pub(crate) fn shell_backdrop(chrome: Chrome) -> Backdrop {
    if chrome == Chrome::Shell {
        Backdrop::Ours
    } else {
        Backdrop::Plain
    }
}

/// Le bandeau des feux au-dessus d'une page SANS colonne : « Tentacle TV » au centre (12/500 tertiaire),
/// et la poignée de la fenêtre.
fn band() -> impl IntoElement {
    let p = theme::palette();
    div()
        .id("host-band")
        .absolute()
        .top_0()
        .left_0()
        .right_0()
        .h(theme::BAND_HEIGHT)
        .flex()
        .items_center()
        .justify_center()
        .text_size(px(12.0))
        .line_height(px(16.0))
        .font_weight(theme::WEIGHT_MEDIUM)
        .text_color(p.text_tertiary)
        .child("Tentacle TV")
        .on_mouse_down(gpui::MouseButton::Left, |_, window, _| window.start_window_move())
}

impl ShellRoot {
    /// Les feux de macOS suivent la colonne (ouverte, repliée, absente).
    fn place_lights(&mut self, window: &Window) {
        let wanted = lights_at(self.chrome);
        if self.lights != wanted {
            self.lights = wanted;
            // GPUI n'a cette fonction que sous macOS : ailleurs, les boutons sont ceux du système.
            #[cfg(target_os = "macos")]
            window.set_traffic_light_position(wanted);
            #[cfg(not(target_os = "macos"))]
            let _ = window;
        }
    }
}

impl Render for ShellRoot {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        tentacle_gpui_kit::launch_clock::mark("première image");
        crate::skin_trace::frame();
        crate::column::fit(window);
        self.follow_route(window, cx);
        if window.focused(cx).is_none() {
            window.focus(&self.focus, cx);
        }
        // Une image dessinée commence ici : le cache des images évince ce qui ne sert plus AVANT
        // que les pages ne redemandent les leurs.
        images::begin_frame(window, cx);
        // Les couleurs changent (un film paraît, un thème se choisit) : la racine mène le passage, et le
        // fondu des lumières du fond. Rien des deux ne redemande d'image quand rien ne bouge.
        theme::live::drive(window);
        ambient::advance(window, cx);
        page::settle_scroll(window, cx);
        let column_moves = frost::advance(window, cx);
        let exit_opacity = self.advance_exit(window, cx);
        // La place de la page AVANT que rien ne la lise ; les feux suivent la colonne.
        let place = place_for(self.chrome, page::own_scroll(cx).is_some(), page::bleeds(), window);
        page::set_place(place);
        comeback::set_button_shown(crate::comeback::shown(cx));
        self.place_lights(window);

        let p = theme::palette();
        let shell_route = self.chrome == Chrome::Shell;
        // Dessous : la page d'arrivée. Par-dessus : la page quittée, sur sa plaque d'encre (sans
        // elle, l'arrivée se lirait à travers pendant le fondu). La barre : dessus entre deux pages
        // de la coquille ; AVEC la page quittée vers une page nue ; SOUS la page nue qui s'efface.
        let leaving = self.leaving.as_ref().zip(exit_opacity);
        let fading = leaving.is_some_and(|(l, _)| matches!(l.exit, Exit::Fading(_)));
        // Une page née PENDANT ce rendu (`follow_route`) se dessine une image SANS cache. GPUI ne
        // retient, pour une vue en cache, que les entités consultées pour la PREMIÈRE fois de l'image
        // pendant son rendu (`detect_accessed_entities` : une différence) — or une entité créée est
        // déjà « consultée » (`EntityMap::insert`). Mise en cache dans l'image de sa naissance, la
        // page et tout ce qu'elle a créé manquaient à l'ensemble de son hôte : dès l'image suivante
        // la fenêtre ne les suivait plus, et leur `cx.notify()` (la réponse du moteur) ne
        // redessinait RIEN — « Chargement… » pour toujours, la fiche vide en venant de l'accueil
        // (besoin n° 18 de `comptes`, F-R1). L'image d'après, son premier rendu en cache les voit
        // toutes.
        let page_cached = !std::mem::take(&mut self.page_born_in_draw) || cache_at_birth();
        if !page_cached {
            window.request_animation_frame();
        }
        let page = PageLayer {
            host: &self.page,
            cached: page_cached,
            place,
            bleeds: page::bleeds(),
            video: self.chrome == Chrome::Stage,
            backdrop: None,
        };
        let mut stage = div().absolute().inset_0().child(page.build());
        let column_on_top = shell_route && leaving.is_none_or(|(l, _)| l.was_shell);
        if shell_route && !column_on_top {
            stage = stage.child(column_layer(&self.nav, true));
        }
        if let Some((leaving, opacity)) = leaving {
            // Sa plaque : l'aplat et SES lumières, calées sur celles de la racine (toute la fenêtre).
            let viewport = window.viewport_size();
            let backdrop =
                div()
                    .absolute()
                    .inset_0()
                    .overflow_hidden()
                    .children(ambient::layer(leaving.backdrop, cx).map(|layer| {
                        div()
                            .absolute()
                            .top(-leaving.place.top)
                            .left(if leaving.bled { px(0.0) } else { -leaving.place.left })
                            .w(viewport.width)
                            .h(viewport.height)
                            .child(layer)
                    }));
            let page = PageLayer {
                host: &leaving.page,
                cached: !fading,
                place: leaving.place,
                bleeds: leaving.bled,
                video: leaving.was_stage,
                backdrop: Some(backdrop),
            };
            stage = stage.child(page.build().bg(ambient::ink()).opacity(opacity).occlude());
            if leaving.was_shell && !shell_route {
                stage = stage.child(column_layer(&self.nav, !fading).opacity(opacity));
            }
        }
        // La gouttière de la barre de défilement (8 points), comme le web — pas sur la scène du lecteur.
        if self.chrome != Chrome::Stage {
            stage = stage.child(crate::scrollbar::page_scrollbar(window, cx));
        }
        if shell_route {
            let nav = self.nav.read(cx);
            let back = crate::comeback::button(&|path| nav.label_of(path, cx), cx);
            stage = stage.children(window_grip(cx)).children(back);
        } else if self.chrome == Chrome::Bare && page::bleeds() {
            stage = stage.children(window_grip(cx));
        }
        if column_on_top {
            stage = stage.child(column_layer(&self.nav, !column_moves));
        }
        let layers = tentacle_gpui_kit::layers::render(window, cx);
        let (night, opening) = crate::opening::frame(window, cx)
            .map(|frame| (frame.under, frame.over))
            .unzip();
        // Le repli d'emoji de Linux (M-6) : tout le texte de la fenêtre en hérite.
        let root = theme::emoji::with_fallback(div())
            .size_full()
            .relative()
            // La mesure de l'instantané : l'appui qui cause une navigation est daté ici, avant tout.
            .child(crate::nav_clock::input_probe())
            // Le pointeur sorti de la fenêtre ne laisse rien « survolé » derrière lui (aperçu des cartes, 06/12).
            .child(tentacle_gpui_kit::pointer_leave::leave_watch())
            .track_focus(&self.focus)
            .on_key_down(crate::nav_menu::slash_opens_search)
            .on_key_down(crate::comeback::escape_goes_back)
            .text_color(p.text_primary)
            .font_family(theme::FONT_TEXT)
            .text_size(px(16.0))
            // L'interligne du web : `body { line-height: 1.5 }` (préflight Tailwind), RELATIF à la taille —
            // un texte qui ne pose que sa taille hérite de 1,5 × elle, jamais de 24 points (G-4, 29/11).
            .line_height(relative(1.5));
        // La scène du lecteur : RIEN n'est peint derrière (la vidéo est SOUS la fenêtre). Partout
        // ailleurs la racine pose le fond de la page et le bandeau des feux.
        let root = if self.chrome == Chrome::Stage {
            root.children(night).child(stage)
        } else {
            // Le fond de la page affichée, sous TOUT (bandeau, colonne et barre de défilement compris),
            // fixe : la page défile dessus.
            let backdrop = ambient::layer(ambient::backdrop(cx), cx);
            root.bg(ambient::ink())
                .children(night)
                .children(backdrop)
                // Le bandeau des feux : macOS seulement. Ailleurs, le vrai cadre du système porte le titre ;
                // un bandeau de 0 de haut y laissait déborder « Tentacle TV » au-dessus de la page.
                .children((place.top > px(0.0)).then(band))
                .child(stage)
        };
        // « La page arrive » : la barre fine, si l'arrivée se fait attendre (serveur lent).
        let root = root.children(crate::route_progress::bar(self.held_since(), window));
        // Les calques de racine (le lecteur hors des routes, les recouvrements), par-dessus tout ; puis
        // l'ouverture, le temps qu'elle se joue (sa nuit, elle, est SOUS tout le reste). Le glissé de
        // retour écoute en dernier : il passe avant.
        root.children(layers.into_iter().map(|layer| div().absolute().inset_0().child(layer)))
            .children(opening)
            .child(crate::comeback::swipe_goes_back())
            .child(crate::comeback::mouse_goes_back())
    }
}
