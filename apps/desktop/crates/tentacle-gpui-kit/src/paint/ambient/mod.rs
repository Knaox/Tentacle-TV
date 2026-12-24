//! LES LUMIÈRES DU FOND — `body::before` de la maquette « Mue » : deux grandes taches douces, celle du
//! film en haut à droite, celle du thème en bas à gauche, posées sur l'aplat de la page.
//!
//! GPUI n'a pas de dégradé radial : elles sont CALCULÉES une fois par jeu de couleurs, HORS du fil de
//! l'interface, en une petite texture à fond transparent que la carte graphique étire. L'aplat dessous
//! suit la palette image par image ; les lumières, elles, se FONDENT de l'ancien jeu au nouveau : rien
//! ne clignote et rien ne se recalcule en route. Au repos : un rectangle texturé, aucune image de plus.
//!
//! Un changement de couleurs se répand depuis l'endroit touché : `wave.rs`.
//!
//! La COQUILLE les peint, sous le bandeau et la colonne compris ; une page ne peint pas de fond.
mod field;
mod wave;

use std::sync::Arc;
use std::time::{Duration, Instant};

use gpui::{
    AnyElement, App, Bounds, Corners, Global, IntoElement, ParentElement, Pixels, RenderImage, Rgba, Styled, Task,
    Window, canvas, div,
};

use crate::images::render_image_from_bgra;
use crate::theme::oklch::over;
use crate::theme::{self, live};

pub use field::{Light, Lights, color_at};
pub use wave::{front, touched};

/// Ce que la page affichée a derrière elle.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Backdrop {
    /// L'aplat seul (connexion, « Qui regarde ? »).
    #[default]
    Plain,
    /// Les lumières du fond : celles du thème, et du film à l'écran (`theme::film`).
    Ours,
}

/// Le fondu d'un jeu de lumières à l'autre : celui des couleurs (`live::PASSAGE`).
const FADE: Duration = live::PASSAGE;

/// Un jeu de lumières à l'écran : sa texture, et ce qu'on en voit.
struct Shown {
    lights: Lights,
    image: Arc<RenderImage>,
    opacity: f32,
}

#[derive(Default)]
struct State {
    backdrop: Backdrop,
    /// Du plus ancien au plus récent ; un seul au repos.
    shown: Vec<Shown>,
    /// La texture en cours de calcul.
    coming: Option<(Lights, Task<Option<Arc<RenderImage>>>)>,
    last: Option<Instant>,
}

impl Global for State {}

/// La coquille le pose à chaque navigation (AVANT de construire la page).
pub fn set_backdrop(backdrop: Backdrop, cx: &mut App) {
    let state = cx.default_global::<State>();
    if state.backdrop != backdrop {
        state.backdrop = backdrop;
        cx.refresh_windows();
    }
}

/// Le fond de la page affichée.
pub fn backdrop(cx: &App) -> Backdrop {
    cx.try_global::<State>().map(|state| state.backdrop).unwrap_or_default()
}

/// L'APLAT de la page à cette image : ce que la coquille peint sous tout.
pub fn ink() -> Rgba {
    theme::palette().surface_0
}

/// L'aplat de la PAGE, quelle que soit la portée où l'on dessine.
pub(crate) fn ink_of_page() -> Rgba {
    theme::page_palette().surface_0
}

/// La couleur du fond de la page en (`x`, `y`), parts de la fenêtre : l'aplat et les lumières qu'on y
/// voit à cette image. Celle de la PAGE, quelle que soit la portée où l'on dessine.
pub(crate) fn color_behind(x: f32, y: f32, cx: &App) -> Rgba {
    let ground = ink_of_page();
    let Some(state) = cx
        .try_global::<State>()
        .filter(|state| state.backdrop == Backdrop::Ours)
    else {
        return ground;
    };
    state.shown.iter().fold(ground, |below, one| {
        let (rgb, a) = color_at(one.lights, x, y);
        let [r, g, b] = rgb.map(|v| v / 255.0);
        let a = a * one.opacity;
        over(Rgba { r, g, b, a }, below)
    })
}

fn wanted() -> Lights {
    Lights::of(live::theme(), live::film(), live::film_mode(), theme::mode())
}

fn compute(lights: Lights, cx: &App) -> Task<Option<Arc<RenderImage>>> {
    cx.background_executor()
        .spawn(async move { render_image_from_bgra(field::COLUMNS, field::ROWS, field::rasterize(lights)) })
}

/// Avance les lumières jusqu'à cette image : demande la texture qui manque, fond l'ancienne dans la
/// nouvelle, redemande une image tant que ça bouge. À appeler UNE fois par rendu de la racine.
pub fn advance(window: &mut Window, cx: &mut App) {
    wave::advance(window, cx);
    if backdrop(cx) == Backdrop::Plain {
        return;
    }
    let (wanted, by_hand) = (wanted(), live::by_hand());
    let now = Instant::now();
    let state = cx.default_global::<State>();
    if let Some((lights, task)) = &state.coming
        && task.is_ready()
    {
        let lights = *lights;
        if let Some((_, task)) = state.coming.take()
            // Finie : `block_on` rend la main aussitôt.
            && let Some(image) = smol::block_on(task)
        {
            state.shown.push(Shown {
                lights,
                image,
                opacity: 0.0,
            });
        }
    }
    let ready = state.shown.iter().any(|shown| shown.lights == wanted);
    // Sous la main, celles qui se calculent vont au bout : relancées à chaque déplacement, elles n'arriveraient
    // jamais.
    let computing = (state.coming.as_ref()).is_some_and(|(lights, _)| by_hand || *lights == wanted);
    if !ready && !computing {
        let task = compute(wanted, cx);
        cx.default_global::<State>().coming = Some((wanted, task));
    }
    let state = cx.default_global::<State>();
    let step = state.last.map_or(0.0, |last| {
        // Une fenêtre qui dormait ne saute pas la fin du fondu : un pas vaut 50 ms au plus.
        (now - last).min(Duration::from_millis(50)).as_secs_f32() / FADE.as_secs_f32()
    });
    let step = if crate::device::reduced_motion() { 1.0 } else { step };
    let mut gone = Vec::new();
    let arrived = if by_hand {
        gone = keep_one(&mut state.shown, wanted);
        true
    } else {
        fade(&mut state.shown, wanted, step)
    };
    let moving = !arrived || state.coming.is_some();
    state.last = moving.then_some(now);
    gone.extend(drain_hidden(&mut state.shown, wanted));
    for image in gone {
        cx.drop_image(image, Some(window));
    }
    if moving {
        window.request_animation_frame();
    }
}

