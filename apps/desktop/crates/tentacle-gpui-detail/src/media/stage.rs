//! LA SCÈNE d'une fiche (`.film`) : l'image du film sur neuf dixièmes de la fenêtre, colonne comprise,
//! fondue dans sa couleur ; au pied, le titre géant, les faits, le résumé et les gestes. Sans décor,
//! l'affiche fait la scène, à droite.
use gpui::{AnyElement, Context, Corners, Div, IntoElement, Window, div, prelude::*, px};
use tentacle_client::{FicheView, ProblemActionKey, ProblemAvailability, Refused, page_problem_of_refusal};
use tentacle_gpui_kit::components::page_problem;
use tentacle_gpui_kit::motion::{aside, depth};
use tentacle_gpui_kit::paint::scene_veil::{self, TextHeight};
use tentacle_gpui_kit::paint::shore;
use tentacle_gpui_kit::theme::{self, Scope, scoped};
use tentacle_gpui_kit::{arrival, bench, route};

use super::arrival::Cascade;
use super::geometry::{Geometry, PAD_LEFT, PAD_RIGHT, POSTER_ZOOM};
use super::ready::StageArt;
use super::{MediaPage, actions, facts, overview, sections, title};
use crate::paint::art::{self, Fit};

/// Le cadrage d'un décor (les visages sont hauts) et celui d'une affiche.
const BACKDROP_FOCUS: (f32, f32) = (0.5, 0.3);
const POSTER_FOCUS: (f32, f32) = (0.5, 0.2);

/// L'attente : la page, vide, à la hauteur de la scène.
pub fn placeholder(geometry: &Geometry) -> Div {
    div().w_full().h(px(geometry.scene_height))
}

/// Le sol de la scène, là où son image n'est pas (ou pas encore). En sombre, c'est déjà la couleur de la page.
pub fn ground(geometry: &Geometry) -> Div {
    div()
        .absolute()
        .top_0()
        .left(px(-geometry.bleed))
        .right(px(-geometry.bleed_right))
        .h_full()
        .bg(theme::palette().surface_0)
}

/// L'échec : la requête du titre n'a rien rendu — le DIRE par la règle commune (`PageProblem`) : un
/// titre retiré dit « Ce titre n'est plus dans la bibliothèque », un serveur muet le sien.
pub fn failed(geometry: &Geometry, refused: &Refused, window: &mut Window, cx: &mut Context<MediaPage>) -> Div {
    let model = page_problem_of_refusal(
        &refused.code,
        ProblemAvailability {
            can_go_back: Some(true),
            ..ProblemAvailability::default()
        },
        tentacle_gpui_kit::session::direct(cx),
    );
    let page = cx.entity().downgrade();
    let body = page_problem("detail.problem", &model, window, cx, move |key, _, cx| match key {
        ProblemActionKey::Retry => {
            page.update(cx, |page, cx| page.reload(cx)).ok();
        }
        ProblemActionKey::SignIn => route::navigate("/login", cx),
        _ => {
            if !route::back(cx) {
                route::replace("/", cx);
            }
        }
    });
    div().relative().w_full().min_h(px(geometry.scene_height)).child(body)
}

/// L'image de la scène, et ses voiles. Rien quand le
/// titre n'a ni décor ni affiche (les lumières du fond la remplacent).
fn picture(
    view: &FicheView,
    (stage_art, geometry): (&StageArt, &Geometry),
    text: &TextHeight,
    carried: bool,
) -> Option<(Div, Div)> {
    let layer = || {
        div()
            .absolute()
            .top_0()
            .right(px(-geometry.bleed_right))
            .h_full()
            .overflow_hidden()
    };
    if let Some((image, url)) = stage_art.backdrop.image().zip(view.backdrop_url.clone()) {
        let (focus_x, focus_y) = BACKDROP_FOCUS;
        let fit = Fit::Cover { focus_x, focus_y };
        let wide = || layer().left(px(-geometry.bleed));
        return Some((
            wide()
                .child(art::told(image.clone(), BACKDROP_FOCUS, 1.0))
                .when(!carried, |place| {
                    place.child(art::painted(image.clone(), url, fit, Corners::default()))
                }),
            wide().child(scene_veil::scene(text.clone())),
        ));
    }
    let (image, url) = stage_art.poster.image().zip(view.poster_url.clone())?;
    let (focus_x, focus_y) = POSTER_FOCUS;
    let fit = Fit::Cover { focus_x, focus_y };
    let (width, over) = (geometry.poster_width(), (POSTER_ZOOM - 1.0) / 2.0);
    let told = art::told(image.clone(), POSTER_FOCUS, POSTER_ZOOM);
    let image = layer().w(px(width)).child(told).when(!carried, |place| {
        place.child(
            // L'affiche déborde de sa boîte d'un huitième de chaque côté : ses marges n'y sont plus.
            div()
                .absolute()
                .left(px(-width * over))
                .right(px(-width * over))
                .top(px(-geometry.scene_height * over))
                .bottom(px(-geometry.scene_height * over))
                .child(art::painted(image.clone(), url, fit, Corners::default())),
        )
    });
    Some((image, layer().w(px(width)).child(scene_veil::poster(text.clone()))))
}

