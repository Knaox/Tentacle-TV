//! LA MATIÈRE D'UNE PLAQUE SANS VERRE — la colonne, un menu, le bouton de retour, un bouton sur image,
//! là où le vrai verre n'existe pas (Windows, Linux, macOS avant 26) ou est éteint.
//!
//! La maquette y floute la page (34 px) et l'avive : le cadre garde son violet, le film passe au travers.
//! GPUI ne sait pas flouter ce qui est derrière un élément ; mais on SAIT ce qui est derrière : l'aplat,
//! les lumières du fond, et l'image du film quand la page passe sous la colonne (`page::claim_bleed`), déjà
//! réduite à quelques couleurs au décodage (`ribbon::matter`). On calcule donc la couleur en une vingtaine
//! de points et on peint un dégradé : aucune texture, aucune requête, rien au repos.
//!
//! ```ignore
//! glass::surface("menu", spec).plate(px(24.0), Grade::Deep)      // à la place de `.rounded().bg()`
//! ```
//! ⚠️ Un enfant d'HABIT : le vrai verre, quand il est là, prend sa place. ⚠️ La boîte ne peint pas de fond
//! à elle, et ne défile pas (la matière défilerait avec elle) : ce qui défile va dans un enfant.
mod field;

use std::cell::{Cell, RefCell};
use std::time::Instant;

use gpui::{App, Axis, Bounds, BoxShadow, Canvas, Div, Pixels, Rgba, Window, canvas, div, point, prelude::*, px};

use super::{ambient, slices};
use crate::ribbon::Matter;
use crate::theme::{self, ThemeMode, live};
use crate::{device, page};
use field::Picture;

/// L'épaisseur de la teinte (`--glass`, `--glass2`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Grade {
    /// La colonne, le retour, un bouton sur image.
    Light,
    /// Un menu, un panneau, une feuille : on y LIT.
    Deep,
    /// Un bouton posé sur l'image du film : sombre dans les deux schémas.
    Image,
}

impl Grade {
    /// La teinte, et le plus discret des textes qu'on y pose.
    fn inks(self) -> (Rgba, Rgba) {
        let (p, light) = (theme::palette(), theme::mode() == ThemeMode::Light);
        let tint = |color: Rgba, a: f32| Rgba { a, ..color };
        match self {
            Self::Light => (tint(p.glass_tint, if light { 0.58 } else { 0.52 }), p.text_tertiary),
            Self::Deep => (
                tint(p.glass_tint_strong, if light { 0.88 } else { 0.82 }),
                p.text_tertiary,
            ),
            Self::Image => {
                let dark = theme::palette_of(ThemeMode::Dark);
                (tint(dark.surface_1, 0.52), dark.text_secondary)
            }
        }
    }
}

/// L'image sous les plaques : d'où l'on part, où l'on va.
#[derive(Default)]
struct State {
    from: Option<Picture>,
    to: Option<Picture>,
    since: Option<Instant>,
    /// La hauteur de page passée au-dessus de la fenêtre, en parts de sa hauteur.
    scrolled: f32,
}

impl State {
    fn shown(&self) -> Option<Picture> {
        let Some(since) = self.since else { return self.to };
        let t = (since.elapsed().as_secs_f32() / live::PASSAGE.as_secs_f32()).min(1.0);
        Picture::mix(self.from, self.to, theme::ease_out()(t))
    }
}

thread_local! {
    static STATE: RefCell<State> = RefCell::default();
    static DRIVING: Cell<bool> = const { Cell::new(false) };
}

/// L'image que la page fait passer sous la colonne ; `None` : aucune. Un fondu, avec celui de la peau.
pub(crate) fn set_picture(matter: Option<Matter>, cx: &mut App) {
    let to = matter.map(|matter| Picture { matter, share: 1.0 });
    let changed = STATE.with_borrow_mut(|state| {
        if state.to == to {
            return false;
        }
        state.from = state.shown();
        state.to = to;
        state.since = (!device::reduced_motion()).then(Instant::now);
        true
    });
    if changed {
        cx.refresh_windows();
    }
}

