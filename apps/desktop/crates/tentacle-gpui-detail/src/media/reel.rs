//! LE FILM EN COULEURS : son ruban en grand et ses chapitres. Survoler montre la scène, cliquer y lance la
//! lecture. Une vue à elle : le pointeur qui la parcourt ne redessine que ce qu'il faut.
//!
//! Chapitres et planches ne se demandent qu'une fois le ruban À L'ÉCRAN ; les planches ne se lisent que
//! tant que la page est là (`ribbon::complete`, la tâche gardée).
use std::cell::Cell;
use std::rc::Rc;

use gpui::{
    App, Bounds, Context, Div, IntoElement, MouseMoveEvent, Pixels, Render, SharedString, Task, Window, canvas, div,
    prelude::*, px, size,
};
use tentacle_client::PlaybackTrickplayFrame;
use tentacle_gpui_kit::engine::{self, Resource};
use tentacle_gpui_kit::images::{ImageBox, Placeholder, image_id};
use tentacle_gpui_kit::ribbon::{self, Ribbon, RibbonLook, RibbonSource};
use tentacle_gpui_kit::theme::{self, WEIGHT_650, WEIGHT_MEDIUM, WEIGHT_SEMIBOLD};
use tentacle_gpui_kit::{bench, route};

use super::facts::clock;
use super::reel_data::{self, Chapter, ReelData};
use super::versions::watch_path_at;

/// La bulle : sa largeur, sa hauteur d'image, l'écart au ruban.
const PEEK: (f32, f32) = (240.0, 135.0);
const PEEK_GAP: f32 = 12.0;
const PEEK_LABEL: f32 = 32.0;
/// La place qu'il faut à un nom de chapitre.
const CHAPTER_ROOM: f32 = 92.0;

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
    subject: Subject,
    data: Resource<ReelData>,
    asked: bool,
    reading: Option<Task<bool>>,
    /// La part du film sous le pointeur, et la case de planche de cet instant.
    hover: Option<f32>,
    frame: Option<(i64, Option<PlaybackTrickplayFrame>)>,
    place: Rc<Cell<Option<Bounds<Pixels>>>>,
}

/// Les chapitres qui ont la place de s'écrire : `(rang, début, largeur)` en parts du ruban. Un nom trop
/// serré se tait, son cran reste dans le ruban. PUR.
pub fn shown_chapters(starts: &[f32], width: f32) -> Vec<(usize, f32, f32)> {
    let mut kept: Vec<(usize, f32)> = Vec::new();
    for (rank, start) in starts.iter().enumerate() {
        let room = (kept.last()).is_none_or(|(_, last)| (start - last) * width >= CHAPTER_ROOM);
        if room && (1.0 - start) * width >= CHAPTER_ROOM {
            kept.push((rank, *start));
        }
    }
    let ends = kept.iter().skip(1).map(|(_, start)| *start).chain([1.0]);
    let ends: Vec<f32> = ends.collect();
    (kept.iter().zip(ends))
        .map(|((rank, start), end)| (*rank, *start, end - start))
        .collect()
}

