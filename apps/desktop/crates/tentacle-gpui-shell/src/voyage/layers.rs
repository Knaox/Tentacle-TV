//! LES CALQUES d'un voyage, à cette image.
use gpui::{
    AnyElement, App, BoxShadow, Corners, IntoElement, Pixels, SceneFade, SceneZoom, Window, canvas, div, fill, hsla,
    point, prelude::*, px,
};
use tentacle_gpui_kit::arrival::{self, Picture};
use tentacle_gpui_kit::motion::plane::{Shown, plane};
use tentacle_gpui_kit::motion::stack::{Stack, stack};
use tentacle_gpui_kit::paint::ambient;
use tentacle_gpui_kit::ribbon::{Ribbon, RibbonLook};

use super::geometry::{Frame, around, covering, inside, standing};
use super::moving::along;
use super::sail::window_frame;
use super::state::Voyage;
use super::{Layer, Role};

/// Les deux pages d'un voyage, prêtes à poser.
pub(crate) struct Pages {
    pub leaving: AnyElement,
    pub arriving: AnyElement,
}

/// L'ombre sous le cadre, à mi-chemin : il se décolle de la page (décalage, flou, noirceur).
const LIFT: (f32, f32, f32) = (24.0, 70.0, 0.55);
/// Le cadrage de la scène d'un titre (les visages sont hauts).
const FOCUS: (f32, f32) = (0.5, 0.3);
/// La part du trajet où une affiche rejoint sa place dans la page.
const JOINS: f32 = 0.4;
/// Celui du film : au milieu.
const CENTER: (f32, f32) = (0.5, 0.5);

impl Voyage {
    fn t(&self) -> f32 {
        along(self.along.value)
    }

    /// Ce qu'on voit de ce que la coquille pose sur la page d'arrivée (le retour, la barre de défilement).
    pub(crate) fn arrived(&self) -> f32 {
        let late = ((self.t() - 0.55) / 0.45).max(0.0);
        late * late * (3.0 - 2.0 * late)
    }

    /// De la carte (0) à la page ou au film (1) ; `None` : aucune carte dans ce voyage.
    fn opened(&self) -> Option<f32> {
        match (self.leaving.role, self.arriving.role) {
            (Role::Cards, _) => Some(self.t()),
            (_, Role::Cards) => Some(1.0 - self.t()),
            _ => None,
        }
    }

    /// Le cadre, prolongé jusqu'au bas de la fenêtre à mesure que la page s'ouvre : sous sa scène, la page continue.
    fn clip(&self, window: Frame) -> Frame {
        let Some(opened) = self.opened() else {
            return window;
        };
        let open = if self.leaving.role == Role::Cards {
            self.arriving.place
        } else {
            self.leaving.place
        };
        let frame = self.frame.now();
        let below = (window.h - (open.y + open.h)).max(0.0) * opened;
        Frame {
            h: frame.h + below,
            ..frame
        }
    }

    /// La carte de ce voyage.
    fn card(&self) -> Frame {
        let cards = [&self.leaving, &self.arriving]
            .into_iter()
            .find(|layer| layer.role == Role::Cards);
        cards.map_or(self.poster, |cards| cards.place)
    }

    /// Les coins du cadre : ceux de la carte à l'échelle où on la voit, redressés à mesure qu'il devient la page.
    fn corners(&self) -> f32 {
        let Some(opened) = self.opened() else { return 0.0 };
        let card = self.card();
        let frame = self.frame.now();
        let scale = (frame.w / card.w).min(frame.h / card.h);
        self.radius * scale * (1.0 - opened)
    }

    fn zoom(&self, layer: &Layer, clip: Frame, window: Frame) -> Option<SceneZoom<Pixels>> {
        let frame = self.frame.now();
        match layer.role {
            Role::Cards => Some(around(layer.place, frame).zoom(window)),
            Role::Title => Some(inside(layer.place, frame, FOCUS).zoom(clip)),
            // Partie d'une carte, l'attente du film s'ouvre dans le cadre, comme une page.
            Role::Film if self.opened().is_some() && self.arriving.role == Role::Film => {
                Some(inside(window, frame, CENTER).zoom(frame))
            }
            Role::Film => None,
        }
    }

    /// Tout le voyage à cette image. La page d'arrivée est la plus proche de la souris, où qu'elle se voie.
    pub(crate) fn layers(&self, pages: Pages, window: &Window) -> Stack {
        let whole = window_frame(window);
        let clip = self.clip(whole);
        let shown = |layer: &Layer, frozen: bool, glass: f32| Shown {
            zoom: self.zoom(layer, clip, whole),
            opacity: layer.fade.value(),
            frozen,
            glass,
        };
        let (leaving, arriving) = (
            shown(&self.leaving, true, self.glass_left),
            shown(&self.arriving, false, 0.0),
        );
        // (rang de ce qu'on voit, rang à la souris, le calque)
        let mut layers = vec![
            (
                self.leaving.role as usize * 2,
                0,
                plane(leaving, pages.leaving).into_any_element(),
            ),
            (1, 1, self.hero(clip).into_any_element()),
            (
                self.arriving.role as usize * 2,
                2,
                plane(arriving, pages.arriving).into_any_element(),
            ),
        ];
        if let Some(strip) = self.flying_strip(whole) {
            layers.push((Role::Film as usize * 2 + 1, 0, strip));
        }
        layers.sort_by_key(|(seen, touched, _)| (*seen, *touched));
        let mut reach: Vec<usize> = (0..layers.len()).collect();
        reach.sort_by_key(|rank| layers[*rank].1);
        stack(layers.into_iter().map(|(_, _, layer)| layer).collect(), &reach)
    }

