//! L'HÔTE : un calque de racine, au-dessus des pages, des panneaux, des modales et du lecteur. À chaque rendu il
//! demande leurs avis aux sources, choisit (`pile`), et range : un avis arrive en glissant d'en haut, les autres
//! s'écartent, il repart plus vite qu'il n'est venu. Au repos, aucune image n'est demandée.
use std::cell::Cell;
use std::rc::Rc;
use std::time::Instant;

use gpui::{
    AnyElement, App, AppContext, Bounds, Context, Entity, Global, IntoElement, Pixels, Render, Window, canvas, div,
    prelude::*, px,
};

use super::live::{ENTER, Lives, travel};
use super::{Notice, Stage, card};
use crate::bar::{self, BarAction};
use crate::route::{self, Chrome};
use crate::theme::{self, Scope, scoped};
use crate::{bench, layers, motion, page};

/// Ce qui sépare le premier du haut.
const TOP: f32 = 14.0;
/// Le bord droit de la page : la barre de défilement, et un peu d'air.
const RIGHT: f32 = 22.0;
/// Le bord droit de l'en-tête du lecteur, et sa rangée (`chrome::tokens`) : sous elle, quand son coin est pris.
const FILM_RIGHT: f32 = 28.0;
const FILM_HEAD: f32 = 60.0;
/// La discussion ouverte tient le bord droit : à côté d'elle.
const FILM_CHAT: f32 = 340.0 + 12.0;

type Source = Rc<dyn Fn(Stage, &mut Window, &mut App) -> Vec<Notice>>;

struct Host {
    sources: Vec<Source>,
    lives: Lives,
}

struct Handle(Entity<Host>);

impl Global for Handle {}

thread_local! {
    /// Le coin haut droit du film est pris (les visages du groupe).
    static CORNER: Cell<bool> = const { Cell::new(false) };
}

/// Le lecteur, ou ce qu'on y pose, occupe le coin où viennent les avis : ils passent dessous. À dire à chaque rendu.
pub fn film_corner_taken(taken: bool, cx: &mut App) {
    if CORNER.replace(taken) != taken {
        changed(cx);
    }
}

pub(super) fn install(cx: &mut App) {
    let host = cx.new(|_| Host {
        sources: Vec::new(),
        lives: Lives::default(),
    });
    cx.set_global(Handle(host.clone()));
    layers::register(cx, layers::TOAST, move |_, _| Some(host.clone().into_any_element()));
}

/// Pose une source : ce qu'elle a à dire, à chaque rendu de l'hôte. Une fois, à l'installation de sa zone.
pub fn source(cx: &mut App, said: impl Fn(Stage, &mut Window, &mut App) -> Vec<Notice> + 'static) {
    let host = cx.global::<Handle>().0.clone();
    host.update(cx, |host, _| host.sources.push(Rc::new(said)));
}

/// Une source a du neuf : l'hôte se redessine.
pub fn changed(cx: &mut App) {
    if let Some(handle) = cx.try_global::<Handle>() {
        let host = handle.0.entity_id();
        cx.notify(host);
    }
}

impl Render for Host {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let chrome = route::chrome(cx);
        let stage = if chrome == Chrome::Stage {
            Stage::Film
        } else {
            Stage::Page
        };
        let sources = self.sources.clone();
        let said: Vec<Notice> = sources.iter().flat_map(|source| source(stage, window, cx)).collect();
        let now = Instant::now();
        self.lives.follow(said, now);
        if self.lives.live.is_empty() {
            return div();
        }
        if self.lives.settle(now) {
            window.request_animation_frame();
        }
        // À droite ; une page seule dans la fenêtre a ses boutons aux deux coins : au milieu.
        let film = stage == Stage::Film;
        let centered = !film && chrome != Chrome::Shell;
        let chat = film && bar::is_open(BarAction::GroupChat, cx);
        let head = motion::transition(
            "notice-head",
            film && CORNER.get() && !chat,
            ENTER,
            theme::ease_out_css(),
            window,
            cx,
        );
        let right = match stage {
            Stage::Film if chat => FILM_RIGHT + FILM_CHAT,
            Stage::Film => FILM_RIGHT,
            Stage::Page if centered => 16.0,
            Stage::Page => RIGHT,
        };
        let top = match stage {
            Stage::Film if window.is_fullscreen() => 24.0 + FILM_HEAD * head,
            Stage::Film => f32::from(theme::BAND_HEIGHT).max(24.0) + FILM_HEAD * head,
            Stage::Page => f32::from(if centered {
                page::lights(window).height
            } else {
                page::place().top
            })
            .max(TOP),
        };
        let me = cx.entity().downgrade();
        let rows: Vec<AnyElement> = self
            .lives
            .live
            .iter()
            .map(|live| {
                let (opacity, offset) = travel(live, now);
                let key = live.notice.key.clone();
                let (sized, measured) = (me.clone(), live.height);
                let probe = canvas(
                    move |bounds: Bounds<Pixels>, _, cx| {
                        let height = bounds.size.height.round();
                        if measured != Some(height) {
                            // Hors du dessin : une vue prévenue pendant sa mise en place ne se redessine pas.
                            let (sized, key) = (sized.clone(), key.clone());
                            cx.defer(move |cx| {
                                sized
                                    .update(cx, |host, cx| {
                                        if let Some(live) =
                                            host.lives.live.iter_mut().find(|live| live.notice.key == key)
                                        {
                                            // Une première mesure : c'est maintenant qu'il paraît.
                                            if live.height.is_none() {
                                                live.born = Instant::now();
                                            }
                                            live.height = Some(height);
                                            cx.notify();
                                        }
                                    })
                                    .ok();
                            });
                        }
                    },
                    |_, (), _, _| {},
                )
                .absolute()
                .inset_0();
                let hover = live.notice.hover.clone();
                let leaving = live.leaving.is_some();
                let drawn = card::draw(&live.notice, stage, window, cx)
                    .child(probe)
                    .children(bench::probe(format!("notice.{}", live.notice.key)))
                    .on_hover(move |hovered, _, cx| {
                        if let Some(hover) = hover.as_ref().filter(|_| !leaving) {
                            hover(*hovered, cx);
                            changed(cx);
                        }
                    });
                div()
                    .absolute()
                    .top(px(live.y.unwrap_or(0.0) + offset))
                    .left_0()
                    .right_0()
                    .flex()
                    .when(centered, |row| row.justify_center())
                    .when(!centered, |row| row.justify_end())
                    .opacity(opacity)
                    .child(drawn)
                    .into_any_element()
            })
            .collect();
        let row = move || div().absolute().inset_0().children(rows);
        div()
            .absolute()
            .top(px(top))
            .left(px(16.0) + if centered || film { px(0.0) } else { page::place().left })
            .right(px(right))
            .h(px(0.0))
            .child(match stage {
                Stage::Film => scoped(Scope::Video, row).into_any_element(),
                Stage::Page => row().into_any_element(),
            })
    }
}
