//! L'accueil d'Octave : le mot d'accueil et le titre en cours en grand, les mix du jour, les écoutés récemment,
//! les albums du moment, les ambiances de l'extension, les nouveautés de la bibliothèque, « parce que vous avez
//! écouté », les artistes du moment, les plus écoutés, vos playlists. Une demande (l'accueil du cœur, gardée en
//! cache). Chaque étagère tient en rangées pleines.

use gpui::{AnyElement, Context, Entity, IntoElement, Render, SharedString, Window, div, prelude::*, px};
use tentacle_gpui_kit::engine::{Loadable, Resource};
use tentacle_gpui_kit::{components, route, t, theme};

use super::home_parts::{greeting, quick_picks, shelf, shelf_said};
use crate::components::cards::{CardItem, card_grid, columns_for};
use crate::components::display;
use crate::components::hover::HoverTrack;
use crate::components::mix_card::mix_card;
use crate::components::mood_card::mood_card;
use crate::components::scene::{below, content_width, plain, scene};
use crate::components::track_list::{ListShape, track_list};
use crate::components::track_row::RowShape;
use crate::data::extension::Mood;
use crate::data::for_you::Mix;
use crate::data::models::Album;
use crate::data::music::Home;
use crate::data::queries;
use crate::paths;

/// L'écart entre deux grandes cartes (`.three`, `.four`).
const GAP: f32 = 14.0;

pub struct HomeView {
    home: Resource<Home>,
    /// Les ambiances de l'extension de musique de la séance (`HomeMoodsSlot`) ; aucune sans elle.
    moods: Resource<Vec<Mood>>,
    width: f32,
    pub(super) hover: HoverTrack,
    resume: Entity<super::resume_card::ResumeCard>,
    resume_shown: bool,
    /// Les ambiances ont été demandées séance posée (sinon on les redemande quand elle l'est).
    moods_settled: bool,
    _player: gpui::Subscription,
    _session: gpui::Subscription,
}

impl HomeView {
    /// « Réessayer » : redemande, en gardant l'échec affiché jusqu'à la réponse (`refetch`).
    fn retry(&mut self, cx: &mut Context<Self>) {
        self.home.reload(cx, |view| &mut view.home, queries::home);
    }

    pub fn new(cx: &mut Context<Self>) -> Self {
        greeting::ask(cx);
        let player = crate::player::runtime::get(cx);
        let lang = tentacle_gpui_kit::i18n::current_lang().code();
        let settled = queries::session_settled(cx);
        Self {
            moods: moods(lang, settled, cx),
            moods_settled: settled,
            _session: tentacle_gpui_kit::session::observe(cx, move |view: &mut Self, cx| {
                if view.moods_settled || !queries::session_settled(cx) {
                    return;
                }
                view.moods_settled = true;
                view.moods = moods(lang, true, cx);
                cx.notify();
            }),
            // La même demande que la préparation au repos (`prepare.rs`) : au premier clic, elle est là.
            // L-7 : au lancement, le dernier accueil connu (miroir du moteur) d'un trait, le réseau ensuite.
            home: Resource::mirrored(
                cx,
                queries::home_key(),
                queries::home_mirror(),
                queries::FRESH,
                |view| &mut view.home,
                queries::home,
            ),
            width: 0.0,
            hover: HoverTrack::default(),
            resume: cx.new(super::resume_card::ResumeCard::new),
            resume_shown: false,
            // L'accueil ne se redessine que quand son héros paraît ou s'en va.
            _player: cx.observe(&player, |view, player, cx| {
                let shown = player.read(cx).snapshot.current.is_some();
                if shown != view.resume_shown {
                    view.resume_shown = shown;
                    cx.notify();
                }
            }),
        }
    }
}

/// Les ambiances de l'extension, sous la clé de la séance (posée ou pas).
fn moods(lang: &'static str, settled: bool, cx: &mut Context<HomeView>) -> Resource<Vec<Mood>> {
    Resource::cached(
        cx,
        queries::moods_key(lang, settled),
        queries::MOODS_FRESH,
        |view| &mut view.moods,
        move |client| queries::moods(client, lang),
    )
}

