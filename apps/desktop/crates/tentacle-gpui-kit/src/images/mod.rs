//! Les IMAGES : chargement, décodage plafonné à la taille affichée, cache BORNÉ et éviction,
//! fondu d'apparition. C'est ICI que se décide la RAM des images — le premier poste de mémoire
//! d'une page d'affiches. Repris du prototype du 12/11 (mesuré face à CEF).
//!
//! - L'ADRESSE vient du MOTEUR (`CardModel::poster_url`, `banner_url`…) : jamais une adresse
//!   construite dans un écran. C'est la SEULE chose que l'interface charge elle-même, par le
//!   `reqwest` du moteur (mêmes certificats acceptés).
//! - La boîte : `ImageBox::new(id, url).display_size(size)`, qui remplit son parent (squelette,
//!   chargement à l'approche, fondu, décodage plafonné).

// API offerte aux autres axes (accueil, biblio, mesures) : tout n'y sert pas encore.
#![allow(dead_code, unused_imports)]

mod animated;
pub use animated::{AnimatedStatus, animated};
mod animated_sample;
pub use animated_sample::sample_gif;
mod approach;
mod blur;
mod boxed;
mod bytes;
pub(crate) use bytes::bytes;
mod cap;
mod decodes;
mod diagnose;
mod encoded;
mod eviction;
mod first_screen;
pub use first_screen::read_ahead;
mod fit;
mod gates;
mod glide;
mod image_box;
mod loader;
mod local;
pub use local::file_url;
mod owners;
mod paint_layer;
mod pins;
mod pipeline;
mod pixels;
mod raw;
mod scope;
mod slots;
mod spill;
mod start;
mod svg;
mod trace;
mod types;

pub use boxed::{ImageBox, Placeholder};
pub use image_box::image_id;
pub use pipeline::{ImagePipeline, ImageStats, ImageStatus};
pub use pixels::pixels;
pub(crate) use pixels::{pixels_aside, sheet_aside};
pub use raw::render_image_from_bgra;
pub use scope::image_scope;

use gpui::{App, AppContext, Entity, Global, Window};

struct ImagesGlobal {
    pipeline: Entity<ImagePipeline>,
}

impl Global for ImagesGlobal {}

fn budget_from_env(name: &str, default_mb: usize) -> usize {
    std::env::var(name)
        .ok()
        .and_then(|value| value.parse::<usize>().ok())
        .unwrap_or(default_mb)
        * 1024
        * 1024
}

/// Le dossier du cache DISQUE des images décodées (`spill.rs`), sous le dossier de données : posé
/// par la coquille au lancement. Sans lui, une image évincée se redécode de ses octets.
pub fn set_disk_cache(dir: std::path::PathBuf) {
    spill::set_dir(dir);
}

/// Le cache des images, à créer avant la fenêtre.
pub fn install(cx: &mut App) {
    // Les images qui ne servent plus : 8 Mo de pixels au plus (32 avant I-7) — au-delà, elles
    // quittent la mémoire et la carte graphique, et reviennent du disque (`spill.rs`).
    let unused = budget_from_env("TENTACLE_IMAGE_CACHE_MB", 8);
    // Les octets ENCODÉS (un retour à une autre taille, sans réseau) : 8 Mo (32 avant I-7) — le
    // retour à la même taille vient du disque, déjà décodé.
    let encoded = budget_from_env("TENTACLE_IMAGE_ENCODED_MB", 8);
    let pipeline = cx.new(|cx| ImagePipeline::new(unused, encoded, cx));
    // Au repos, rien ne redessine : un minuteur oublie les images qui ne
    // servent plus depuis 30 s.
    let weak = pipeline.downgrade();
    cx.spawn(async move |cx| {
        loop {
            cx.background_executor().timer(std::time::Duration::from_secs(5)).await;
            // L'accueil au repos, en haut de page : ce que le prochain lancement montrera d'abord.
            let home = cx.update(|cx| {
                crate::route::current(cx).path == "/"
                    && crate::page::scroll_top(cx) <= gpui::px(1.0)
                    && !crate::page::transition_in_progress(cx)
            });
            let purged = weak.update(cx, |pipeline, cx| {
                pipeline.purge_stale(cx);
                pipeline.note_first_screen(home);
            });
            if purged.is_err() {
                break;
            }
        }
    })
    .detach();
    cx.set_global(ImagesGlobal { pipeline });
}

/// L'entité du cache (à poser par `image_cache(…)` à la racine).
pub fn pipeline(cx: &App) -> Entity<ImagePipeline> {
    cx.global::<ImagesGlobal>().pipeline.clone()
}

/// L'image de cette adresse, décodée pour cette taille d'affichage (`cover`, ou `contain`), est-elle
/// PRÊTE — ou a-t-elle échoué (alors on n'attend plus) ? `None` : pas encore demandée, ou en
/// chargement. Pour un fondu qui attend son image (`useLoadedSlide` de CEF : la bannière).
pub fn decoded(
    url: &str,
    display: gpui::Size<gpui::Pixels>,
    contain: bool,
    window: &gpui::Window,
    cx: &App,
) -> Option<bool> {
    ready(
        &fit::cache_uri(url, display, window.scale_factor(), contain, None, None),
        cx,
    )
}

