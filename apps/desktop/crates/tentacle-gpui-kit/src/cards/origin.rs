//! L'ORIGINE de l'ouverture d'une fiche — `detailTransition.ts` (`captureDetailOrigin`) : au clic
//! d'une carte qui ouvre `/media/<id>`, le rectangle de son VISUEL (l'image seule, sans sa
//! légende), l'adresse de cette image et le titre sont posés ici AVANT la navigation. La fiche
//! les reprend pour s'ouvrir depuis cette place (le vol de l'affiche).
use std::time::{Duration, Instant};

use gpui::{App, Bounds, Global, Pixels};

/// Une origine ne vaut que pour la navigation qui la suit (`MAX_AGE_MS` du web).
const TTL: Duration = Duration::from_millis(1200);

/// D'où part l'ouverture d'une fiche.
#[derive(Clone, Debug)]
pub struct DetailOrigin {
    pub item_id: String,
    /// Le rectangle du visuel cliqué, en points, repère de la fenêtre.
    pub bounds: Bounds<Pixels>,
    /// L'adresse de l'image montrée (celle du moteur), si la carte en a une.
    pub image_url: Option<String>,
    pub at: Instant,
}

#[derive(Default)]
struct Pending(Option<DetailOrigin>);

impl Global for Pending {}

/// Pose l'origine (à appeler AVANT `route::navigate`).
pub fn set_detail_origin(cx: &mut App, item_id: impl Into<String>, bounds: Bounds<Pixels>, image_url: Option<String>) {
    cx.set_global(Pending(Some(DetailOrigin {
        item_id: item_id.into(),
        bounds,
        image_url,
        at: Instant::now(),
    })));
}

/// Reprend l'origine posée pour ce titre (une seule fois) ; `None` : aucune, une autre, ou trop
/// ancienne (la fiche joue alors son entrée sans vol).
pub fn take_detail_origin(cx: &mut App, item_id: &str) -> Option<DetailOrigin> {
    let origin = cx.try_global::<Pending>()?.0.clone()?;
    cx.set_global(Pending(None));
    (origin.item_id == item_id && origin.at.elapsed() < TTL).then_some(origin)
}
