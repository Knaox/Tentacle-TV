//! La VITRINE d'Octave (`/dev/octave`, comme `/dev/kit`) : ce qui se juge à l'œil sans serveur ni extension — les
//! cartes d'ambiance (que seule une extension sert d'ordinaire), une mosaïque de playlist, et la mer du lecteur
//! « En cours » à la taille d'une fenêtre. Au banc : `{"op":"go","route":"/dev/octave"}`, `shot`, en sombre ET en
//! clair (`{"op":"theme","mode":"light"}`). Née de M-20 et M-21 (vague 4M) : les coins carrés des cartes et les
//! bords des lueurs de la mer ne se voyaient qu'avec une extension de musique et un titre en lecture.

use gpui::{Context, IntoElement, Render, Rgba, Window, div, prelude::*, px};
use tentacle_gpui_kit::{route, theme};

use super::ocean::Ocean;
use crate::components::artwork::playlist_artwork;
use crate::components::mood_card::mood_card;
use crate::data::extension::Mood;
use crate::player::energy;
use crate::theme as oc;

/// Les six ambiances de la capture de Damien (teintes proches de celles que sert l'extension).
const MOODS: [(&str, &str, u32, u32); 6] = [
    ("detente", "Détente", 0x2E7A8C, 0x1D4E5E),
    ("concentration", "Concentration", 0x3D52A0, 0x262F66),
    ("soiree", "Soirée", 0xA0306E, 0x5E2048),
    ("sport", "Sport", 0xC0472A, 0x6E2A1A),
    ("melancolie", "Mélancolie", 0x4A4E7A, 0x2C2E4C),
    ("reveil", "Réveil", 0xC88A2A, 0x6E4A16),
];

pub struct Showcase {
    ocean: Ocean,
}

fn mood(&(id, name, color, shade): &(&str, &str, u32, u32)) -> Mood {
    Mood {
        id: id.to_owned(),
        name: name.to_owned(),
        color: theme::hex(color),
        shade: theme::hex(shade),
        artwork_url: None,
    }
}

impl Render for Showcase {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let oc = oc::palette();
        let cards: Vec<_> = MOODS
            .iter()
            .map(|m| mood_card(&mood(m), px(200.0), window, cx))
            .collect();
        let urls: Vec<String> = (1..=4).map(|n| format!("/api/music/artwork/vitrine-{n}")).collect();
        let mosaic = playlist_artwork(
            "octave-vitrine-mosaic",
            &urls,
            px(184.0),
            px(184.0),
            oc::RADIUS_ART,
            "Vitrine",
            cx,
        );
        // La teinte d'une pochette chaude, comme celle de la capture 5.
        let tint = Some(Rgba {
            r: 0.36,
            g: 0.46,
            b: 0.72,
            a: 1.0,
        });
        let sea = self.ocean.element(tint, false, false, energy::NEUTRAL, window, cx);
        div()
            .id("octave-vitrine")
            .size_full()
            .overflow_y_scroll()
            .bg(oc.ink)
            .p_6()
            .flex()
            .flex_col()
            .gap_6()
            .child(div().flex().flex_wrap().gap_2().children(cards))
            .child(div().flex().gap_6().child(mosaic))
            .child(
                // La scène du lecteur « En cours » à la taille d'une fenêtre (sa mer, sa lueur, ses reflets).
                div()
                    .relative()
                    .w_full()
                    .h(px(720.0))
                    .rounded(oc::RADIUS_ART)
                    .bg(oc.ink)
                    .child(sea),
            )
    }
}

/// La route de la vitrine (au lancement, une fois).
pub fn install(cx: &mut gpui::App) {
    route::register(cx, "/dev/octave", |_, _, _, cx| {
        cx.new(|_| Showcase {
            ocean: Ocean::default(),
        })
        .into()
    });
}