    /// Le ruban de la fiche, en route vers la barre du lecteur ; sous la fenêtre au départ, il monte de là.
    fn flying_strip(&self, window: Frame) -> Option<AnyElement> {
        let from = self.strip.as_ref()?;
        let to = arrival::strip()?;
        let t = self.t();
        let start = Frame::of(from.bounds);
        let start = Frame {
            y: start.y.clamp(-start.h, window.h),
            ..start
        };
        let place = start.between(Frame::of(to.bounds), t);
        let ribbon = Ribbon::new(from.source.clone())
            .look(RibbonLook::PlayerBox)
            .progress(from.progress * (1.0 - self.t()));
        let boxed = div()
            .absolute()
            .left(px(place.x))
            .top(px(place.y))
            .w(px(place.w))
            .h(px(place.h.max(1.0)))
            .child(ribbon);
        Some(boxed.into_any_element())
    }

    /// La grande image : la boîte où elle se voit, et l'image entière. À ses deux bouts, exactement là où chaque page la
    /// montre : la carte, la scène, l'attente du film. On ne voit jamais deux fois la même image.
    fn image(&self, picture: &Picture) -> (Frame, Frame) {
        let pixels = picture.image.size(0).map(|side| side.0 as f32);
        let pixels = (pixels.width, pixels.height);
        let (frame, t) = (self.frame.now(), self.t());
        if picture.film {
            // Entière dans la fenêtre au départ, entre ses bandes noires ; elle remplit le cadre en chemin.
            let whole = standing(frame, pixels).between(covering(frame, pixels, CENTER), t);
            return (frame, whole);
        }
        let (boxed, whole) = (Frame::of(picture.bounds), Frame::of(picture.whole));
        let scene = Frame::of(picture.scene);
        match self.opened() {
            // Elle tient toute la scène : elle est dans le cadre comme la page.
            Some(_) if boxed.w > scene.w * 0.9 => (frame, inside(scene, frame, FOCUS).show(whole)),
            // Une affiche, à un bord de la scène : la même que sur la carte. Elle en part, posée dessus, et rejoint vite
            // sa place dans la page ; ensuite elles ne font qu'un, voile compris.
            Some(opened) => {
                let card = around(self.card(), frame).show(self.poster);
                let page = inside(scene, frame, FOCUS);
                let joined = (opened / JOINS).min(1.0);
                let joined = joined * joined * (3.0 - 2.0 * joined);
                (
                    card.between(page.show(boxed), joined),
                    covering(card, pixels, CENTER).between(page.show(whole), joined),
                )
            }
            None if self.arriving.role == Role::Film => {
                let window = self.arriving.place;
                (
                    boxed.between(window, t),
                    whole.between(covering(window, pixels, CENTER), t),
                )
            }
            None => (boxed, whole),
        }
    }

    /// Le cadre : son ombre, sa couleur, la grande image du titre.
    fn hero(&self, clip: Frame) -> impl IntoElement + use<> {
        let opacity = self.hero.value();
        let corners = Corners::all(px(self.corners()));
        let lift = self.opened().map_or(0.0, |_| 4.0 * self.t() * (1.0 - self.t()));
        let ground = (self.picture.as_ref()).map_or_else(ambient::ink, |picture| picture.ground);
        let picture = self.picture.as_ref().map(|picture| {
            let (boxed, whole) = self.image(picture);
            (picture.image.clone(), boxed.bounds(), whole.bounds())
        });
        let paint = move |_, (), window: &mut Window, _: &mut App| {
            if opacity <= 0.0 {
                return;
            }
            window.set_scene_fade(Some(SceneFade { opacity, marks: None }));
            window.paint_drop_shadows(clip.bounds(), corners, &[shadow(lift)]);
            window.paint_quad(fill(clip.bounds(), ground).corner_radii(corners));
            if let Some((image, boxed, whole)) = picture {
                let _ = window.paint_image(boxed, whole, corners, image, 0, false);
            }
            window.set_scene_fade(None);
        };
        div()
            .absolute()
            .inset_0()
            .child(canvas(|_, _, _| (), paint).absolute().size_full())
    }

    /// La colonne : elle s'écarte quand le film s'ouvre, elle revient quand il se replie. `None` : elle ne bouge pas.
    pub(crate) fn column(&self, aside: Pixels, window: &Window) -> Option<Shown> {
        let (away, glass) = match (self.leaving.role, self.arriving.role) {
            (_, Role::Film) => (self.t(), self.glass_left),
            (Role::Film, _) => (1.0 - self.t(), 0.0),
            _ => return None,
        };
        Some(Shown {
            zoom: Some(SceneZoom {
                factor: 1.0,
                offset: point(-aside * away, px(0.0)),
                clip: window_frame(window).bounds(),
                hidden: false,
            }),
            opacity: 1.0,
            frozen: false,
            glass,
        })
    }
}

fn shadow(lift: f32) -> BoxShadow {
    let (down, blur, dark) = LIFT;
    BoxShadow {
        color: hsla(0.0, 0.0, 0.0, dark * lift),
        offset: point(px(0.0), px(down * lift)),
        blur_radius: px(blur * lift),
        spread_radius: px(0.0),
        inset: false,
    }
}
