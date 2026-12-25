//! LE TITRE D'UN FILM : son LOGO quand il en a un, sinon son nom écrit — la même règle sur une fiche, la scène
//! de l'accueil, le lecteur (demande de Damien, 24/12).
//!
//! ```ignore
//! title_logo::film_title("detail", &film.name, film.logo_url.as_deref(), title(film.name.clone(), TitleSize::D0))
//!     .like(TitleSize::D0)                                  // le titre qu'il égale ; un en-tête : `.points(…)`
//!     .room(px(1000.0))
//! film_title(…).lines(2).warm(window, cx);   // d'avance : la page attend son image, ou ce titre vient ensuite
//! ```
//! - Sa taille se règle à la SURFACE (`place`) ; son bord gauche et son pied tombent où tombent ceux du titre.
//! - Il reste lisible (`read`, `bake`) : une encre qui se perdrait est refaite ou éclairée, jamais une plaque.
//! - La décision se prend UNE fois par visite : la place est tenue, le logo arrive avec la page ; s'il manque, ou
//!   tarde plus de `PATIENCE`, le titre s'écrit. Rien ne se change sous les yeux : un logo en retard se pose dès que le
//!   titre a défilé hors de l'écran, sinon à la visite d'après.
//!
//! ⚠️ Les couleurs sont celles du lieu : dans `theme::Scope::Dark`, le logo se compose pour du sombre.
mod bake;
mod place;
mod read;
mod store;
mod visit;

use std::time::{Duration, Instant};

use gpui::{
    AnyElement, App, Bounds, Corners, Div, Entity, InteractiveElement, IntoElement, ParentElement, Pixels, RenderOnce,
    Rgba, Role, SharedString, StatefulInteractiveElement, Styled, Window, canvas, div, point, prelude::FluentBuilder,
    px, size,
};

use crate::theme::{self, TitleSize};
use crate::{bench, device};
use place::{Room, fit};
use store::{Logo, Status, Wanted};
use visit::{Choice, Visit};

/// La hauteur à laquelle un logo se demande, partout : celle du moteur (`LOGO_HEIGHT`). Plus petit, il n'est pas net
/// à la taille d'un titre géant et le nom s'écrit ; à une autre taille, c'est un autre fichier à attendre.
pub const FILE_HEIGHT: u32 = 320;

/// Celui qui arrive après la page paraît en un souffle.
const LATE: Duration = Duration::from_millis(160);

/// Le titre d'un film ; `written` : son nom écrit, s'il n'a pas de logo. `id` : le lieu ; le titre compte aussi.
pub fn film_title(
    id: &'static str,
    name: impl Into<SharedString>,
    logo: Option<&str>,
    written: impl IntoElement,
) -> FilmTitle {
    FilmTitle {
        id,
        name: name.into(),
        logo: logo.filter(|url| !url.is_empty()).map(str::to_owned),
        written: written.into_any_element(),
        like: TitleSize::D0,
        points: None,
        room: px(900.0),
        height: None,
        lines: None,
    }
}

fn wanted(room: Room, window: &Window) -> Wanted {
    let p = theme::palette();
    Wanted {
        room,
        scale: window.scale_factor(),
        ground: neutral(p.surface_0),
        ink: neutral(p.text_primary),
    }
}

/// Une couleur du lieu, sans sa teinte : un logo se tire pendant le passage d'un film à l'autre, il ne garde pas
/// un reflet du précédent.
fn neutral(color: Rgba) -> Rgba {
    let gray = 0.2126 * color.r + 0.7152 * color.g + 0.0722 * color.b;
    Rgba {
        r: gray,
        g: gray,
        b: gray,
        a: 1.0,
    }
}

#[derive(IntoElement)]
pub struct FilmTitle {
    id: &'static str,
    name: SharedString,
    logo: Option<String>,
    written: AnyElement,
    like: TitleSize,
    points: Option<Pixels>,
    room: Pixels,
    height: Option<Pixels>,
    lines: Option<usize>,
}

impl FilmTitle {
    /// Le titre de l'échelle qu'il égale, à la taille de cette fenêtre (`D0` d'office).
    pub fn like(mut self, size: TitleSize) -> Self {
        self.like = size;
        self
    }

    /// Un corps hors de l'échelle ; son interligne reste celui de `like`.
    pub fn points(mut self, points: Pixels) -> Self {
        self.points = Some(points);
        self
    }

    pub fn room(mut self, width: Pixels) -> Self {
        self.room = width;
        self
    }

    /// Une hauteur à ne pas dépasser (un en-tête).
    pub fn max_height(mut self, height: Pixels) -> Self {
        self.height = Some(height);
        self
    }

    /// Les lignes que la page a comptées pour son titre écrit : il n'en dépasse pas la hauteur.
    pub fn lines(mut self, lines: usize) -> Self {
        self.lines = Some(lines);
        self
    }