/// `decoded` pour une image FLOUTÉE ou SATURÉE au décodage (`ImageBox::blur`, `::saturate` : une entrée
/// de cache à part) — le halo de la bannière, attendu comme son fond (G-5).
pub fn decoded_filtered(
    url: &str,
    display: gpui::Size<gpui::Pixels>,
    blur: Option<gpui::Pixels>,
    saturate: Option<f32>,
    window: &gpui::Window,
    cx: &App,
) -> Option<bool> {
    ready(
        &fit::cache_uri(url, display, window.scale_factor(), false, blur, saturate),
        cx,
    )
}

/// Garde EN SERVICE l'image de cette adresse, décodée pour cette taille d'affichage : chargée tout de
/// suite (après les images à l'écran), jamais évincée tant qu'un rendu la redemande — à rappeler à
/// chaque rendu. Ses octets de pixels quand elle est prête. Pour ce qui doit paraître SANS attente
/// au survol : les planches de vignettes du titre lu (H-24).
pub fn keep(
    url: &str,
    display: gpui::Size<gpui::Pixels>,
    contain: bool,
    window: &mut Window,
    cx: &mut App,
) -> Option<usize> {
    let uri = fit::cache_uri(url, display, window.scale_factor(), contain, None, None);
    let pipeline = pipeline(cx);
    let image = pipeline.update(cx, |pipeline, cx| pipeline.fetch_in_view(uri, false, window, cx));
    image.and_then(Result::ok).map(|image| types::bytes_of(&image))
}

/// L'image elle-même, décodée pour cette taille d'affichage, si elle est prête (demandée sinon, et tenue en service) :
/// pour un grand mouvement qui la peint lui-même (`Window::paint_image`), à une place qui change à chaque image.
pub fn picture(
    url: &str,
    display: gpui::Size<gpui::Pixels>,
    window: &mut Window,
    cx: &mut App,
) -> Option<std::sync::Arc<gpui::RenderImage>> {
    let uri = fit::cache_uri(url, display, window.scale_factor(), false, None, None);
    let pipeline = pipeline(cx);
    pipeline
        .update(cx, |pipeline, cx| pipeline.fetch_in_view(uri, true, window, cx))
        .and_then(Result::ok)
}

/// `picture`, floutée au décodage : le fond d'une affiche posée devant elle-même.
pub fn soft_picture(
    url: &str,
    display: gpui::Size<gpui::Pixels>,
    blur: gpui::Pixels,
    window: &mut Window,
    cx: &mut App,
) -> Option<std::sync::Arc<gpui::RenderImage>> {
    let uri = fit::cache_uri(url, display, window.scale_factor(), false, Some(blur), None);
    let pipeline = pipeline(cx);
    pipeline
        .update(cx, |pipeline, cx| pipeline.fetch_in_view(uri, true, window, cx))
        .and_then(Result::ok)
}

/// À la place d'une boîte qui ne se dessine plus : son image reste en service si elle l'était, sans être
/// demandée, et se relâche à la même distance de l'écran (`approach.rs`). À poser au coin de la boîte. `tile` : la
/// case d'une planche (`ImageBox::tile`). `cover`, comme une carte.
pub(crate) fn hold(url: String, display: gpui::Size<gpui::Pixels>, tile: Option<[u32; 4]>) -> impl gpui::IntoElement {
    use gpui::Styled as _;
    gpui::canvas(
        move |bounds, window, cx| {
            if !approach::approaching(bounds, window.content_mask().bounds, window.viewport_size(), true) {
                return;
            }
            let uri = fit::cache_uri(&url, display, window.scale_factor(), false, None, None);
            let uri = fit::with_tile(uri, tile);
            pipeline(cx).update(cx, |pipeline, _| pipeline.hold(types::key_of(&uri)));
        },
        |_, _, _, _| {},
    )
    .absolute()
    .top_0()
    .left_0()
    .w(display.width)
    .h(display.height)
}

/// Relève les images demandées d'ici à `end_demands` (ces relevés s'emboîtent) : `carry`.
pub(crate) fn begin_demands(cx: &mut App) {
    pipeline(cx).update(cx, |pipeline, _| pipeline.demands.push(Vec::new()));
}

pub(crate) fn end_demands(cx: &mut App) -> Vec<u64> {
    pipeline(cx).update(cx, |pipeline, _| {
        let demanded = pipeline.demands.pop().unwrap_or_default();
        if let Some(outer) = pipeline.demands.last_mut() {
            outer.extend_from_slice(&demanded);
        }
        demanded
    })
}

/// Tient ces images en service, comme si on les redemandait.
pub(crate) fn hold_all(keys: &[u64], cx: &mut App) {
    pipeline(cx).update(cx, |pipeline, _| {
        for key in keys {
            pipeline.hold(*key);
        }
    });
}

