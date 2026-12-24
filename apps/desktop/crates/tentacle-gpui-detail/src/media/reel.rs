//! LE FILM EN COULEURS : son ruban en grand et ses chapitres. Survoler montre la scène, cliquer y lance la
//! lecture. Une vue à elle : le pointeur qui la parcourt ne redessine que ce qu'il faut.
//!
//! Chapitres et planches ne se demandent qu'une fois le ruban À L'ÉCRAN ; les planches ne se lisent que
//! tant que la page est là (`ribbon::complete`, la tâche gardée).
use std::cell::Cell;
use std::rc::Rc;

use gpui::{
    App, Bounds, Context, IntoElement, MouseMoveEvent, Pixels, Render, Task, Window, canvas, div, point, prelude::*, px,
};
use tentacle_client::PlaybackTrickplayFrame;
use tentacle_gpui_kit::engine::{self, Resource};
use tentacle_gpui_kit::ribbon::{self, Ribbon, RibbonLook, RibbonSource};
use tentacle_gpui_kit::theme;
use tentacle_gpui_kit::{arrival, bench, route};

use super::reel_data::{self, ReelData};
use super::reel_motion::{Rise, painted};
use super::versions::watch_path_at;

/// Ce que la fiche dit de son titre.
#[derive(Clone, Debug, PartialEq)]
pub struct Subject {
    pub item_id: String,
    /// La version choisie : ses planches, et ce que lance un clic.
    pub version: Option<String>,
    /// L'image dont le ruban tire ses couleurs tant que les planches ne sont pas lues.
    pub picture: Option<String>,
    /// Ce que la bulle montre sans planche.
    pub still: Option<String>,
    pub seconds: f64,
    pub progress: Option<f32>,
}

pub struct ReelView {
    pub(super) subject: Subject,
    data: Resource<ReelData>,
    asked: bool,
    reading: Option<Task<bool>>,
    /// La part du film sous le pointeur, et la case de planche de cet instant.
    hover: Option<f32>,
    pub(super) frame: Option<(i64, Option<PlaybackTrickplayFrame>)>,
    place: Rc<Cell<Option<Bounds<Pixels>>>>,
    /// Ses tranches se soulèvent sous le pointeur : où, et de combien.
    rise: Rise,
}

impl ReelView {
    pub fn new(subject: Subject) -> Self {
        Self {
            subject,
            data: Resource::idle(),
            asked: false,
            reading: None,
            hover: None,
            frame: None,
            place: Rc::default(),
            rise: Rise::default(),
        }
    }

    /// Le titre a changé d'avancement ou de version.
    pub fn update(&mut self, subject: Subject, cx: &mut Context<Self>) {
        if self.subject == subject {
            return;
        }
        if self.subject.version != subject.version {
            (self.asked, self.reading, self.frame) = (false, None, None);
        }
        self.subject = subject;
        cx.notify();
    }

    fn source(&self) -> RibbonSource {
        RibbonSource::new(&self.subject.item_id, self.subject.picture.as_deref())
    }

    /// Le ruban vient d'entrer à l'écran.
    fn seen(&mut self, cx: &mut Context<Self>) {
        if self.asked {
            return;
        }
        self.asked = true;
        let (item_id, version) = (self.subject.item_id.clone(), self.subject.version.clone());
        self.data = Resource::load(
            cx,
            |view| &mut view.data,
            move |client| reel_data::load(client, item_id, version),
        );
    }

    /// Les planches connues : le ruban les lit, une à une, après ce qui est à l'écran.
    fn read_sheets(&mut self, cx: &mut Context<Self>) {
        if self.reading.is_some() {
            return;
        }
        let Some(sheets) = self.data.get().and_then(|data| data.sheets.clone()) else {
            return;
        };
        self.reading = Some(ribbon::complete(&self.source(), sheets.urls, sheets.grid, cx));
    }

    pub(super) fn seconds(&self) -> f64 {
        let known = self.data.get().map_or(0.0, |data| data.seconds);
        if known > 0.0 { known } else { self.subject.seconds }
    }

    fn point(&mut self, x: Pixels, cx: &mut Context<Self>) {
        let Some(place) = self.place.get().filter(|place| place.size.width > px(0.0)) else {
            return;
        };
        let at = ((x - place.left()) / place.size.width).clamp(0.0, 1.0);
        if self.hover == Some(at) {
            return;
        }
        self.hover = Some(at);
        self.ask_frame(at, cx);
        cx.notify();
    }