    /// La place offerte, et ce qui reste sous le pied du logo.
    fn measure(&self, window: &Window) -> (Room, Pixels) {
        let scale = theme::title(self.like, window);
        let points = self.points.unwrap_or(scale.size);
        let leading = f32::from(scale.line_height) / f32::from(scale.size).max(1.0);
        let foot = points * foot(leading);
        let counted = self.lines.map(|lines| points * leading * lines as f32 - foot);
        let room = Room {
            points: f32::from(points),
            width: f32::from(self.room),
            height: self.height.or(counted).map(f32::from),
        };
        (room, foot)
    }

    /// Demande le logo d'avance, sans rien dessiner : la page attend son image, ou ce titre vient ensuite.
    pub fn warm(self, window: &Window, cx: &mut App) {
        let wanted = wanted(self.measure(window).0, window);
        if let Some(url) = &self.logo {
            store::shared(cx).update(cx, |store, cx| store.ask(url, wanted, None, cx));
        }
    }
}

/// Du pied de l'encre au pied de la ligne d'un titre écrit, en parts de son corps : le logo s'y pose, ce qui suit ne
/// bouge pas.
fn foot(leading: f32) -> f32 {
    0.27 + (leading - 1.2) / 2.0
}

impl RenderOnce for FilmTitle {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let (room, foot) = self.measure(window);
        let holder = div()
            .id(SharedString::from(format!("{}.title", self.id)))
            .role(Role::Heading)
            .aria_label(self.name.clone())
            .relative();
        let Some(url) = self.logo else {
            return holder.child(self.written);
        };
        let wanted = wanted(room, window);
        let status = store::shared(cx).update(cx, |store, cx| store.ask(&url, wanted, Some(&mut *window), cx));
        let visit = window.use_keyed_state(SharedString::from(format!("{}.logo.{url}", self.id)), cx, |_, cx| {
            Visit::new(cx)
        });
        let choice = visit.update(cx, |visit, cx| visit.decide(&status, cx));
        match (choice, status) {
            (Choice::Logo(since), Status::Ready(logo)) => {
                let opacity = since.map_or(1.0, |since| entry(since, window));
                holder.children(drawn(&logo, wanted, foot).map(|logo| logo.opacity(opacity)))
            }
            // Sa place, tenue par le titre qui y serait.
            (Choice::Waiting, _) => holder.child(div().invisible().child(self.written)),
            // Le logo est venu trop tard : il guette le moment où personne ne voit le titre.
            (Choice::Written, Status::Ready(_)) => holder.child(self.written).child(unseen(visit)),
            _ => holder.child(self.written),
        }
    }
}

/// Dit à la visite que son titre ne se voit pas : il a défilé hors de l'écran.
fn unseen(visit: Entity<Visit>) -> impl IntoElement {
    canvas(
        move |bounds, window, cx| {
            let shown = bounds.intersect(&window.content_mask().bounds).size;
            if shown.height <= px(0.0) {
                visit.update(cx, |visit, cx| visit.settle_unseen(cx));
            }
        },
        |_, (), _, _| (),
    )
    .absolute()
    .inset_0()
}

/// L'avancée de son entrée quand il arrive après la page.
fn entry(since: Instant, window: &mut Window) -> f32 {
    let t = since.elapsed().as_secs_f32() / LATE.as_secs_f32();
    if t >= 1.0 || device::reduced_motion() {
        return 1.0;
    }
    window.request_animation_frame();
    theme::ease_out()(t)
}

/// Le logo à sa taille, son encre au bord gauche de sa boîte ; les halos débordent.
fn drawn(logo: &Logo, wanted: Wanted, foot: Pixels) -> Option<Div> {
    let at = fit(logo.shape, wanted.room, wanted.scale)?;
    let stretch = f32::from(at.height) / logo.pixels.1.max(1.0);
    let reach = px(logo.reach * stretch);
    let image = logo.image.clone();
    let picture = canvas(
        |_, _, _| (),
        move |bounds: Bounds<Pixels>, (), window, cx| {
            // Sur un pixel entier : à sa taille, l'image se pose telle quelle, nette.
            let scale = window.scale_factor();
            let snap = |v: Pixels| px((f32::from(v) * scale).round() / scale);
            let origin = point(snap(bounds.left()) - reach, snap(bounds.top()) - reach);
            let full = Bounds::new(origin, size(at.width + reach * 2.0, at.height + reach * 2.0));
            if window
                .paint_image(full, full, Corners::default(), image.clone(), 0, false)
                .is_ok()
            {
                store::shared(cx).update(cx, |store, cx| store.painted(image.id, cx));
            }
        },
    );
    Some(
        div()
            .relative()
            .children(bench::probe("title-logo"))
            .w(at.width)
            .h(at.height)
            .mb(foot.max(px(0.0)))
            .map(|logo| logo.child(picture.absolute().inset_0().size_full())),
    )
}
