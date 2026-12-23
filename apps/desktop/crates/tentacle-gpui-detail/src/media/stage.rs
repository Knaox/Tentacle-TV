//! LA SCÈNE de la fiche — `DetailStage.tsx`, `detailStageGeometry.ts` : le décor sur tout le premier
//! écran, ses voiles, le Retour et « Voir les images » dans les coins hauts, le bloc titre posé en
//! bas. Deux boîtes : la boîte IMAGE, hors flux, déborde sous la scène (le fondu vers la page se
//! fait sous la ligne de flottaison) ; la scène, dans le flux, fixe la hauteur et porte le contenu.
use std::sync::Arc;

use gpui::{AnyElement, Context, Corners, Div, IntoElement, RenderImage, Stateful, Window, div, prelude::*, px};
use tentacle_client::{FicheView, ProblemActionKey, ProblemAvailability, Refused, page_problem_of_refusal};
use tentacle_gpui_kit::components::page_problem;
use tentacle_gpui_kit::components::tip;
use tentacle_gpui_kit::theme;
use tentacle_gpui_kit::{Icon, bench, i18n, icon, route};

use super::arrival::Cascade;
use super::geometry::Geometry;
use super::{MediaPage, StageArt, actions, facts, overview, poster, sections, title};
use crate::paint::art::{self, Fit};
use crate::paint::scrim::{self, scrim};
use tentacle_gpui_kit::paint::glow;

/// La vue « image plein écran » (`DetailImageViewer`, `media/viewer.rs`).
pub const IMAGE_VIEWER: bool = true;
/// `DETAIL_STAGE_FOCUS` : `object-position: center 30%`.
const BACKDROP_FOCUS: (f32, f32) = (0.5, 0.3);
/// `--detail-stage-radius` : les coins du bas de la scène, en clair.
const LIGHT_RADIUS: f32 = 28.0;
/// La marge sous la scène en clair (`.detail-stage { margin-bottom: 20px }`).
const LIGHT_MARGIN: f32 = 20.0;

/// `DetailPlaceholder` : l'attente — le fond de la page (`quiet` : la fiche est connue, ses images
/// se décodent ; sinon le rond n'a pas encore lieu d'être sous une transition de page).
pub fn placeholder(geometry: &Geometry, _view: Option<&FicheView>) -> Div {
    let p = theme::palette();
    div().w_full().h(px(geometry.stage_min_height)).bg(p.surface_0)
}