/// La scène, puis les sections.
pub fn scene(
    page: &MediaPage,
    view: &FicheView,
    (stage_art, geometry): (&StageArt, &Geometry),
    cascade: Cascade,
    window: &mut Window,
    cx: &mut Context<MediaPage>,
) -> Div {
    let arts = (stage_art, geometry);
    // Sombre dans les deux schémas dès qu'une image l'habite : en clair, elle garde sa vivacité, et la scène
    // passe à la page par son rivage (`shore`). Sans image, la scène est la page elle-même.
    let dark = stage_art.any() || stage_art.coming();
    let stage = if dark {
        scoped(Scope::Dark, || stage(page, view, arts, cascade, window, cx)).into_any_element()
    } else {
        stage(page, view, arts, cascade, window, cx).into_any_element()
    };
    div()
        .relative()
        .w_full()
        .child(stage)
        .children(
            dark.then(|| shore::across(window))
                .flatten()
                .map(|shore| aside::behind(shore, cx)),
        )
        .when(page.sections_ready, |scene| {
            scene.child(sections::sections(page, view, geometry, window, cx))
        })
}

/// La scène elle-même, aux couleurs du lieu où on la construit.
fn stage(
    page: &MediaPage,
    view: &FicheView,
    (stage_art, geometry): (&StageArt, &Geometry),
    cascade: Cascade,
    window: &mut Window,
    cx: &mut Context<MediaPage>,
) -> Div {
    let mut lines = Lines {
        cascade,
        next: 0,
        known: page.known.shown(),
    };
    let wide = stage_art.backdrop.image().is_some();
    let room = geometry.content().min(if wide { 1000.0 } else { 900.0 });
    let column = div()
        .relative()
        .w_full()
        .flex()
        .flex_col()
        .items_start()
        .children(title::kicker(view, page.rows.collection.count(), &mut lines))
        .child({
            // Le logo déjà montré avec le titre de la carte : la même image, à une autre taille.
            let shown = page.card_logo().filter(|_| page.known.shown());
            let logo = shown.or(title::own_logo(view));
            let written = lines.title(title::title(&view.name, logo, room, window));
            depth::ahead(super::known::joining(&page.known, written), cx)
        })
        .child(
            // Ce qui se LIT, sous le titre : le voile du bas monte jusque-là.
            div()
                .relative()
                .w_full()
                .flex()
                .flex_col()
                .items_start()
                .child(scene_veil::measure(&page.text_height))
                .children(title::original_title(view, &mut lines))
                .children(title::series_link(view, &mut lines))
                .children(facts::meta(page, view, &mut lines, cx))
                .children(overview::overview(page, view, geometry, &mut lines, cx))
                .children(actions::actions(page, view, &mut lines, cx))
                .children(super::versions::picker(page, view, cx))
                // Sue une seconde après le reste, elle tient dans la marge du bas : le titre ne remonte pas.
                .children(super::trailer_hint::line(page, view, cx).map(|hint| {
                    let line = div().absolute().top_0().left_0().right_0().child(hint);
                    div().relative().w_full().h(px(0.0)).child(line)
                })),
        );
    // Le voyage qui l'amène peint l'image lui-même, coins ronds compris, jusqu'à ce que la page soit posée.
    let carried = arrival::sailing() && !page.gate.revealed(cx);
    let (image, veils) = picture(view, (stage_art, geometry), &page.text_height, carried).unzip();
    if carried {
        page.image.posed();
    }
    let (opacity, fading) = page.image.opacity(image.is_some() || !stage_art.coming());
    if fading {
        window.request_animation_frame();
    }
    let image = image.map(|image| image.opacity(opacity));
    // Sous une affiche, qui ne couvre que la droite, et sous l'image qui se fond.
    let ground = ((image.is_some() || stage_art.coming()) && !carried).then(|| ground(geometry));
    div()
        .relative()
        .w_full()
        .min_h(px(geometry.scene_height))
        .children(bench::probe("detail.scene"))
        .flex()
        .flex_col()
        .justify_end()
        .pt(px(120.0))
        .pb(px(34.0))
        .pl(px(PAD_LEFT))
        .pr(px(PAD_RIGHT))
        // La colonne s'ouvre : la page glisse, l'image qui passe dessous reste où elle est.
        .children(ground.map(|ground| aside::behind(ground, cx)))
        .children(image.map(|image| {
            // Au défilement, l'image traîne derrière sa scène, sans en sortir.
            let scene = div().absolute().inset_0().overflow_y_hidden();
            aside::behind(scene.child(depth::far(image, cx)), cx)
        }))
        .children(veils.map(|veils| aside::behind(veils, cx)))
        .child(column)
}

/// Le rang d'une ligne dans la cascade : chaque ligne posée prend le suivant.
pub struct Lines {
    cascade: Cascade,
    next: usize,
    /// Le titre est déjà à l'écran (`known.rs`).
    known: bool,
}

impl Lines {
    /// Le titre : il entre comme les autres lignes, sauf si on le voyait déjà.
    pub fn title(&mut self, element: impl IntoElement + 'static) -> AnyElement {
        if !self.known {
            return self.rise("detail-name", element);
        }
        self.next += 1;
        element.into_any_element()
    }

    /// `fadeUp` : la ligne suivante de la cascade.
    pub fn rise(&mut self, id: &'static str, element: impl IntoElement + 'static) -> AnyElement {
        let index = self.next;
        self.next += 1;
        self.cascade.rise(id, index, element)
    }
}