/// « Tout afficher » (`SeeAll`) : un lien discret vers le reste.
fn see_all(to: &'static str) -> AnyElement {
    let p = tentacle_gpui_kit::theme::palette();
    div()
        .id(SharedString::from(format!("octave-see-all-{to}")))
        .cursor_pointer()
        .text_sm()
        .font_weight(tentacle_gpui_kit::theme::WEIGHT_SEMIBOLD)
        .text_color(p.text_tertiary)
        .hover(move |style| style.text_color(p.text_primary).underline())
        .child(t!("music:common.seeAll"))
        .on_click(move |_, _, cx| route::navigate(to, cx))
        .into_any_element()
}

/// `count` cartes égales par rangée, sur toute la largeur ; des rangées pleines, `rows` au plus.
fn wide_cards(count: usize, columns: usize, rows: usize) -> usize {
    let shown = count.min(columns * rows);
    if shown > columns {
        shown - shown % columns
    } else {
        shown
    }
}

impl HomeView {
    /// Le haut de la page : le mot d'accueil, et le titre en cours en grand. C'est une scène dès qu'un titre
    /// est là ; sans lui, le mot d'accueil seul.
    fn top(&self, has_track: bool, window: &Window, cx: &mut Context<Self>) -> gpui::Div {
        let room = px(self.width);
        // Traduite à CHAQUE rendu : la langue du compte, lue après le démarrage, la change.
        let words = greeting::said(cx).unwrap_or_default();
        // Une phrase courte prend toute sa voix ; une longue tient sur sa ligne (environ 0,42 de corps par lettre).
        let whole = f32::from(window.viewport_size().width) * 0.07;
        let fits = f32::from(room) / (words.chars().count().max(1) as f32 * 0.42);
        let size = px(whole.min(fits).clamp(40.0, 104.0));
        let hello = move || div().min_h(size).child(display(words, room).points(size));
        if has_track {
            scene(window, || div().child(hello()).child(self.resume.clone()))
        } else {
            plain().child(hello())
        }
    }

    /// « Vos mixes » : trois de front, aux couleurs de leurs pochettes.
    fn mixes(&self, mixes: &[Mix], window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let columns = if self.width < 700.0 { 2 } else { 3 };
        let width = px((self.width - GAP * (columns as f32 - 1.0)) / columns as f32);
        let shown = &mixes[..wide_cards(mixes.len(), columns, 2)];
        let rows: Vec<_> = shown
            .chunks(columns)
            .map(|row| {
                let cards = row.iter().map(|mix| mix_card(mix, width, window, cx));
                div().flex().gap(px(GAP)).children(cards)
            })
            .collect();
        let hint = div()
            .text_size(px(14.0))
            .text_color(theme::palette().text_tertiary)
            .child(t!("music:octaveHome.mixesHint"));
        shelf_said(
            t!("music:octaveHome.mixes"),
            Some(hint.into_any_element()),
            None,
            div().flex().flex_col().gap(px(GAP)).children(rows).into_any_element(),
        )
    }

    /// « Ambiances » : une rangée PLEINE, dans l'ordre de l'extension ; rien sans elle.
    fn moods(&self, window: &mut Window, cx: &mut Context<Self>) -> Option<AnyElement> {
        let moods = self.moods.get().filter(|moods| !moods.is_empty())?.clone();
        let columns = if self.width < 700.0 { 2 } else { 4 };
        let width = px((self.width - GAP * (columns as f32 - 1.0)) / columns as f32);
        let shown = &moods[..wide_cards(moods.len(), columns, 2)];
        let rows: Vec<_> = shown
            .chunks(columns)
            .map(|row| {
                let cards = row.iter().map(|mood| mood_card(mood, width, window, cx));
                div().flex().gap(px(GAP)).children(cards)
            })
            .collect();
        let rows = div().flex().flex_col().gap(px(GAP)).children(rows);
        Some(shelf(t!("music:moods.shelf"), None, rows.into_any_element()))
    }

