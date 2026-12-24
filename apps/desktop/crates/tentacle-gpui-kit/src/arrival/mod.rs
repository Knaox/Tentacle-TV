//! L'ARRIVÉE d'une page — ce que la page de DÉPART sait déjà, remis à la page d'arrivée et à la coquille pour que le
//! mouvement parte dans l'image du clic (la règle de l'instantané, D-7) :
//!
//! - **l'origine** : d'où part l'ouverture d'une fiche — le cadre de la CARTE cliquée, tel qu'on le voit (ouverte ou
//!   non) —, posée dans le geste, JUSTE AVANT `route::navigate`. La coquille en fait un voyage (`shell/voyage`) : la
//!   carte grandit jusqu'à devenir la page, et la page se repliera dans cette carte au retour ;
//! - **la source** (`source`) : une tuile qui n'est pas une carte du kit dit seulement où est son image ;
//! - **l'image de la scène** (`show_picture`) : une page à grande image dit où elle est peinte ; c'est jusqu'à elle que
//!   la carte grandit, et c'est elle qui devient l'écran d'attente du film ;
//! - **la remise** (`hand_over` / `received`) : une valeur que la carte porte déjà (son modèle :
//!   titre, affiche, décor) pour que la page d'arrivée la montre AVANT que le moteur ne réponde ;
//! - **la préparation** (`set_detail_prefetch` / `prefetch_detail`) : la fiche se DÉCLARE (dans son
//!   `init`), la carte DEMANDE au survol tenu (`DETAIL_PREFETCH_HOLD`, une fois par survol) — la vue de
//!   la fiche est en route avant le clic, sans que la carte dépende de la fiche.
//!
//! Une origine est périmée après 1 200 ms (au-delà, c'est un retour arrière ou un lien direct), une remise après 5 s.
//!
//! ```ignore
//! // La carte, dans son geste :
//! arrival::depart(cx, Origin::of(&item.id, seen).resting(rest));
//! arrival::hand_over(cx, &item.id, item.clone());            // un `CardModel`
//! route::navigate(format!("/media/{}", item.id), cx);
//! // La page d'arrivée, à la peinture de sa grande image :
//! arrival::show_picture(Picture { image, bounds, whole, scene: bounds, ground, film: false });
//! let known: Option<CardModel> = arrival::received(cx, &id);  // de quoi se montrer tout de suite
//! ```
mod apart;
mod source;
mod strip;

pub use apart::{film_apart, set_film_apart};
pub use source::{next_frame, source, take_source};
pub use strip::{Strip, set_strip_flies, show_strip, strip, strip_flies, take_strip};

use std::any::{Any, TypeId};
use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::rc::Rc;
use std::sync::Arc;
use std::time::{Duration, Instant};

use gpui::{App, Bounds, Global, Pixels, RenderImage, Rgba};

use crate::{page, theme};

/// Au-delà, l'origine est périmée (`MAX_AGE_MS` du web).
pub const ORIGIN_MAX_AGE: Duration = Duration::from_millis(1200);
/// Au-delà, une remise est oubliée.
pub const HAND_OVER_MAX_AGE: Duration = Duration::from_secs(5);
/// Les remises gardées au plus (les plus anciennes partent).
const HAND_OVER_MAX: usize = 16;

/// D'où part l'ouverture d'une fiche.
#[derive(Clone, Debug)]
pub struct Origin {
    pub item_id: String,
    /// Le cadre de la carte cliquée TELLE QU'ON LA VOIT (ouverte ou non), sans sa légende, repère de la fenêtre.
    pub bounds: Bounds<Pixels>,
    /// Le même au repos : où la page se repliera, tant que la carte retrouvée n'a pas dit sa place.
    pub rest: Bounds<Pixels>,
    /// Ses coins.
    pub radius: Pixels,
    pub at: Instant,
}

impl Origin {
    pub fn of(item_id: impl Into<String>, bounds: Bounds<Pixels>) -> Self {
        Self {
            item_id: item_id.into(),
            bounds,
            rest: bounds,
            radius: theme::RADIUS_LG,
            at: Instant::now(),
        }
    }

    pub fn rounded(mut self, radius: Pixels) -> Self {
        self.radius = radius;
        self
    }

    pub fn resting(mut self, rest: Bounds<Pixels>) -> Self {
        self.rest = rest;
        self
    }
}

