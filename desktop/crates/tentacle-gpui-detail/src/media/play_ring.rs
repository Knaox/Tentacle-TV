//! L'ANNEAU de « Reprendre » — `ProgressRing` de `DetailPlayButton.tsx` : dans la case de 32 du bouton
//! Lecture, un cercle de rayon 14 (trait 2,5) — la piste à 30 % de l'encre, puis l'avancement depuis
//! midi, bouts arrondis ; le triangle passe alors de 20 à 14. Hors reprise : le triangle seul.
use gpui::{App, Bounds, Div, Pixels, Rgba, Window, canvas, div, point, prelude::*, px};
use tentacle_gpui_kit::{Icon, icon};

const BOX: f32 = 32.0;
const RADIUS: f32 = 14.0;
const STROKE: f32 = 2.5;

/// Les points d'un arc de `turn` tour depuis midi, dans le sens des aiguilles.
fn arc(center: gpui::Point<Pixels>, turn: f32) -> Vec<gpui::Point<Pixels>> {
    let steps = ((turn * 96.0).ceil() as usize).max(2);
    (0..=steps)
        .map(|k| {
            let angle = std::f32::consts::TAU * turn * k as f32 / steps as f32 - std::f32::consts::FRAC_PI_2;
            point(center.x + px(RADIUS * angle.cos()), center.y + px(RADIUS * angle.sin()))
        })
        .collect()
}

/// Un disque du diamètre du trait, centré sur `at`.
fn dot(at: gpui::Point<Pixels>) -> Vec<gpui::Point<Pixels>> {
    (0..16)
        .map(|k| {
            let angle = std::f32::consts::TAU * k as f32 / 16.0;
            point(
                at.x + px(STROKE / 2.0 * angle.cos()),
                at.y + px(STROKE / 2.0 * angle.sin()),
            )
        })
        .collect()
}

/// La case de 32 : l'anneau (`progress` de 0 à 1) s'il y a une reprise, et le triangle.
pub fn play_glyph(progress: Option<f32>, ink: Rgba) -> Div {
    let ring = progress.map(|progress| {
        canvas(
            |_, _, _| (),
            move |bounds: Bounds<Pixels>, _, window: &mut Window, _: &mut App| {
                let center = bounds.center();
                let mut track = gpui::PathBuilder::stroke(px(STROKE));
                track.add_polygon(&arc(center, 1.0), true);
                if let Ok(path) = track.build() {
                    window.paint_path(path, Rgba { a: ink.a * 0.3, ..ink });
                }
                let shown = progress.clamp(0.0, 1.0);
                if shown > 0.0 {
                    let points = arc(center, shown);
                    let mut paint = gpui::PathBuilder::stroke(px(STROKE));
                    paint.add_polygon(&points, false);
                    if let Ok(path) = paint.build() {
                        window.paint_path(path, ink);
                    }
                    // `strokeLinecap="round"` : GPUI ne réexporte pas les bouts de lyon — deux disques.
                    for end in [points[0], points[points.len() - 1]] {
                        let mut cap = gpui::PathBuilder::fill();
                        cap.add_polygon(&dot(end), true);
                        if let Ok(path) = cap.build() {
                            window.paint_path(path, ink);
                        }
                    }
                }
            },
        )
        .absolute()
        .inset_0()
    });
    div()
        .relative()
        .size(px(BOX))
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .children(ring)
        .child(icon(
            Icon::PlayFill,
            px(if progress.is_some() { 14.0 } else { 20.0 }),
            ink,
        ))
}
