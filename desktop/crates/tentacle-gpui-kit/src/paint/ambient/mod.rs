//! LE FOND D'AMBIANCE des pages — `GlassAmbient.tsx`, `.lg-ambient` (`theme/glass/pane.css`,
//! jetons `--lg-ambient-*` de `paneTokens.css`, encre de `paneShell.css`) : cinq grandes taches de
//! nos couleurs, violet → rose, à peine posées sur l'encre de la page (0,18 au plus). FIXES : elles
//! tiennent à la fenêtre (en % de sa boîte), la page défile dessus.
//!
//! GPUI n'a pas de dégradé radial : le fond est CALCULÉ une fois par habit (schéma, verre, teintes)
//! en une texture OPAQUE — l'encre comprise — puis étirée par la carte graphique. Rien ne se
//! repeint par image : un seul rectangle texturé (« Coût GPU » de la référence : une couche, peinte
//! une fois, jamais animée, aucun flou). Les taches étant placées en %, la même texture sert à
//! toute taille de fenêtre.
//!
//! Verre COUPÉ : la référence n'a rien. Damien (F-1, 24/11) en veut une variante « évidemment pas
//! avec le même rendu » : les mêmes taches, à `PLAIN_SHARE` de leur opacité, sur l'encre ordinaire.
mod field;
mod tint;

use std::sync::Arc;

use gpui::{App, Bounds, Canvas, Corners, Global, Pixels, RenderImage, Rgba, Styled, Window, canvas};

use crate::images::render_image_from_bgra;

pub use field::{Look, color_at};
pub use tint::tints_from_pixels;

/// Ce que la page affichée a derrière elle. La COQUILLE le peint (sous le bandeau des feux et la
/// barre du haut compris) : une page ne peint pas de fond.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Backdrop {
    /// L'encre seule (connexion, « Qui regarde ? »).
    #[default]
    Plain,
    /// Le fond d'ambiance à nos couleurs (toute page de la coquille).
    Ours,
    /// Le fond d'ambiance teinté par une image (la fiche, Octave) : ses deux teintes.
    Tinted([[u8; 3]; 2]),
}

/// Les fonds déjà calculés (schéma × verre × teintes) : quelques-uns au plus, le plus ancien part.
#[derive(Default)]
struct State {
    backdrop: Backdrop,
    cache: Vec<(Look, Arc<RenderImage>)>,
    /// La dernière image lue pour ses teintes (son adresse en mémoire) et ce qu'elle a donné.
    tinted: Option<(usize, Backdrop)>,
}

impl Global for State {}

const KEPT: usize = 6;

/// La coquille le pose à chaque navigation (AVANT de construire la page) ; une page nue qui a son
/// fond (la fiche, Octave) le redit en naissant, puis quand son image change.
pub fn set_backdrop(backdrop: Backdrop, cx: &mut App) {
    let state = cx.default_global::<State>();
    if state.backdrop != backdrop {
        state.backdrop = backdrop;
        cx.refresh_windows();
    }
}

/// Le fond d'une page d'après SON image (le décor d'une fiche, une pochette) : teinté par ses deux
/// teintes, ou à nos couleurs si elle n'en a pas. Lue une fois par image (la dernière est retenue).
pub fn tinted_by(image: &Arc<RenderImage>, cx: &mut App) -> Backdrop {
    let key = Arc::as_ptr(image) as usize;
    let state = cx.default_global::<State>();
    if let Some((known, backdrop)) = state.tinted
        && known == key
    {
        return backdrop;
    }
    let backdrop = tint::tints_of(image).map_or(Backdrop::Ours, Backdrop::Tinted);
    state.tinted = Some((key, backdrop));
    backdrop
}

/// Une page NUE qui a son fond d'ambiance (la fiche) : à nos couleurs en naissant (`None`), puis aux
/// teintes de son image dès qu'elle est décodée. Sans image, un fond déjà teinté reste.
pub fn tint_page(image: Option<&Arc<RenderImage>>, cx: &mut App) {
    match image {
        Some(image) => {
            let tinted = tinted_by(image, cx);
            set_backdrop(tinted, cx);
        }
        None if backdrop(cx) == Backdrop::Plain => set_backdrop(Backdrop::Ours, cx),
        None => {}
    }
}

/// Le fond de la page affichée.
pub fn backdrop(cx: &App) -> Backdrop {
    cx.try_global::<State>().map(|state| state.backdrop).unwrap_or_default()
}

/// L'ENCRE de la page à cet instant (schéma, verre) : ce que la coquille peint sous tout.
pub fn ink() -> Rgba {
    Look::current(None).ink()
}

fn texture(look: Look, cx: &mut App) -> Option<Arc<RenderImage>> {
    let cache = &mut cx.default_global::<State>().cache;
    if let Some((_, image)) = cache.iter().find(|(known, _)| *known == look) {
        return Some(image.clone());
    }
    let image = render_image_from_bgra(field::COLUMNS, field::ROWS, field::rasterize(look))?;
    cache.push((look, image.clone()));
    let dropped = (cache.len() > KEPT).then(|| cache.remove(0).1);
    if let Some(old) = dropped {
        cx.drop_image(old, None);
    }
    Some(image)
}

/// Le calque d'un fond, à poser en `absolute` sous le contenu (il remplit sa boîte) ; rien pour
/// l'encre seule. La coquille s'en sert ; une page n'a pas à l'appeler.
pub fn layer(backdrop: Backdrop, cx: &mut App) -> Option<Canvas<()>> {
    let tints = match backdrop {
        Backdrop::Plain => return None,
        Backdrop::Ours => None,
        Backdrop::Tinted(tints) => Some(tints),
    };
    let image = texture(Look::current(tints), cx)?;
    Some(
        canvas(
            |_, _, _| (),
            move |bounds: Bounds<Pixels>, (), window: &mut Window, _: &mut App| {
                let _ = window.paint_image(bounds, bounds, Corners::default(), image, 0, false);
            },
        )
        .absolute()
        .size_full(),
    )
}