    /// La case de l'instant pointé : une demande par vignette, une réponse dépassée s'écarte.
    fn ask_frame(&mut self, at: f32, cx: &mut Context<Self>) {
        let Some(sheets) = self.data.get().and_then(|data| data.sheets.as_ref()) else {
            return;
        };
        let count = f64::from(sheets.grid.count.max(1));
        let cell = (f64::from(at) * count).floor().min(count - 1.0) as i64;
        if self.frame.as_ref().is_some_and(|(known, _)| *known == cell) {
            return;
        }
        // En attendant, la vignette d'avant reste : jamais un trou sous le pointeur.
        let before = self.frame.take().and_then(|(_, frame)| frame);
        self.frame = Some((cell, before));
        let seconds = (cell as f64 + 0.5) / count * self.seconds();
        let (item_id, selection) = (self.subject.item_id.clone(), sheets.selection.clone());
        let client = engine::client(cx);
        cx.spawn(async move |view, cx| {
            let found = reel_data::frame(client, item_id, selection, seconds).await;
            let _ = view.update(cx, |view, cx| {
                if let Some((known, frame)) = view.frame.as_mut()
                    && *known == cell
                {
                    *frame = found;
                    cx.notify();
                }
            });
        })
        .detach();
    }

    pub(super) fn open_at(&self, share: f64, cx: &mut App) {
        let path = watch_path_at(
            &self.subject.item_id,
            self.subject.version.as_deref(),
            share * self.seconds(),
        );
        route::navigate(path.as_str(), cx);
    }
}

impl Render for ReelView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        self.read_sheets(cx);
        let width = self.place.get().map_or(0.0, |place| f32::from(place.size.width));
        let total = self.seconds().max(1.0);
        let chapters = self.data.get().map(|data| data.chapters.clone()).unwrap_or_default();
        let starts: Vec<f32> = (chapters.iter())
            .map(|chapter| (chapter.seconds / total) as f32)
            .collect();
        let probe = {
            let (place, asked, view) = (self.place.clone(), self.asked, cx.weak_entity());
            let height = window.viewport_size().height;
            let (source, progress) = (self.source(), self.subject.progress.unwrap_or_default());
            canvas(
                move |bounds, window, cx| {
                    // « Lire » : ce ruban devient celui du lecteur.
                    arrival::show_strip(arrival::Strip {
                        source: source.clone(),
                        bounds,
                        progress,
                    });
                    if !asked {
                        let screen = Bounds::new(point(px(0.0), px(0.0)), window.viewport_size());
                        tentacle_gpui_kit::carry::bound(bounds, screen, window);
                    }
                    let moved = place.get().is_none_or(|known| known.size != bounds.size);
                    place.set(Some(bounds));
                    let on_screen = bounds.top() < height && bounds.bottom() > px(0.0);
                    if moved || (!asked && on_screen) {
                        view.update(cx, |view, cx| {
                            if on_screen {
                                view.seen(cx);
                            }
                            cx.notify();
                        })
                        .ok();
                    }
                },
                |_, _, _, _| {},
            )
            .absolute()
            .inset_0()
            .size_full()
        };
        let mut ribbon = Ribbon::new(self.source()).look(RibbonLook::Full);
        // Le premier chapitre commence avec le film : pas de cran au bord.
        let notches: Vec<f32> = starts.iter().copied().filter(|start| *start > 0.002).collect();
        ribbon = ribbon
            .chapters(&notches)
            .raised(self.rise.advance(self.hover, window, cx));
        if let Some(progress) = self.subject.progress {
            ribbon = ribbon.progress(progress);
        }
        let names = self.chapters(&starts, &chapters, width, cx);
        div()
            .w_full()
            .child(
                div()
                    .id("detail.reel")
                    .relative()
                    .children(bench::probe("detail.reel"))
                    .w_full()
                    .cursor_pointer()
                    .on_mouse_move(cx.listener(|view, event: &MouseMoveEvent, _, cx| view.point(event.position.x, cx)))
                    .on_hover(cx.listener(|view, hovered: &bool, _, cx| {
                        if !hovered && view.hover.take().is_some() {
                            cx.notify();
                        }
                    }))
                    .on_click(cx.listener(|view, _, _, cx| {
                        if let Some(at) = view.hover {
                            view.open_at(f64::from(at), cx);
                        }
                    }))
                    .child(probe)
                    .child(painted(&self.subject.item_id, ribbon))
                    .children(self.hover.map(|at| {
                        let p = theme::palette();
                        div()
                            .absolute()
                            .top(px(-4.0))
                            .bottom(px(-4.0))
                            .left(px(at * width - 1.0))
                            .w(px(2.0))
                            .rounded(px(1.0))
                            .bg(p.accent)
                    }))
                    .children(self.hover.map(|at| self.peek(at, width))),
            )
            .children(names)
    }
}