/// La grande image d'une page, là où elle est peinte (repère de la fenêtre, défilement compris).
#[derive(Clone)]
pub struct Picture {
    pub image: Arc<RenderImage>,
    /// La boîte où elle se voit.
    pub bounds: Bounds<Pixels>,
    /// L'image ENTIÈRE, avant que la boîte ne la coupe.
    pub whole: Bounds<Pixels>,
    /// La scène où elle est : la même boîte, ou plus large quand l'image n'en tient qu'un côté (une affiche).
    pub scene: Bounds<Pixels>,
    /// La couleur sous elle : celle de sa page.
    pub ground: Rgba,
    /// L'image d'un film : entière dans la fenêtre, entre ses bandes noires. Elle n'est à personne d'autre.
    pub film: bool,
}

thread_local! {
    /// Le défilement de la page (`scrolled`).
    static SCROLLED: Cell<Pixels> = const { Cell::new(Pixels::ZERO) };
    /// Celle de la page affichée, avec le défilement où elle a été dite.
    static PICTURE: RefCell<Option<(Picture, Pixels)>> = const { RefCell::new(None) };
    /// Le titre de la dernière fiche, et l'adresse de sa grande image.
    static ADDRESS: RefCell<Option<(String, String)>> = const { RefCell::new(None) };
    /// Celle d'où le film s'est ouvert.
    static LEFT: RefCell<Option<Picture>> = const { RefCell::new(None) };
    static SAILING: Cell<bool> = const { Cell::new(false) };
}

/// La racine, à chaque rendu : le défilement de la page. Une page qui défile se REJOUE décalée (`carry`), sans redire où
/// sont ses images : leur place se corrige de ce qui a défilé depuis.
pub fn scrolled(top: Pixels) {
    SCROLLED.set(top);
}

/// Une place dite au défilement `told`, telle qu'elle est maintenant.
fn moved(bounds: Bounds<Pixels>, told: Pixels) -> Bounds<Pixels> {
    let by = gpui::point(Pixels::ZERO, told - SCROLLED.get());
    Bounds::new(bounds.origin + by, bounds.size)
}

fn picture_now((picture, told): (Picture, Pixels)) -> Picture {
    // Au défilement, elle traîne derrière sa page (`motion::depth`) ; un film, lui, tient la fenêtre.
    let lag = if picture.film {
        Pixels::ZERO
    } else {
        crate::motion::depth::lag()
    };
    let late = |bounds: Bounds<Pixels>| Bounds::new(bounds.origin + gpui::point(Pixels::ZERO, lag), bounds.size);
    Picture {
        bounds: late(moved(picture.bounds, told)),
        whole: late(moved(picture.whole, told)),
        scene: moved(picture.scene, told),
        ..picture
    }
}

/// La page affichée peint sa grande image ici (à chaque peinture ; une page quittée ne parle plus).
pub fn show_picture(picture: Picture) {
    if page::speaks() {
        PICTURE.set(Some((picture, SCROLLED.get())));
    }
}

/// La fiche de ce titre dit l'adresse de sa grande image, dès qu'elle la demande : prête ou non, son lecteur attend la
/// MÊME, au lieu d'en télécharger une autre.
pub fn show_address(item_id: &str, url: &str) {
    ADDRESS.with_borrow_mut(|told| {
        let same = |(id, at): &(String, String)| id == item_id && at == url;
        if !told.as_ref().is_some_and(same) {
            *told = Some((item_id.to_owned(), url.to_owned()));
        }
    });
}

/// L'adresse que la fiche de ce titre a dite, si c'est la dernière ouverte.
pub fn address_of(item_id: &str) -> Option<String> {
    ADDRESS.with_borrow(|told| Some(told.as_ref().filter(|(id, _)| id == item_id)?.1.clone()))
}

/// La grande image de la page affichée.
pub fn picture() -> Option<Picture> {
    PICTURE.with_borrow(Clone::clone).map(picture_now)
}

/// La coquille, à chaque navigation : celle de la page quittée ; la page qui naît dira la sienne.
pub fn take_picture() -> Option<Picture> {
    PICTURE.take().map(picture_now)
}

#[derive(Default)]
struct ArrivalStore {
    origin: Option<Origin>,
    handed: HashMap<(TypeId, String), (Rc<dyn Any>, Instant)>,
}

impl Global for ArrivalStore {}

/// Pose l'origine de la prochaine ouverture : dans le geste, avant la navigation.
pub fn depart(cx: &mut App, origin: Origin) {
    let stands = origin.bounds.size.width > Pixels::ZERO && origin.bounds.size.height > Pixels::ZERO;
    cx.default_global::<ArrivalStore>().origin = stands.then_some(origin);
}

