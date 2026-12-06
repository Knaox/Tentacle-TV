//! La RACINE de la fenêtre : le bandeau des feux, la page de la route, la barre du haut qui flotte
//! dessus, et la transition entre deux pages (`transition`). Disposition de la coquille CEF sur
//! macOS : un bandeau de 38 points, puis la PAGE sur toute la place qui reste.
use std::collections::HashMap;
use std::time::Instant;

use gpui::{
    AnyView, App, Context, Div, Entity, Pixels, StyleRefinement, Subscription, Window, div, prelude::*, px, relative,
};
use tentacle_gpui_kit::paint::ambient::{self, Backdrop};
use tentacle_gpui_kit::route::{self, Chrome, Route};
use tentacle_gpui_kit::{images, page, theme};

use crate::page_host::PageHost;
use crate::top_nav::TopNav;
use crate::transition::Exit;

/// La page quittée, tenue à l'écran puis effacée par-dessus l'arrivée (`navigate.rs`).
pub(crate) struct Leaving {
    pub page: Entity<PageHost>,
    /// Elle était une page de la coquille (sous la barre du haut).
    pub was_shell: bool,
    /// Elle défilait dans son cadre (`page::own_scroll`) : aucune gouttière, pendant sa sortie aussi.
    pub full_width: bool,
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
    pub(crate) nav: Entity<TopNav>,
    pub(crate) leaving: Option<Leaving>,
    /// Le défilement laissé à chaque visite de l'historique (rendu au retour).
    pub(crate) scrolls: HashMap<u64, Pixels>,
    /// La page d'arrivée est née PENDANT ce rendu : sa première image se fait SANS cache (voir
    /// `render`).
    pub(crate) page_born_in_draw: bool,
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
        None => cx.new(|_| crate::not_found::NotFound).into(),
    };
    PageHost::new(page, cx)
}

impl ShellRoot {
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        ambient::set_backdrop(shell_backdrop(route::chrome(cx)), cx);
        let page = build_page(window, cx);
        let nav = cx.new(TopNav::new);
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
            focus: cx.focus_handle(),
            // Une navigation réveille la racine ; la page change au rendu (il lui faut la fenêtre).
            _route: route::observe(cx, |_, cx| cx.notify()),
            // La session change : les gardes sont relues au rendu suivant.
            _session: tentacle_gpui_kit::session::observe(cx, |_, cx| cx.notify()),
        }
    }
}

/// Le fond d'une page d'après son habillage : le fond d'ambiance sous la barre de la coquille,
/// l'encre seule pour une page nue (qui peut demander le sien en naissant : la fiche, Octave).
pub(crate) fn shell_backdrop(chrome: Chrome) -> Backdrop {
    if chrome == Chrome::Shell {
        Backdrop::Ours
    } else {
        Backdrop::Plain
    }
}

/// Une page dans son calque (voir `PageHost` : cache de vue, cache des images) ; `backdrop` : le
/// fond de la plaque d'une page quittée, posé SOUS elle.
fn page_layer(host: &Entity<PageHost>, cached: bool, gutter: bool, backdrop: Option<Div>) -> Div {
    // La gouttière de la barre de défilement reste à droite (`scrollbar.rs`) — pas sur la scène du
    // lecteur : la vidéo va jusqu'au bord de la fenêtre (besoin de `lecteur`, 17/11).
    div()
        .absolute()
        .top_0()
        .left_0()
        .bottom_0()
        .right(px(if gutter { page::SCROLLBAR_WIDTH } else { 0.0 }))
        .children(backdrop)
        .child(PageHost::element(host, cached))
        // Ses images à elle : rien de ce qui suit ne lui est compté (I-6).
        .child(images::release())
}

/// La barre du haut dans sa zone de 68 (`fixed inset-x-0 h-[68px]`), en vue mise en cache — sauf
/// quand elle s'efface avec la page quittée. `gutter` : elle s'arrête à la gouttière de défilement
/// (sinon, page qui défile dans son cadre, elle va jusqu'au bord comme dans la référence).
fn nav_layer(nav: &Entity<TopNav>, cached: bool, gutter: bool) -> Div {
    let view: AnyView = nav.clone().into();
    let view = if cached {
        view.cached(StyleRefinement::default().size_full()).into_any_element()
    } else {
        view.into_any_element()
    };
    div()
        .absolute()
        .top_0()
        .left_0()
        .right(px(if gutter { page::SCROLLBAR_WIDTH } else { 0.0 }))
        .h(theme::TOPNAV_HEIGHT)
        .child(view)
        .child(images::release())
}