/// Prépare l'image ENTIÈRE de cette adresse, sans la montrer (le décor d'une fiche dont on survole la
/// carte) : téléchargée et décodée après celles de l'écran, gardée sur le disque.
pub fn warm(url: &str, cx: &mut App) {
    let pipeline = pipeline(cx);
    pipeline.update(cx, |pipeline, cx| pipeline.warm(url.to_owned(), cx));
}

/// `warm`, décodée pour cette taille d'affichage (`ImageBox::display_size`), à la densité de l'écran `scale` :
/// l'affiche d'une page qu'on vise.
pub fn warm_at(url: &str, display: gpui::Size<gpui::Pixels>, scale: f32, cx: &mut App) {
    let uri = fit::cache_uri(url, display, scale, false, None, None);
    let pipeline = pipeline(cx);
    pipeline.update(cx, |pipeline, cx| pipeline.warm(uri, cx));
}

/// Les octets seuls, d'avance, quand la taille affichée ne se sait qu'une fois la page posée (sa bannière).
pub fn fetch_ahead(url: String, cx: &App) {
    let loader = pipeline(cx).read(cx).loader.clone();
    let task = async move { loader.bytes_for(url, &slots::Ticket::new(false)).await.map(|_| ()) };
    cx.background_executor().spawn(task).detach();
}

fn ready(uri: &str, cx: &App) -> Option<bool> {
    match status(uri, cx) {
        ImageStatus::Ready { .. } => Some(true),
        ImageStatus::Failed => Some(false),
        ImageStatus::Unknown | ImageStatus::Loading => None,
    }
}

pub fn status(uri: &str, cx: &App) -> ImageStatus {
    cx.global::<ImagesGlobal>().pipeline.read(cx).status(uri)
}

/// Compteurs du cache (banc de mesure).
pub fn stats(cx: &App) -> ImageStats {
    cx.global::<ImagesGlobal>().pipeline.read(cx).stats()
}

/// À appeler une fois par image dessinée, AVANT les pages (racine).
pub fn begin_frame(window: &mut Window, cx: &mut App) {
    let pipeline = pipeline(cx);
    pipeline.update(cx, |pipeline, cx| pipeline.begin_frame(window, cx));
}

/// Images en service qui chargent encore.
pub fn loading_in_service(cx: &App) -> usize {
    cx.global::<ImagesGlobal>().pipeline.read(cx).loading_in_service()
}

/// Les images À L'ÉCRAN de la page de cet hôte qui chargent encore (la transition de page n'attend
/// que celles-là — jamais celles de la page quittée, ni celles chargées à l'approche).
pub fn loading_on_screen(owner: u64, cx: &App) -> usize {
    cx.global::<ImagesGlobal>().pipeline.read(cx).loading_on_screen(owner)
}

/// Une image à l'écran de cet hôte reste à DEMANDER (sa boîte vient seulement de se mesurer).
pub fn about_to_ask(owner: u64, cx: &App) -> bool {
    cx.global::<ImagesGlobal>().pipeline.read(cx).about_to_ask(owner)
}

/// Mène à leur terme les fondus en cours (page révélée par la transition).
pub fn settle_fades(cx: &mut App) {
    let pipeline = pipeline(cx);
    pipeline.update(cx, |pipeline, _| pipeline.settle_fades());
}

/// Un hôte de page commence son rendu : les images demandées ensuite sont
/// les siennes (`shell::PageHost`).
pub fn enter_owner(owner: u64, cx: &mut App) {
    let pipeline = pipeline(cx);
    pipeline.update(cx, |pipeline, _| pipeline.enter_owner(owner));
}

/// On quitte la page de cet hôte (elle est encore à l'écran, le temps que la suivante arrive).
pub fn step_back(owner: u64, cx: &mut App) {
    let pipeline = pipeline(cx);
    pipeline.update(cx, |pipeline, _| pipeline.step_back(owner));
}

/// L'hôte d'une page quittée est parti : ses images ne servent plus.
pub fn forget_owner(owner: u64, cx: &mut App) {
    let pipeline = pipeline(cx);
    pipeline.update(cx, |pipeline, _| pipeline.forget_owner(owner));
}

/// Un CALQUE d'images à lui (la barre du haut, vue en cache, I-6) : à poser en PREMIER enfant de sa
/// racine, avec `enter_owner(owner)` au début de son rendu — ses images restent en service tant que
/// son DERNIER rendu les a demandées, comme celles d'une page en cache.
pub fn claim(owner: u64) -> impl gpui::IntoElement {
    use gpui::Styled as _;
    gpui::canvas(move |_, _, cx| enter_owner(owner, cx), |_, _, _, _| {})
        .absolute()
        .size_0()
}

/// À poser APRÈS un calque (page, barre) : les demandes des calques suivants ne lui sont plus comptées
/// (I-6 : la photo de la barre était comptée à la page, et rendue par son éviction).
pub fn release() -> impl gpui::IntoElement {
    use gpui::Styled as _;
    gpui::canvas(
        |_, _, cx| {
            let pipeline = pipeline(cx);
            pipeline.update(cx, |pipeline, _| pipeline.set_owner(0));
        },
        |_, _, _, _| {},
    )
    .absolute()
    .size_0()
}
