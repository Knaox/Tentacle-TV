//! Le ruban, dessiné : une texture étirée, peinte une fois en veilleuse et une fois en plein.
use std::sync::Arc;

use gpui::{
    App, Bounds, Corners, IntoElement, Pixels, RenderImage, RenderOnce, Rgba, Window, canvas, div, fill, point,
    prelude::*, px, size,
};

use super::{COLUMNS, RibbonSource, find, setting};
use crate::theme;

/// L'allure d'un ruban (`.rb`, `.rb.lg`, `.rb.xl`, `.tl .rb`, `.spec`).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum RibbonLook {
    /// Sous une vignette, dans une liste : 6 points.
    Thin,
    /// D'office : 8 points.
    #[default]
    Line,
    /// Une saison bout à bout, une session : 14 points.
    Thick,
    /// La fiche : 74 points, coins de 10.
    Full,
    /// Le lecteur : 16 points, 34 sous le pointeur (`hovered`).
    Player { hovered: bool },
    /// Le lecteur, à la hauteur de SA BOÎTE : il l'anime lui-même de 16 à 34.
    PlayerBox,
    /// Une part du spectre d'une bibliothèque : toute la hauteur de sa boîte, coins droits.
    Spectrum,
}

impl RibbonLook {
    /// `(hauteur, rayon, veilleuse, la veilleuse est-elle plus fine)` ; hauteur `None` : celle de la boîte.
    fn shape(self) -> (Option<f32>, f32, f32, bool) {
        match self {
            Self::Thin => (Some(6.0), 3.0, 0.32, true),
            Self::Line => (Some(8.0), 3.0, 0.32, true),
            Self::Thick => (Some(14.0), 3.0, 0.32, true),
            Self::Full => (Some(74.0), 10.0, 0.35, false),
            Self::Player { hovered } => (Some(if hovered { 34.0 } else { 16.0 }), 3.0, 0.42, false),
            Self::PlayerBox => (None, 3.0, 0.42, false),
            Self::Spectrum => (None, 0.0, 1.0, false),
        }
    }
}

/// Le ruban d'un titre. Prend toute la largeur de sa boîte.
#[derive(IntoElement)]
pub struct Ribbon {
    source: RibbonSource,
    look: RibbonLook,
    progress: Option<f32>,
    chapters: Vec<f32>,
}

impl Ribbon {
    pub fn new(source: RibbonSource) -> Self {
        Self {
            source,
            look: RibbonLook::default(),
            progress: None,
            chapters: Vec::new(),
        }
    }

    pub fn look(mut self, look: RibbonLook) -> Self {
        self.look = look;
        self
    }

    /// La part vue, de 0 à 1. Sans elle, le ruban est entier ; sans ses couleurs (réglage coupé), il est vide.
    pub fn progress(mut self, progress: f32) -> Self {
        self.progress = Some(progress.clamp(0.0, 1.0));
        self
    }

    /// Les débuts de chapitre (0 à 1) : un cran sombre dans le ruban.
    pub fn chapters(mut self, chapters: &[f32]) -> Self {
        self.chapters = chapters.to_vec();
        self
    }
}

/// Une bande du ruban : ses couleurs, ou un aplat tant qu'il n'en a pas (réglage coupé, pas encore lues).
#[derive(Clone)]
struct Band {
    image: Option<Arc<RenderImage>>,
    plain: Rgba,
    radius: Pixels,
}

impl Band {
    /// Peint `part` du ruban `whole`. `ends` : la part touche-t-elle la fin du ruban ?
    fn paint(&self, part: Bounds<Pixels>, whole: Bounds<Pixels>, ends: bool, window: &mut Window) {
        let right = if ends { self.radius } else { px(0.0) };
        let corners = Corners {
            top_left: self.radius,
            bottom_left: self.radius,
            top_right: right,
            bottom_right: right,
        };
        match &self.image {
            Some(image) => {
                // La texture porte un bord d'un texel : il tombe juste hors de la part montrée.
                let texel = whole.size.width / COLUMNS as f32;
                let image_bounds = Bounds::new(
                    point(whole.left() - texel, part.top() - part.size.height),
                    size(whole.size.width + texel * 2.0, part.size.height * 3.0),
                );
                let _ = window.paint_image(part, image_bounds, corners, image.clone(), 0, false);
            }
            None => window.paint_quad(fill(part, self.plain).corner_radii(corners)),
        }
    }
}

impl RenderOnce for Ribbon {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let p = theme::palette();
        let (height, radius, dim, slim) = self.look.shape();
        let on = setting::enabled();
        let image = on
            .then(|| find(&self.source, window.current_view(), cx))
            .flatten();
        let dim = if image.is_some() { dim } else { 1.0 };
        // Sans ses couleurs, un ruban entier serait une barre PLEINE : un film jamais commencé se dirait vu.
        let seen = self.progress.unwrap_or(if image.is_some() { 1.0 } else { 0.0 });
        // La barre ordinaire d'un titre jamais commencé ne se montre pas, sauf là où l'on y clique (fiche, lecteur).
        let bare = !on && self.progress.is_none() && slim;
        let played = Band {
            image,
            plain: p.accent,
            radius: px(radius),
        };
        let rest = Band {
            plain: p.gauge_track,
            ..played.clone()
        };
        let resting = canvas(
            |_, _, _| (),
            move |bounds, (), window, _| {
                // Plus fin que la part vue sur les petites tailles.
                let inset = if slim { bounds.size.height * 0.25 } else { px(0.0) };
                let slimmed = Bounds::from_corners(
                    point(bounds.left(), bounds.top() + inset),
                    point(bounds.right(), bounds.bottom() - inset),
                );
                rest.paint(slimmed, bounds, true, window);
            },
        );
        let (chapters, with_mark) = (self.chapters, self.progress.is_some() && seen > 0.0 && seen < 1.0);
        let (ink, notch) = (p.text_primary, theme::hex_alpha(0x0B0B0F, 0.8));
        let front = canvas(
            |_, _, _| (),
            move |bounds, (), window, _| {
                let split = bounds.left() + bounds.size.width * seen;
                if seen > 0.0 {
                    let part = Bounds::from_corners(bounds.origin, point(split, bounds.bottom()));
                    played.paint(part, bounds, seen >= 1.0, window);
                }
                let upright = |x: Pixels, over: Pixels| {
                    Bounds::from_corners(
                        point(x - px(1.5), bounds.top() - over),
                        point(x + px(1.5), bounds.bottom() + over),
                    )
                };
                for at in &chapters {
                    window.paint_quad(fill(upright(bounds.left() + bounds.size.width * *at, px(0.0)), notch));
                }
                if with_mark {
                    window.paint_quad(fill(upright(split, px(4.0)), ink).corner_radii(px(2.0)));
                }
            },
        );
        div()
            .relative()
            .w_full()
            .map(|el| match height {
                Some(height) => el.h(px(height)).flex_none(),
                None => el.h_full(),
            })
            .when(seen < 1.0 && !bare, |el| {
                el.child(div().absolute().inset_0().opacity(dim).child(resting.size_full()))
            })
            .child(front.absolute().inset_0().size_full())
    }
}
