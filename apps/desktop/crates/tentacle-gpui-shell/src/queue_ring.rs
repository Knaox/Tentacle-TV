//! Le bouton des TRANSFERTS de la barre (`DownloadsNavButton.tsx`) : seulement là où la page des
//! transferts existe ; un lot en file (`bar::queue`, dit par `fiche`) rend le glyphe PLEIN (16) et
//! pose l'anneau de file (`QueueRing.tsx`) : 3 du bord, trait de 2,5, la piste `--gauge-track`,
//! l'arc au dégradé de jauge depuis le haut, dans le sens horaire. Rien n'anime au repos.
//! Écart : l'arc saute d'une valeur à l'autre (CEF le tourne en `--duration-card`).
use std::f32::consts::{FRAC_PI_2, TAU};

use gpui::{App, Background, Bounds, Div, PathBuilder, Pixels, Stateful, Window, canvas, point, prelude::*, px};
use tentacle_gpui_kit::bar;
use tentacle_gpui_kit::icons::Icon;
use tentacle_gpui_kit::{route, theme};

use crate::nav_places::place;
use crate::parts::icon_button_sized;

const STROKE: f32 = 2.5;

pub fn downloads_button(muted: gpui::Rgba, cx: &App) -> Option<Stateful<Div>> {
    // Une session de PROFIL n'a rien de gardé à elle (`offlineSurfaceOf`) : aucun bouton.
    if !route::knows("/downloads", cx) || tentacle_gpui_kit::session::profile_session(cx).is_some() {
        return None;
    }
    let lot = bar::queue(cx);
    let button = match lot {
        Some(_) => icon_button_sized("nav-downloads", Icon::DownloadSimpleFill, muted, 16.0),
        None => icon_button_sized("nav-downloads", Icon::DownloadSimple, muted, 20.0),
    };
    Some(
        button
            .tooltip(tentacle_gpui_kit::cards::tip::text(tentacle_gpui_kit::i18n::tr(
                "nav:downloads",
            )))
            .child(place("nav-downloads"))
            .when_some(lot, |button, ratio| button.child(ring(ratio)))
            .on_click(|_, _, cx| route::navigate("/downloads", cx)),
    )
}

/// L'anneau, dessiné dans sa boîte (34 sur un bouton de 40).
fn ring(ratio: f32) -> impl IntoElement {
    canvas(
        |_, _, _| {},
        move |bounds: Bounds<Pixels>, _, window: &mut Window, _| {
            let p = theme::palette();
            arc(window, bounds, 0.0, 1.0, p.gauge_track.into());
            if ratio > 0.0 {
                arc(window, bounds, 0.0, ratio, theme::gauge_gradient());
            }
        },
    )
    .absolute()
    .top(px(3.0))
    .left(px(3.0))
    .right(px(3.0))
    .bottom(px(3.0))
}

/// Un arc de `from` à `to` (fractions de tour, 0 en haut), au bord intérieur de la boîte.
fn arc(window: &mut Window, bounds: Bounds<Pixels>, from: f32, to: f32, paint: Background) {
    let center = bounds.center();
    let radius = f32::from(bounds.size.width.min(bounds.size.height)) / 2.0 - STROKE / 2.0;
    let steps = (((to - from) * 96.0).ceil() as usize).max(2);
    let mut path = PathBuilder::stroke(px(STROKE));
    for step in 0..=steps {
        let turn = from + (to - from) * step as f32 / steps as f32;
        let angle = turn * TAU - FRAC_PI_2;
        let at = point(center.x + px(radius * angle.cos()), center.y + px(radius * angle.sin()));
        if step == 0 {
            path.move_to(at);
        } else {
            path.line_to(at);
        }
    }
    if let Ok(path) = path.build() {
        window.paint_path(path, paint);
    }
}