/// Le bandeau : sur le fond de la racine (l'encre, le fond d'ambiance), « Tentacle TV » au centre (12/500 tertiaire), et la poignée de la fenêtre.
fn band() -> impl IntoElement {
    let p = theme::palette();
    div()
        .id("host-band")
        .h(theme::BAND_HEIGHT)
        .w_full()
        .flex_none()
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

impl Render for ShellRoot {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        tentacle_gpui_kit::launch_clock::mark("première image");
        self.follow_route(window, cx);
        if window.focused(cx).is_none() {
            window.focus(&self.focus, cx);
        }
        // Une image dessinée commence ici : le cache des images évince ce qui ne sert plus AVANT
        // que les pages ne redemandent les leurs.
        images::begin_frame(window, cx);
        let exit_opacity = self.advance_exit(window, cx);
        // L'assise de la barre suit le défilement de la page : la barre est en cache, on ne la
        // réveille que si la valeur change.
        let scroll_top = page::scroll_top(cx);
        self.nav.update(cx, |nav, cx| nav.set_scroll_top(scroll_top, cx));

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
        // Une page qui défile dans SON cadre (page d'extension, `page::own_scroll`) : ni gouttière, ni
        // barre de défilement de la coquille — elle pose la sienne en surimpression sur son cadre.
        let gutter = self.chrome != Chrome::Stage && page::own_scroll(cx).is_none();
        let mut stage = div()
            .relative()
            .flex_1()
            .min_h_0()
            .child(page_layer(&self.page, page_cached, gutter, None));
        let nav_on_top = shell_route && leaving.is_none_or(|(l, _)| l.was_shell);
        if shell_route && !nav_on_top {
            stage = stage.child(nav_layer(&self.nav, true, gutter));
        }
        if let Some((leaving, opacity)) = leaving {
            // Sa plaque : l'encre et SON fond d'ambiance, calé sur celui de la racine (qui part du
            // haut de la fenêtre, sous le bandeau des feux).
            let backdrop = ambient::layer(leaving.backdrop, cx).map(|layer| {
                div()
                    .absolute()
                    .top(-theme::BAND_HEIGHT)
                    .left_0()
                    .right_0()
                    .bottom_0()
                    .child(layer)
            });
            let mut layer = page_layer(&leaving.page, !fading, !leaving.full_width, backdrop)
                .bg(ambient::ink())
                .opacity(opacity)
                .occlude();
            if leaving.was_shell && !shell_route {
                layer = layer.child(nav_layer(&self.nav, !fading, !leaving.full_width));
            }
            stage = stage.child(layer);
        }
        if nav_on_top {
            stage = stage.child(nav_layer(&self.nav, true, gutter));
        }
        // La gouttière de la barre de défilement (8 points), comme le web — pas sur la scène du lecteur.
        if self.chrome != Chrome::Stage {
            stage = stage.child(crate::scrollbar::page_scrollbar(window, cx));
        }
        let layers = tentacle_gpui_kit::layers::render(window, cx);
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
            .flex()
            .flex_col()
            .text_color(p.text_primary)
            .font_family(theme::FONT_TEXT)
            .text_size(px(16.0))
            // L'interligne du web : `body { line-height: 1.5 }` (préflight Tailwind), RELATIF à la taille —
            // un texte qui ne pose que sa taille hérite de 1,5 × elle, jamais de 24 points (G-4, 29/11).
            .line_height(relative(1.5));
        // La scène du lecteur : RIEN n'est peint derrière (la vidéo est SOUS la fenêtre). Partout
        // ailleurs la racine pose le fond de la page et le bandeau des feux.
        let root = if self.chrome == Chrome::Stage {
            root.child(stage)
        } else {
            // Le fond de la page affichée, sous TOUT (bandeau et barre compris), fixe : la page
            // défile dessus. Il s'arrête à la gouttière de défilement, comme la référence.
            let backdrop = ambient::layer(ambient::backdrop(cx), cx).map(|layer| {
                div()
                    .absolute()
                    .top_0()
                    .left_0()
                    .bottom_0()
                    .right(px(if page::own_scroll(cx).is_some() {
                        0.0
                    } else {
                        page::SCROLLBAR_WIDTH
                    }))
                    .child(layer)
            });
            root.bg(ambient::ink())
                .children(backdrop)
                // Le bandeau des feux : macOS seulement. Ailleurs, le vrai cadre du système porte le titre ;
                // un bandeau de 0 de haut y laissait déborder « Tentacle TV » au-dessus de la page.
                .children(cfg!(target_os = "macos").then(band))
                .child(stage)
        };
        // « La page arrive » : la barre fine, si l'arrivée se fait attendre (serveur lent).
        let root = root.children(crate::route_progress::bar(self.held_since(), window));
        // Les calques de racine (le lecteur hors des routes, les recouvrements), par-dessus tout.
        root.children(layers.into_iter().map(|layer| div().absolute().inset_0().child(layer)))
    }
}