/// La racine, une fois par rendu : poursuit un fondu, suit le défilement de la page. Rend vrai si une
/// plaque mise en cache doit se repeindre à cette image.
pub fn advance(window: &mut Window, cx: &mut App) -> bool {
    /// Un cran de défilement : 1/90 de la fenêtre, une dizaine de points.
    const NOTCHES: f32 = 90.0;
    let height = f32::from(window.viewport_size().height).max(1.0);
    let scrolled = (f32::from(page::scroll_top(cx)) / height).clamp(0.0, 1.2);
    let scrolled = (scrolled * NOTCHES).round() / NOTCHES;
    let (moving, slid) = STATE.with_borrow_mut(|state| {
        if state.since.is_some_and(|since| since.elapsed() >= live::PASSAGE) {
            state.since = None;
        }
        let slid = state.scrolled != scrolled && (state.to.is_some() || state.since.is_some());
        state.scrolled = scrolled;
        (state.since.is_some(), slid)
    });
    // Les couleurs changent en même temps : leur passage redessine déjà tout (`live::drive`).
    if moving && !live::moving() && !DRIVING.replace(true) {
        window.on_next_frame(|_, cx| {
            DRIVING.set(false);
            cx.refresh_windows();
        });
    }
    slid
}

/// La couleur derrière une plaque au point (`x`, `y`) de la fenêtre, en parts.
fn behind(picture: Option<&Picture>, scrolled: f32, x: f32, y: f32, cx: &App) -> Rgba {
    let page = ambient::color_behind(x, y, cx);
    match picture {
        Some(picture) => {
            // La scène couvre les lumières du fond : elle s'enfonce dans l'aplat seul.
            let (ground, share) = (ambient::ink_of_page(), picture.share);
            let page = field::toward(page, ground, share);
            field::scene(picture, page, live::edge(), x, y + scrolled)
        }
        None => page,
    }
}

/// La page montre-t-elle une image sous ses plaques ? Sinon un bouton sur image garde son voile.
pub(crate) fn over_picture() -> bool {
    STATE.with_borrow(|state| state.to.is_some())
}

/// Le filet de lumière d'une plaque (`inset 0 .5px 0`, `inset 0 0 0 .5px`) : il prend le jour par le
/// haut. PAR-DESSUS la matière.
pub fn rim(radius: Pixels) -> Div {
    let line = |a: f32, y: f32, spread: f32| BoxShadow {
        color: theme::hex_alpha(0xFFFFFF, a).into(),
        offset: point(px(0.0), px(y)),
        blur_radius: px(0.0),
        spread_radius: px(spread),
        inset: true,
    };
    let shadows = vec![line(0.12, 0.0, 0.5), line(0.34, 0.5, 0.0)];
    div().absolute().inset_0().rounded(radius).shadow(shadows)
}

/// La matière : elle remplit sa boîte, à ce rayon (`GlassSurface::plate` la pose en habit).
pub fn plate(radius: Pixels, grade: Grade) -> Canvas<()> {
    // Lues ICI : dans la portée de la plaque (la colonne garde le thème).
    let (tint, ink) = grade.inks();
    canvas(
        |_, _, _| (),
        move |bounds: Bounds<Pixels>, (), window, cx| {
            /// Une couleur tous les tant de points, au plus tant de tranches.
            const EVERY: f32 = 40.0;
            const MOST: f32 = 24.0;
            let (picture, scrolled) = STATE.with_borrow(|state| (state.shown(), state.scrolled));
            let whole = window.viewport_size();
            let (width, height) = (f32::from(bounds.size.width), f32::from(bounds.size.height));
            let axis = if width > height {
                Axis::Horizontal
            } else {
                Axis::Vertical
            };
            let steps = (width.max(height) / EVERY).ceil().clamp(1.0, MOST) as usize;
            let points: Vec<Rgba> = (0..=steps)
                .map(|step| {
                    let share = step as f32 / steps as f32;
                    let (dx, dy) = if axis == Axis::Horizontal {
                        (share, 0.5)
                    } else {
                        (0.5, share)
                    };
                    let x = f32::from(bounds.left()) + width * dx;
                    let y = f32::from(bounds.top()) + height * dy;
                    let (x, y) = (x / f32::from(whole.width), y / f32::from(whole.height));
                    behind(picture.as_ref(), scrolled, x, y, cx)
                })
                .collect();
            slices::paint(bounds, radius, &field::plate(tint, ink, &points), axis, window);
        },
    )
    .absolute()
    .top(px(0.0))
    .left(px(0.0))
    .size_full()
}