/// Reprend l'origine posée pour ce titre, UNE fois ; `None` : aucune, une autre, ou trop ancienne.
pub fn take_origin(cx: &mut App, item_id: &str) -> Option<Origin> {
    let origin = cx.default_global::<ArrivalStore>().origin.take()?;
    (origin.item_id == item_id && origin.at.elapsed() <= ORIGIN_MAX_AGE).then_some(origin)
}

/// La coquille, avant d'ouvrir le film : l'image d'où il s'ouvre, s'il s'ouvre d'une image.
pub fn set_left_picture(picture: Option<Picture>) {
    LEFT.set(picture);
}

/// L'image d'où le film s'ouvre : son attente la montre tout de suite, la même au même endroit. Reprise UNE fois.
pub fn take_left_picture() -> Option<Picture> {
    LEFT.take()
}

/// La coquille, avant de construire la page d'arrivée : un voyage l'amène.
pub fn set_sailing(sailing: bool) {
    SAILING.set(sailing);
}

/// Un voyage amène-t-il la page qui se construit ? Elle rend alors son état FINAL d'emblée : c'est lui, son entrée.
pub fn sailing() -> bool {
    SAILING.get()
}

/// Remet une valeur que la page de départ sait déjà (le modèle de la carte), sous une clé (son
/// identifiant) : la page d'arrivée la lit à sa construction (`received`).
pub fn hand_over<T: 'static>(cx: &mut App, key: &str, value: T) {
    let store = cx.default_global::<ArrivalStore>();
    store.handed.retain(|_, (_, at)| at.elapsed() <= HAND_OVER_MAX_AGE);
    if store.handed.len() >= HAND_OVER_MAX
        && let Some(oldest) = store
            .handed
            .iter()
            .min_by_key(|(_, (_, at))| *at)
            .map(|(key, _)| key.clone())
    {
        store.handed.remove(&oldest);
    }
    store
        .handed
        .insert((TypeId::of::<T>(), key.to_owned()), (Rc::new(value), Instant::now()));
}

/// Ce qu'une page de départ a remis sous cette clé, à ce type (lecture non destructive).
pub fn received<T: Clone + 'static>(cx: &App, key: &str) -> Option<T> {
    let (value, at) = cx
        .try_global::<ArrivalStore>()?
        .handed
        .get(&(TypeId::of::<T>(), key.to_owned()))?;
    (at.elapsed() <= HAND_OVER_MAX_AGE)
        .then(|| value.downcast_ref::<T>().cloned())
        .flatten()
}

/// Le survol TENU d'une carte avant de préparer sa fiche (relevé par `fiche` sur CEF : ~150 ms).
pub const DETAIL_PREFETCH_HOLD: std::time::Duration = std::time::Duration::from_millis(150);

/// Ce que la fiche a déclaré pour se préparer (sa vue demandée au moteur, mise en cache).
struct DetailPrefetch(fn(&mut App, &str));

impl Global for DetailPrefetch {}

/// La fiche se déclare (dans son `init`) : `arrival::set_detail_prefetch(cx, prefetch)`.
pub fn set_detail_prefetch(cx: &mut App, prefetch: fn(&mut App, &str)) {
    cx.set_global(DetailPrefetch(prefetch));
}

/// La carte, au survol tenu : préparer la fiche de ce titre (rien si aucune fiche ne s'est déclarée).
pub fn prefetch_detail(cx: &mut App, item_id: &str) {
    if let Some(prefetch) = cx.try_global::<DetailPrefetch>().map(|declared| declared.0) {
        prefetch(cx, item_id);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui::{point, px, size};

    #[gpui::test]
    fn l_origine_et_la_remise(cx: &mut gpui::TestAppContext) {
        cx.update(|cx| {
            let frame = Bounds::new(point(px(10.0), px(20.0)), size(px(180.0), px(270.0)));
            depart(cx, Origin::of("a", frame));
            assert!(take_origin(cx, "b").is_none(), "un autre titre");
            depart(cx, Origin::of("a", frame));
            assert_eq!(take_origin(cx, "a").map(|origin| origin.rest), Some(frame));
            assert!(take_origin(cx, "a").is_none(), "une seule fois");
            depart(cx, Origin::of("c", Bounds::default()));
            assert!(
                take_origin(cx, "c").is_none(),
                "une carte sans place ne mène nulle part"
            );
            hand_over(cx, "a", String::from("Titre"));
            assert_eq!(received::<String>(cx, "a").as_deref(), Some("Titre"));
            show_address("a", "http://a.jpg");
            assert_eq!(address_of("a").as_deref(), Some("http://a.jpg"));
            assert_eq!(address_of("b"), None, "l'image d'un autre titre");
            assert_eq!(received::<u32>(cx, "a"), None, "un autre type");
        });
    }
}
