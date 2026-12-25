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
pub use by_hand::{picture, whole_picture};
mod animated_sample;
pub use animated_sample::sample_gif;
mod approach;
mod blur;
mod boxed;
mod by_hand;
mod bytes;
pub(crate) use bytes::bytes;
mod calls;
mod cap;
mod decodes;
mod diagnose;
mod encoded;
mod eviction;
mod fade;
mod first_screen;
pub use first_screen::read_ahead;
mod fit;
mod gates;
mod ghost;
pub use ghost::painted;
mod glide;
mod hosts;
mod image_box;
mod kept;
mod loader;
mod local;
pub use local::file_url;
mod owners;
mod paint_layer;
mod pins;
mod pipeline;
mod pixels;
mod raw;
mod resized;
mod scope;
mod slots;
mod spill;
mod start;
mod svg;
mod trace;
mod types;

pub use boxed::{ImageBox, Placeholder};
pub use hosts::{
    about_to_ask, claim, enter_owner, forget_owner, loading_in_service, loading_on_screen, release, settle_fades,
    step_back,
};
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
    // Celles que le serveur a envoyées, telles quelles, à côté (`kept.rs`).
    let free = crate::device::free_space().and_then(|free| u64::try_from(free).ok());
    kept::set_dir(dir.with_file_name("images-kept"), free);
    spill::set_dir(dir);
}

/// « Vider le cache » : les images gardées sur le disque partent, hors du fil de l'interface ; celles à l'écran restent.
pub fn clear_disk_cache() {
    let dirs = [kept::dir(), spill::dir()].into_iter().flatten();
    for dir in dirs {
        std::thread::spawn(move || spill::prune(dir, 0));
    }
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
    crate::runtime::frame_drawn();
    let pipeline = pipeline(cx);
    pipeline.update(cx, |pipeline, cx| pipeline.begin_frame(window, cx));
}
