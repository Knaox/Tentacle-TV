//! L'ATTENTE du lecteur : l'image du film en pleine lumière, qui avance à peine ; au pied, son titre (ou son
//! logo) et — à la place exacte où le ruban de lecture sera — ses couleurs, qui se peignent à mesure que la
//! lecture se prépare vraiment. La première image de la vidéo naît de l'image fixe, et le ruban devient la barre.
//!
//! Longue, elle parle : une phrase après trois secondes, ce qu'on peut faire après dix.

use std::sync::Arc;
use std::time::Duration;

use gpui::{
    Animation, AnimationExt, AnyElement, Bounds, Div, IntoElement, ParentElement, Pixels, RenderImage, Rgba,
    SharedString, Size, Styled, Window, div, linear_color_stop, linear_gradient, prelude::FluentBuilder, px, relative,
};
use tentacle_gpui_kit::components::TitleSize;
use tentacle_gpui_kit::ribbon::RibbonSource;
use tentacle_gpui_kit::theme::{self, hex_alpha};
use tentacle_gpui_kit::title_logo::film_title;
use tentacle_gpui_kit::{bench, device};

use super::poster::{big_title, line, words};
use super::scrim;
use super::still::{Still, standing, stills};
use super::timeline::{Painting, waiting};
use super::tokens::{EDGE, INLINE, ROUND, ROW_GAP, fg_2, panel_bottom, shade};

/// Un passage de la lueur ; mouvement réduit : bien plus lent.
const PASS: Duration = Duration::from_millis(1400);
const SLOW_PASS: Duration = Duration::from_millis(5000);

/// L'image : ses couches, son cadre, de combien elle a grandi.
pub struct Scene {
    /// La dernière image de l'épisode quitté, et son cadre : tout le reste vient par-dessus, à l'opacité `alpha`.
    pub under: Option<(Arc<RenderImage>, Bounds<Pixels>)>,
    pub alpha: f32,
    pub layers: Vec<Still>,
    /// Un film sans décor : son affiche, entière, devant elle-même floutée.
    pub poster: Option<Arc<RenderImage>>,
    pub frame: Bounds<Pixels>,
    pub scale: f32,
    /// Les couleurs du film, sous l'image et sans elle.
    pub ground: Rgba,
}

impl Scene {
    fn draw(self, size: Size<Pixels>) -> Div {
        // Floutée, elle sert de fond : un peu éteinte, l'affiche se détache.
        let dim = self
            .poster
            .is_some()
            .then(|| div().absolute().inset_0().bg(hex_alpha(0x060607, 0.42)));
        let film = stills(self.layers, self.frame, self.scale, self.ground)
            .children(dim)
            .children(self.poster.map(|poster| standing(poster, size, 1.0)))
            .opacity(self.alpha);
        let under = self
            .under
            .map(|(image, frame)| stills(vec![Still { image, alpha: 1.0 }], frame, 1.0, shade(1.0)));
        div().absolute().inset_0().children(under).child(film)
    }
}

pub struct Loading {
    pub size: Size<Pixels>,
    /// `None` : le voyage la peint encore lui-même.
    pub scene: Option<Scene>,
    pub title: Option<SharedString>,
    pub logo: Option<String>,
    pub subtitle: Option<SharedString>,
    pub ribbon: Option<RibbonSource>,
    pub painting: Painting,
    /// Ce qu'on voit des mots, du voile sous eux, puis du ruban (0 à 1).
    pub words: f32,
    pub shade: f32,
    pub band: f32,
    /// Ce qui se passe, quand c'est long ; ce qu'on peut faire, quand ça l'est trop.
    pub phrase: Option<SharedString>,
    pub actions: Vec<AnyElement>,
}

/// La couche d'attente, OPAQUE dès que l'image est là : rien de la vidéo ne paraît dessous.
pub fn loading(view: Loading, window: &Window) -> Div {
    let size = view.size;
    let bar = div()
        .absolute()
        .left(INLINE)
        .right(INLINE)
        // Le pied des commandes : sa marge, ses ronds, son écart.
        .bottom(EDGE + ROUND + ROW_GAP)
        .opacity(view.band)
        .child(waiting(view.ribbon, view.painting))
        .children(bench::probe("player.waiting-ribbon"));
    let room = size.width * 0.72;
    let logo = view.logo;
    let name = view.title.map(|title| {
        let written = big_title(title.clone(), TitleSize::D1, window);
        film_title("player-wait", title, logo.as_deref(), written)
            .like(TitleSize::D1)
            .room(room)
    });
    let foot = words(panel_bottom() + px(18.0))
        .gap(px(10.0))
        .opacity(view.words)
        .children(name)
        .children(view.subtitle.map(line));
    // Sous le ruban, à la place des commandes : la phrase, puis les gestes.
    let told = div()
        .absolute()
        .left(INLINE)
        .right(INLINE)
        .bottom(EDGE)
        .h(ROUND)
        .flex()
        .items_center()
        .gap(px(14.0))
        .children(view.phrase.map(|phrase| {
            div()
                .relative()
                .text_size(px(16.0))
                .line_height(px(22.0))
                .text_color(fg_2())
                .child(phrase)
                .children(bench::probe("player.waiting-phrase"))
        }))
        .children(view.actions);
    div()
        .absolute()
        .inset_0()
        .overflow_hidden()
        .children(view.scene.map(|scene| scene.draw(size)))
        // Le même voile que sous les commandes, seulement avec les mots : l'image reste en pleine lumière.
        .when(view.shade > 0.0, |layer| {
            layer
                .child(scrim::bottom(size.height, view.shade))
                .child(scrim::top(size.height, view.shade))
        })
        .child(foot)
        .child(bar)
        .child(told)
}

/// La lueur qui parcourt une barre de gauche à droite, sans fin : un quart de sa largeur.
fn glow(id: &'static str, strength: f32) -> impl IntoElement {
    let pass = if device::reduced_motion() { SLOW_PASS } else { PASS };
    div()
        .absolute()
        .top_0()
        .bottom_0()
        .w(relative(0.25))
        .bg(linear_gradient(
            90.0,
            linear_color_stop(hex_alpha(0xFFFFFF, 0.0), 0.0),
            linear_color_stop(hex_alpha(0xFFFFFF, strength), 1.0),
        ))
        .with_animation(
            id,
            Animation::new(pass)
                .repeat()
                .with_easing(theme::cubic_bezier(0.4, 0.0, 0.2, 1.0)),
            |segment, t| segment.left(relative(-0.25 + 1.25 * t)),
        )
}

/// La barre d'attente de la fenêtre PiP : trois points, la même lueur.
pub(crate) fn loading_bar() -> impl IntoElement {
    div()
        .relative()
        .w_full()
        .h(px(3.0))
        .overflow_hidden()
        .rounded(theme::RADIUS_PILL)
        .bg(hex_alpha(0xFFFFFF, 0.2))
        .child(glow("pip-waiting", 1.0))
}