/// Un curseur qu'on tire : les lumières voulues, sinon les dernières calculées, entières et tout de suite. Un fondu relancé à chaque
/// déplacement empilait les jeux et redessinait la fenêtre deux à cinq fois par geste. Rend les images retirées.
fn keep_one(shown: &mut Vec<Shown>, wanted: Lights) -> Vec<Arc<RenderImage>> {
    let at = shown.iter().position(|one| one.lights == wanted);
    let Some(at) = at.or_else(|| shown.len().checked_sub(1)) else {
        return Vec::new();
    };
    let mut kept = shown.swap_remove(at);
    kept.opacity = 1.0;
    let gone = shown.drain(..).map(|one| one.image).collect();
    shown.push(kept);
    gone
}

/// Un pas du fondu : le jeu voulu monte, les autres descendent d'autant. Rend vrai quand c'est fini
/// (ou quand le jeu voulu n'est pas encore là : les anciens restent, entiers).
fn fade(shown: &mut [Shown], wanted: Lights, step: f32) -> bool {
    if !shown.iter().any(|one| one.lights == wanted) {
        return true;
    }
    let mut arrived = true;
    for one in shown {
        let goal = if one.lights == wanted { 1.0 } else { 0.0 };
        let left = goal - one.opacity;
        one.opacity = if left.abs() <= step {
            goal
        } else {
            one.opacity + step * left.signum()
        };
        arrived &= one.opacity == goal;
    }
    arrived
}

/// Retire les jeux éteints.
fn drain_hidden(shown: &mut Vec<Shown>, wanted: Lights) -> Vec<Arc<RenderImage>> {
    let mut gone = Vec::new();
    let there = shown.iter().any(|one| one.lights == wanted);
    shown.retain(|one| {
        let keep = !there || one.lights == wanted || one.opacity > 0.0;
        if !keep {
            gone.push(one.image.clone());
        }
        keep
    });
    gone
}

/// Le calque des lumières, à poser en `absolute` sous le contenu (il remplit sa boîte) ; rien pour
/// l'aplat seul. La coquille s'en sert ; une page n'a pas à l'appeler.
pub fn layer(backdrop: Backdrop, cx: &App) -> Option<AnyElement> {
    if backdrop == Backdrop::Plain {
        return None;
    }
    let shown = &cx.try_global::<State>()?.shown;
    let layers = shown.iter().filter(|one| one.opacity > 0.0).map(|one| {
        let image = one.image.clone();
        div().absolute().inset_0().opacity(one.opacity).child(
            canvas(
                |_, _, _| (),
                move |bounds: Bounds<Pixels>, (), window: &mut Window, _: &mut App| {
                    // Un texel de marge hors de l'écran : la carte graphique lisse, et le bord prendrait
                    // les couleurs de la voisine d'atlas.
                    let margin = gpui::Edges {
                        top: bounds.size.height / field::ROWS as f32,
                        bottom: bounds.size.height / field::ROWS as f32,
                        left: bounds.size.width / field::COLUMNS as f32,
                        right: bounds.size.width / field::COLUMNS as f32,
                    };
                    let spread = bounds.extend(margin);
                    let _ = window.paint_image(bounds, spread, Corners::default(), image, 0, false);
                },
            )
            .size_full(),
        )
    });
    let layers = div().absolute().inset_0().children(layers);
    Some(
        div()
            .absolute()
            .inset_0()
            .children(wave::ground())
            .child(layers)
            .into_any_element(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::theme::{FilmMode, Skin, ThemeMode};

    #[test]
    fn under_the_hand_one_set_of_lights_is_left_whole() {
        let lights = |hue: f32| {
            let theme = Skin::new(hue, 0.068, 330.0, 0.15, 0.77);
            Lights::of(theme, None, FilmMode::default(), ThemeMode::Dark)
        };
        let set = |hue: f32, opacity: f32| Shown {
            lights: lights(hue),
            image: render_image_from_bgra(1, 1, vec![0; 4]).expect("une image"),
            opacity,
        };
        let mut shown = vec![set(10.0, 0.4), set(80.0, 0.2), set(150.0, 0.0)];
        assert_eq!(keep_one(&mut shown, lights(80.0)).len(), 2);
        assert!(shown.len() == 1 && shown[0].lights == lights(80.0) && shown[0].opacity == 1.0);
        // Pas encore calculées : les plus récentes en attendant.
        shown.push(set(150.0, 0.0));
        assert_eq!(keep_one(&mut shown, lights(200.0)).len(), 1);
        assert!(shown[0].lights == lights(150.0));
        assert!(keep_one(&mut Vec::new(), lights(1.0)).is_empty());
    }
}