/// L'échec : la requête du titre n'a rien rendu — le DIRE par la règle commune (`DetailPlaceholder` →
/// `PageProblem`, H-9 de `erreurs`) : un titre retiré dit « Ce titre n'est plus dans la
/// bibliothèque », un serveur muet le sien ; Retour (l'historique, sinon l'accueil), Réessayer.
pub fn failed(geometry: &Geometry, refused: &Refused, window: &mut Window, cx: &mut Context<MediaPage>) -> Div {
    let model = page_problem_of_refusal(
        &refused.code,
        ProblemAvailability {
            can_go_back: Some(true),
            ..ProblemAvailability::default()
        },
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
    div()
        .relative()
        .w_full()
        .min_h(px(geometry.stage_min_height))
        .child(body)
}

/// `.btn.btn-on-media` (`buttons.css`) : l'encre du contrôle posé sur une image, et son liseré.
pub fn on_media(id: &'static str, height: f32) -> Stateful<Div> {
    let p = theme::palette();
    div()
        .id(id)
        .relative()
        .children(bench::probe(id))
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .h(px(height))
        .rounded(theme::RADIUS_PILL)
        // `rgba(11, 11, 12, 0.58)` et `inset 0 0 0 1px rgba(255, 255, 255, 0.16)` (`.btn-on-media`).
        .bg(theme::hex_alpha(0x0B0B0C, 0.58))
        .border_1()
        .border_color(theme::hex_alpha(0xFFFFFF, 0.16))
        .text_color(p.on_media_primary)
        .font_weight(theme::WEIGHT_SEMIBOLD)
        .whitespace_nowrap()
        .cursor_pointer()
        .hover(|style| style.bg(theme::hex_alpha(0x0B0B0C, 0.74)))
        .active(move |style| {
            let pressed = height * theme::PRESS_SCALE;
            style.h(px(pressed)).my(px((height - pressed) / 2.0))
        })
}

/// Les coins hauts : le Retour du socle (`BackButton onMedia`) et « Voir les images ».
fn corners(geometry: &Geometry, open: Option<OpenImages>) -> Div {
    let p = theme::palette();
    let back = on_media("detail.back", 40.0)
        .gap(px(8.0))
        // `pl-3.5` (14) et 18 à droite, moins le liseré d'un point que GPUI compte dans la boîte.
        .pl(px(13.0))
        .pr(px(17.0))
        .text_size(px(14.0))
        .line_height(px(14.0))
        .child(icon(Icon::ArrowLeft, px(18.0), p.on_media_primary))
        .child(i18n::tr("common:back"))
        // La coquille porte le retour (« ← Films ») : celui de la fiche ne reste que sans historique.
        .when(tentacle_gpui_kit::comeback::button_shown(), |back| back.hidden())
        // Il revient d'où l'on vient ; ouverte par un lien (rien derrière), la fiche mène à l'accueil.
        .on_click(|_, _, cx| {
            if !route::back(cx) {
                route::replace("/", cx);
            }
        });
    let view_images = open.map(|open| {
        on_media("detail.images", 40.0)
            .w(px(40.0))
            .ml_auto() // toujours à droite, le Retour de la fiche fût-il tu
            .tooltip(tip(i18n::tr("media:detailViewImages")))
            .child(icon(Icon::CornersOut, px(20.0), p.on_media_primary))
            .on_click(move |event, window, cx| open(event, window, cx))
    });
    div()
        .absolute()
        .top_0()
        .left_0()
        .right_0()
        .flex()
        .items_center()
        .px(px(geometry.corner_inset))
        .pt(px(geometry.corner_inset))
        .child(back)
        .children(view_images)
}

/// Le geste qui ouvre la visionneuse sur la première image d'un genre.
pub type OpenImages = Box<dyn Fn(&gpui::ClickEvent, &mut gpui::Window, &mut gpui::App)>;

fn open_images(view: &FicheView, kind: &'static str, cx: &mut Context<MediaPage>) -> OpenImages {
    let view = view.clone();
    Box::new(cx.listener(move |page, _, window, cx| page.open_viewer(kind, &view, window, cx)))
}

/// La boîte image : le décor cadré, puis ses voiles.
fn image_box(
    view: &FicheView,
    stage_art: &StageArt,
    geometry: &Geometry,
    scrim_image: Option<Arc<RenderImage>>,
) -> Div {
    let radii = if geometry.light {
        Corners {
            bottom_left: px(LIGHT_RADIUS),
            bottom_right: px(LIGHT_RADIUS),
            ..Corners::default()
        }
    } else {
        Corners::default()
    };
    let backdrop = stage_art
        .backdrop
        .image()
        .zip(view.backdrop_url.clone())
        .map(|(image, url)| {
            art::painted(
                image.clone(),
                url,
                Fit::Cover {
                    focus_x: BACKDROP_FOCUS.0,
                    focus_y: BACKDROP_FOCUS.1,
                },
                radii,
            )
        });
    div()
        .absolute()
        .top_0()
        .left(px(-geometry.bleed))
        .right_0()
        .h(px(geometry.box_height))
        .overflow_hidden()
        // En clair la scène s'arrête NET : coins du bas arrondis, une ombre portée diffuse
        // (`.detail-stage-box` : `0 28px 56px -40px rgba(24, 18, 38, 0.55)`).
        .when(geometry.light, |stage_box| {
            stage_box.rounded_b(px(LIGHT_RADIUS)).shadow(vec![gpui::BoxShadow {
                color: theme::hex_alpha(0x181226, 0.55).into(),
                offset: gpui::point(px(0.0), px(28.0)),
                blur_radius: px(56.0),
                spread_radius: px(-40.0),
                inset: false,
            }])
        })
        // Sans décor : `#131315` (le repli de `DetailStageFallback`, son radial est dans les voiles).
        .when(backdrop.is_none(), |d| d.bg(theme::hex(0x131315)))
        .children(backdrop)
        .children(scrim_image.map(|image| scrim(image, scrim::CELL, radii)))
}

/// La scène entière, puis (à venir) les sections.
pub fn scene(
    page: &MediaPage,
    view: &FicheView,
    (stage_art, geometry): (&StageArt, &Geometry),
    (scrim_image, glow_image): (Option<Arc<RenderImage>>, Option<Arc<RenderImage>>),
    (cascade, poster_concealed): (Cascade, bool),
    window: &mut Window,
    cx: &mut Context<MediaPage>,
) -> Div {
    let mut lines = Lines { cascade, next: 1 };
    let column = div()
        .flex_1()
        .min_w_0()
        // `max-w-4xl`.
        .max_w(px(896.0))
        .flex()
        .flex_col()
        .items_start()
        .children(title::kicker(view, page.rows.collection.count(), &mut lines))
        .children(title::title(view, stage_art, geometry, &mut lines))
        .children(title::original_title(view, &mut lines))
        .children(title::series_link(view, &mut lines))
        .children(facts::scoreline(view, &mut lines))
        .children(facts::metadata(view, &mut lines))
        .children(facts::genres(view, !super::state::offline(cx), &mut lines))
        .children(overview::overview(page, view, geometry, &mut lines, cx))
        .children(actions::actions(page, view, &mut lines, cx))
        .children(super::versions::picker(page, view, cx));
    let content = div()
        .relative()
        .w_full()
        .flex()
        .items_end()
        .gap(px(geometry.gap))
        .px(px(geometry.padding_x))
        .pb(px(geometry.padding_bottom))
        // `pt-28`.
        .pt(px(112.0))
        .child(cascade.fade("detail-text-scrim", 0, title::text_scrim(geometry)))
        .children(poster::poster(
            view,
            stage_art,
            geometry,
            (cascade, poster_concealed),
            (IMAGE_VIEWER && !view.gallery.is_empty()).then(|| open_images(view, "poster", cx)),
        ))
        .child(column);
    let stage = div()
        .relative()
        .w_full()
        .min_h(px(geometry.stage_min_height))
        .flex()
        .flex_col()
        .justify_end()
        .when(geometry.light, |d| d.mb(px(LIGHT_MARGIN)))
        .child(image_box(view, stage_art, geometry, scrim_image))
        // La lueur de raccord : peinte AVANT le bloc titre, le texte n'en est jamais touché.
        .children(glow_image.map(|image| {
            div()
                .absolute()
                .top_0()
                .left(px(-geometry.bleed))
                .right_0()
                .h(px(geometry.glow_height()))
                .child(scrim(image, glow::CELL, Corners::default()))
        }))
        .child(content)
        // « Voir les images » : la visionneuse s'ouvre sur les décors (`galleryIndexOf(…, "backdrop")`).
        .child(corners(
            geometry,
            (IMAGE_VIEWER && !view.gallery.is_empty()).then(|| open_images(view, "backdrop", cx)),
        ));
    // Pas de fond : la coquille peint l'encre et le fond d'ambiance de la fiche (`.lg-detail`, transparent).
    div()
        .relative()
        .w_full()
        .child(stage)
        // Les sections passent AU-DESSUS de la boîte image, qui déborde sous la scène (`relative z-10`).
        .when(page.sections_ready, |scene| {
            scene.child(sections::sections(page, view, window, cx))
        })
}

/// Le rang d'une ligne dans la cascade : chaque ligne posée prend le suivant.
pub struct Lines {
    cascade: Cascade,
    next: usize,
}

impl Lines {
    /// `fadeUp` : la ligne suivante de la cascade.
    pub fn rise(&mut self, id: &'static str, element: impl IntoElement + 'static) -> AnyElement {
        let index = self.next;
        self.next += 1;
        self.cascade.rise(id, index, element)
    }
}
