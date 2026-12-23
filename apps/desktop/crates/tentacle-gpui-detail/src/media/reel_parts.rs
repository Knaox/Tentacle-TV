//! Ce qui entoure le ruban d'un film : la bulle qui montre la scène sous le pointeur, et la ligne des
//! chapitres.
use gpui::{Context, Div, SharedString, div, prelude::*, px, size};
use tentacle_gpui_kit::bench;
use tentacle_gpui_kit::images::{ImageBox, Placeholder, image_id};
use tentacle_gpui_kit::theme::{self, WEIGHT_650, WEIGHT_MEDIUM, WEIGHT_SEMIBOLD};

use super::facts::clock;
use super::reel::ReelView;
use super::reel_data::Chapter;

/// La bulle : sa largeur, sa hauteur d'image, l'écart au ruban.
const PEEK: (f32, f32) = (240.0, 135.0);
const PEEK_GAP: f32 = 12.0;
const PEEK_LABEL: f32 = 32.0;
/// La place qu'il faut à un nom de chapitre.
const CHAPTER_ROOM: f32 = 92.0;

/// Les chapitres qui ont la place de s'écrire : `(rang, début, largeur)` en parts du ruban. Un nom trop
/// serré se tait, son cran reste dans le ruban. PUR.
fn shown_chapters(starts: &[f32], width: f32) -> Vec<(usize, f32, f32)> {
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
fn peek_left(at: f32, width: f32) -> f32 {
    (at * width - PEEK.0 / 2.0).clamp(0.0, (width - PEEK.0).max(0.0))
}

impl ReelView {
    /// La bulle : la scène, puis l'instant.
    pub(super) fn peek(&self, at: f32, width: f32) -> Div {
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

    pub(super) fn chapters(
        &self,
        starts: &[f32],
        names: &[Chapter],
        width: f32,
        cx: &mut Context<Self>,
    ) -> Option<Div> {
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
