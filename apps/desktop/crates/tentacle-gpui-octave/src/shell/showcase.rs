//! La VITRINE d'Octave (`/dev/octave`, comme `/dev/kit`) : ce qui se juge à l'œil sans serveur ni extension — les
//! ambiances (que seule une extension sert) et les cartes de mix (qu'il faut des semaines d'écoute pour avoir), en
//! sombre et en clair.
use gpui::{Context, IntoElement, Render, Window, div, prelude::*, px};
use tentacle_gpui_kit::{page, route, theme};

use crate::components::heading;
use crate::components::mix_card::mix_card;
use crate::components::mood_card::mood_card;
use crate::components::scene::plain;
use crate::data::extension::Mood;
use crate::data::for_you::Mix;
use crate::data::models::Track;
use crate::data::music::Home;
use crate::data::queries;
use crate::data::search_external::Top;

const MOODS: [(&str, &str, u32, u32); 8] = [
    ("detente", "Détente", 0x2E7A8C, 0x1D4E5E),
    ("concentration", "Concentration", 0x3D52A0, 0x262F66),
    ("soiree", "Soirée", 0xA0306E, 0x5E2048),
    ("sport", "Sport", 0xC0472A, 0x6E2A1A),
    ("melancolie", "Mélancolie", 0x4A4E7A, 0x2C2E4C),
    ("reveil", "Réveil", 0xC88A2A, 0x6E4A16),
    ("mer", "Prendre la mer", 0x2AA6B8, 0x14596A),
    ("tard", "Lire tard", 0x7A6A2A, 0x403814),
];

/// Les mix montrés : leurs pochettes sont celles des derniers titres écoutés du compte de banc.
pub struct Showcase {
    home: tentacle_gpui_kit::engine::Resource<Home>,
}

impl Showcase {
    fn mixes(&self) -> Vec<Mix> {
        let heard: Vec<Track> = self
            .home
            .get()
            .map(|home| home.recently_played.clone())
            .unwrap_or_default();
        let named = [Some("Les Phares"), None, Some("Orchestre de la Presqu'île")];
        let mix = |(rank, artist): (usize, Option<&str>)| Mix {
            id: format!("vitrine-{rank}"),
            artist: artist.map(str::to_owned),
            artist_names: heard
                .iter()
                .skip(rank)
                .map(|track| track.artist_line())
                .take(3)
                .collect(),
            tracks: heard.iter().skip(rank * 2 + 3).chain(&heard).cloned().collect(),
        };
        named.into_iter().enumerate().map(mix).collect()
    }
}

impl Render for Showcase {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let room = f32::from(page::width(window) - page::PAD_LEFT - page::PAD_RIGHT);
        let (third, quarter) = (px((room - 28.0) / 3.0), px((room - 42.0) / 4.0));
        let mixes: Vec<_> = self
            .mixes()
            .iter()
            .map(|mix| mix_card(mix, third, window, cx))
            .collect();
        let moods: Vec<_> = MOODS
            .iter()
            .map(|(id, name, color, shade)| Mood {
                id: (*id).to_owned(),
                name: (*name).to_owned(),
                color: theme::hex(*color),
                shade: theme::hex(*shade),
                artwork_url: None,
            })
            .map(|mood| mood_card(&mood, quarter, window, cx))
            .collect();
        // Le meilleur résultat d'une recherche, que seule une extension de musique départage.
        let heard = self
            .home
            .get()
            .map(|home| home.recently_played.clone())
            .unwrap_or_default();
        let top = heard.first().map(|track| {
            let top = Top::Track(track.clone());
            let card = crate::views::search_top::card(&top, &heard, "search:vitrine", cx);
            div().w(px(room * 0.56)).child(card)
        });
        plain()
            .gap(px(24.0))
            .children(top)
            .child(heading("Mixes"))
            .child(div().flex().gap(px(14.0)).children(mixes))
            .child(heading("Ambiances"))
            .child(div().flex().flex_wrap().gap(px(14.0)).children(moods))
    }
}

/// La route de la vitrine (au lancement, une fois).
pub fn install(cx: &mut gpui::App) {
    route::register(cx, "/dev/octave", |_, _, _, cx| {
        cx.new(|cx| {
            // Les pochettes, les teintes arrivent après elle.
            crate::data::art::observe(cx).detach();
            crate::components::fade::observe(cx).detach();
            Showcase {
                home: tentacle_gpui_kit::engine::Resource::cached(
                    cx,
                    queries::home_key(),
                    queries::FRESH,
                    |view: &mut Showcase| &mut view.home,
                    queries::home,
                ),
            }
        })
        .into()
    });
}