    /// Les étagères, une fois l'accueil du cœur arrivé.
    fn shelves(&self, home: &Home, window: &mut Window, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let me: Entity<Self> = cx.entity();
        let (columns, _) = columns_for(self.width);
        let row = |items: Vec<CardItem>, window: &mut Window, cx: &mut Context<Self>| {
            let items: Vec<CardItem> = items.into_iter().take(columns.max(1)).collect();
            card_grid(&items, self.width, &self.hover, &me, |view| &mut view.hover, window, cx).into_any_element()
        };
        let albums = |albums: &[Album]| -> Vec<CardItem> { albums.iter().cloned().map(CardItem::Album).collect() };
        let for_you = &home.for_you;
        let mut sections: Vec<AnyElement> = Vec::new();
        if !for_you.mixes.is_empty() {
            sections.push(self.mixes(&for_you.mixes, window, cx));
        }
        if !home.recently_played.is_empty() {
            let picks = quick_picks(&home.recently_played, self.width, window, cx);
            sections.push(shelf(t!("music:home.recentlyPlayed"), None, picks.into_any_element()));
        }
        if !for_you.recent_albums.is_empty() {
            let cards = row(albums(&for_you.recent_albums), window, cx);
            sections.push(shelf(t!("music:octaveHome.recentAlbums"), None, cards));
        }
        sections.extend(self.moods(window, cx));
        if !home.recently_added.is_empty() {
            let cards = row(albums(&home.recently_added), window, cx);
            let all = see_all(paths::LIBRARY);
            sections.push(shelf(t!("music:octaveHome.newInLibrary"), Some(all), cards));
        }
        for (artist, _, others) in &for_you.because {
            let cards = row(albums(others), window, cx);
            sections.push(shelf(t!("music:octaveHome.because", artist = artist), None, cards));
        }
        if !for_you.recent_artists.is_empty() {
            let artists = for_you.recent_artists.iter().cloned().map(CardItem::Artist).collect();
            let cards = row(artists, window, cx);
            sections.push(shelf(t!("music:octaveHome.recentArtists"), None, cards));
        }
        let most: Vec<_> = home.most_played.iter().take(5).cloned().collect();
        if !most.is_empty() {
            let shape = ListShape {
                row: RowShape {
                    artwork: true,
                    album: true,
                },
                ..ListShape::default()
            };
            let list = track_list("octave-home-most", &most, "home:most", shape, window, cx);
            sections.push(shelf(t!("music:home.mostPlayed"), None, list.into_any_element()));
        }
        sections.extend(super::home_kept::nothing(home));
        if !home.playlists.is_empty() {
            let playlists = home.playlists.iter().cloned().map(CardItem::Playlist).collect();
            let cards = row(playlists, window, cx);
            let all = see_all(paths::PLAYLISTS);
            sections.push(shelf(t!("music:home.playlists"), Some(all), cards));
        }
        sections.extend(super::home_kept::kept_shelves(
            home,
            self.width,
            &self.hover,
            &me,
            window,
            cx,
        ));
        sections
    }
}

impl Render for HomeView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        // La page est déjà à sa largeur : aucune image de travers en attendant une mesure.
        self.width = content_width(window, cx);
        let player = crate::player::runtime::get(cx);
        let has_track = player.read(cx).snapshot.current.is_some();
        self.resume_shown = has_track;
        let top = self.top(has_track, window, cx);
        let sections = match self.home.state() {
            Loadable::Loading => vec![components::loading_state().into_any_element()],
            Loadable::Failed(_) => {
                let retry = cx.listener(|view: &mut Self, _: &gpui::ClickEvent, _, cx| view.retry(cx));
                vec![crate::components::empty::error(t!("music:common.error"), retry).into_any_element()]
            }
            Loadable::Ready(home) => {
                tentacle_gpui_kit::launch_clock::mark("accueil d'Octave : contenu");
                let home = home.clone();
                self.shelves(&home, window, cx)
            }
        };
        div()
            .w_full()
            .child(top)
            .child(below().pt(px(46.0)).gap(px(54.0)).children(sections))
    }
}