/// Où poser le bord gauche de la bulle pour qu'elle reste dans le ruban. PUR.
pub fn peek_left(at: f32, width: f32) -> f32 {
    (at * width - PEEK.0 / 2.0).clamp(0.0, (width - PEEK.0).max(0.0))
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

    fn seconds(&self) -> f64 {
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

    fn open_at(&self, share: f64, cx: &mut App) {
        let path = watch_path_at(
            &self.subject.item_id,
            self.subject.version.as_deref(),
            share * self.seconds(),
        );
        route::navigate(path.as_str(), cx);
    }

    /// La bulle : la scène, puis l'instant.
    fn peek(&self, at: f32, width: f32) -> Div {
        let p = theme::palette();
        let (w, h) = PEEK;
        let frame = self.frame.as_ref().and_then(|(_, frame)| frame.as_ref());
        let picture = match frame.filter(|frame| frame.width > 0.0 && frame.height > 0.0) {
            Some(frame) => {
                let (columns, rows) = (frame.sheet_width / frame.width, frame.sheet_height / frame.height);
                let (col, row) = (frame.x / frame.width, frame.y / frame.height);
                ImageBox::new(image_id(format!("reel-{}", frame.url)), Some(frame.url.clone()))
                    // La planche se décode à la moitié de sa taille montrée : quatre fois moins de mémoire.
                    .display_size(size(px(w * 0.6), px(h * 0.6)))
                    .cell(
                        columns.round() as f32,
                        rows.round() as f32,
                        col.round() as f32,
                        row.round() as f32,
                    )
            }
            None => ImageBox::new("reel-still", self.subject.still.clone()).display_size(size(px(w), px(h))),
        };
        let radius = px(12.0);
        div()
            .absolute()
            .left(px(peek_left(at, width)))
            .top(px(-(h + PEEK_LABEL + PEEK_GAP)))
            .w(px(w))
            .rounded(radius)
            .bg(p.surface_3)
            .shadow(theme::shadow_dropdown())
            .child(
                div().w(px(w)).h(px(h)).child(
                    picture
                        .placeholder(Placeholder::Color(p.surface_2))
                        .corners(gpui::Corners {
                            top_left: radius,
                            top_right: radius,
                            ..Default::default()
                        })
                        .eager(),
                ),
            )
            .child(
                div()
                    .h(px(PEEK_LABEL))
                    .px(px(12.0))
                    .flex()
                    .items_center()
                    .text_size(px(13.0))
                    .font_weight(WEIGHT_650)
                    .text_color(p.text_primary)
                    .child(clock(f64::from(at) * self.seconds())),
            )
    }

    fn chapters(&self, starts: &[f32], names: &[Chapter], width: f32, cx: &mut Context<Self>) -> Option<Div> {
        let shown = shown_chapters(starts, width);
        if shown.is_empty() {
            return None;
        }
        let p = theme::palette();
        let row = shown.into_iter().map(|(rank, start, share)| {
            let chapter = &names[rank];
            let seconds = chapter.seconds;
            let id = SharedString::from(format!("detail.chapter.{rank}"));
            div()
                .id(id.clone())
                .group(id.clone())
                .children(bench::probe(id.clone()))
                .absolute()
                .top_0()
                .left(gpui::relative(start))
                .w(gpui::relative(share))
                .h(px(41.0))
                .pl(px(10.0))
                .pr(px(12.0))
                .border_l_1()
                .border_color(p.border_subtle)
                .text_size(px(13.0))
                .line_height(px(19.5))
                .font_weight(WEIGHT_MEDIUM)
                .text_color(p.text_tertiary)
                .cursor_pointer()
                .child(
                    div()
                        .truncate()
                        .font_weight(WEIGHT_SEMIBOLD)
                        .text_color(p.text_primary)
                        .group_hover(id, move |style| style.text_color(p.accent))
                        .child(chapter.name.clone()),
                )
                .child(clock(seconds))
                .on_click(cx.listener(move |view, _, _, cx| {
                    let total = view.seconds().max(1.0);
                    view.open_at(seconds / total, cx);
                }))
        });
        Some(div().relative().mt(px(10.0)).w_full().h(px(41.0)).children(row))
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
            canvas(
                move |bounds, _, cx| {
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
        ribbon = ribbon.chapters(&notches);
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
                    .child(ribbon)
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_chapter_without_room_keeps_quiet() {
        // Cinq chapitres égaux sur 1140 points : tous.
        let even = [0.0, 0.2, 0.4, 0.6, 0.8];
        assert_eq!(shown_chapters(&even, 1140.0).len(), 5);
        assert_eq!(shown_chapters(&even, 1140.0)[1], (1, 0.2, 0.2));
        // Trente chapitres : ceux qui tiennent, et leurs parts couvrent toute la largeur.
        let many: Vec<f32> = (0..30).map(|n| n as f32 / 30.0).collect();
        let shown = shown_chapters(&many, 1140.0);
        assert!(
            shown.len() < 13
                && shown
                    .windows(2)
                    .all(|pair| (pair[1].1 - pair[0].1) * 1140.0 >= CHAPTER_ROOM)
        );
        assert!((shown.iter().map(|(_, _, share)| share).sum::<f32>() - 1.0).abs() < 1e-4);
        assert!(shown_chapters(&even, 60.0).is_empty());
    }

    #[test]
    fn the_bubble_stays_over_the_ribbon() {
        assert_eq!((peek_left(0.0, 1000.0), peek_left(1.0, 1000.0)), (0.0, 760.0));
        assert_eq!((peek_left(0.5, 1000.0), peek_left(0.9, 100.0)), (380.0, 0.0));
    }
}
