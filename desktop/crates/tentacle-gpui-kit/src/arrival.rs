//! L'ARRIVÉE d'une page — ce que la page de DÉPART sait déjà, remis à la page d'arrivée pour qu'elle
//! se montre dans l'image du clic (la règle de l'instantané, D-7) :
//!
//! - **l'origine** (`detailTransition.ts` du web) : d'où part l'ouverture d'une fiche — le cadre du
//!   VISUEL cliqué, son image et son rayon —, posée dans le geste de la carte JUSTE AVANT
//!   `route::navigate`, relue par la fiche à sa construction (le vol de l'affiche vers sa place) ;
//! - **la remise** (`hand_over` / `received`) : une valeur que la carte porte déjà (son modèle :
//!   titre, affiche, décor) pour que la page d'arrivée la montre AVANT que le moteur ne réponde.
//!
//! - **la préparation** (`set_detail_prefetch` / `prefetch_detail`) : la fiche se DÉCLARE (dans son
//!   `init`), la carte DEMANDE au survol tenu (`DETAIL_PREFETCH_HOLD`, une fois par survol) — la vue de
//!   la fiche est en route avant le clic, comme dans CEF, sans que la carte dépende de la fiche.
//!
//! Lectures NON destructives, bornées dans le temps (1 200 ms pour l'origine, comme le web : au-delà
//! c'est un retour arrière ou un lien direct ; 5 s pour une remise).
//!
//! ```ignore
//! // La carte, dans son geste :
//! arrival::capture_origin(cx, &item.id, visual_bounds, Some(poster_url.clone()), theme::RADIUS_LG);
//! arrival::hand_over(cx, &item.id, item.clone());            // un `CardModel`
//! route::navigate(format!("/media/{}", item.id), cx);
//! // La fiche, à sa construction :
//! let origin = arrival::origin(cx, &id);                      // le vol, s'il y en a un
//! let known: Option<CardModel> = arrival::received(cx, &id);  // de quoi se montrer tout de suite
//! ```
use std::any::{Any, TypeId};
use std::collections::HashMap;
use std::rc::Rc;
use std::time::{Duration, Instant};

use gpui::{App, Bounds, Global, Pixels};

/// Au-delà, l'origine est périmée (`MAX_AGE_MS` du web).
pub const ORIGIN_MAX_AGE: Duration = Duration::from_millis(1200);
/// Au-delà, une remise est oubliée.
pub const HAND_OVER_MAX_AGE: Duration = Duration::from_secs(5);
/// Les remises gardées au plus (les plus anciennes partent).
const HAND_OVER_MAX: usize = 16;

/// D'où part l'ouverture d'une fiche (`DetailOrigin` du web).
#[derive(Clone, Debug)]
pub struct Origin {
    pub item_id: String,
    /// Le cadre du VISUEL cliqué (pas la carte entière : son rapport de forme est tout ce qui
    /// compte), en coordonnées de la fenêtre.
    pub bounds: Bounds<Pixels>,
    /// L'image que la carte montrait — la première image du vol.
    pub image_url: Option<String>,
    /// Le rayon du visuel de départ, pour que le coin s'ouvre au lieu de sauter.
    pub radius: Pixels,
    pub stamp: Instant,
}

#[derive(Default)]
struct ArrivalStore {
    origin: Option<Origin>,
    handed: HashMap<(TypeId, String), (Rc<dyn Any>, Instant)>,
}

impl Global for ArrivalStore {}

/// Pose l'origine de la prochaine ouverture de fiche : dans le geste de la carte, avant la
/// navigation. Une carte SANS image n'a rien à faire voler : l'origine est oubliée.
pub fn capture_origin(cx: &mut App, item_id: &str, bounds: Bounds<Pixels>, image_url: Option<String>, radius: Pixels) {
    let usable = image_url.is_some() && bounds.size.width > Pixels::ZERO && bounds.size.height > Pixels::ZERO;
    cx.default_global::<ArrivalStore>().origin = usable.then(|| Origin {
        item_id: item_id.to_owned(),
        bounds,
        image_url,
        radius,
        stamp: Instant::now(),
    });
}

/// L'origine, si elle concerne bien ce titre et vient d'être posée (lecture non destructive).
pub fn origin(cx: &App, item_id: &str) -> Option<Origin> {
    let origin = cx.try_global::<ArrivalStore>()?.origin.as_ref()?;
    (origin.item_id == item_id && origin.stamp.elapsed() <= ORIGIN_MAX_AGE).then(|| origin.clone())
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
            capture_origin(cx, "a", frame, Some("affiche".into()), px(12.0));
            assert!(origin(cx, "a").is_some());
            assert!(origin(cx, "a").is_some(), "lecture non destructive");
            assert!(origin(cx, "b").is_none(), "un autre titre");
            capture_origin(cx, "c", frame, None, px(12.0));
            assert!(origin(cx, "c").is_none(), "sans image, rien ne vole");
            hand_over(cx, "a", String::from("Titre"));
            assert_eq!(received::<String>(cx, "a").as_deref(), Some("Titre"));
            assert_eq!(received::<u32>(cx, "a"), None, "un autre type");
        });
    }
}
