//! L'accueil d'Octave — `views/HomeView.tsx` : le mot d'accueil, les écoutés récemment
//! (raccourcis), les mix du jour et les albums du moment, les nouveautés de la bibliothèque,
//! « parce que vous avez écouté », les artistes du moment, les plus écoutés, vos playlists. Une
//! demande (l'accueil du cœur, gardée en cache). Chaque étagère tient en UNE rangée pleine.

use gpui::{AnyElement, Context, Entity, IntoElement, Render, SharedString, Window, canvas, div, prelude::*, px};
use tentacle_gpui_kit::engine::{Loadable, Resource};
use tentacle_gpui_kit::{components, route, t};

use super::home_parts::{greeting, quick_picks, shelf};
use crate::components::cards::{CardItem, card_grid, columns_for};
use crate::components::display;
use crate::components::hover::HoverTrack;
use crate::components::mood_card::mood_card;
use crate::components::track_list::{ListShape, track_list};
use crate::components::track_row::RowShape;
use crate::data::extension::Mood;
use crate::data::music::Home;
use crate::data::queries;
use crate::paths;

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
            // L'accueil ne se redessine que quand la carte « Reprendre » paraît ou s'en va.
            _player: cx.observe(&player, |view, _, cx| {
                let shown = view.resume.update(cx, |card, cx| card.decide(cx));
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

impl Render for HomeView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let me: Entity<Self> = cx.entity();
        let measure = me.downgrade();
        let (columns, _) = columns_for(self.width);
        let mut sections: Vec<AnyElement> = Vec::new();
        sections.push(
            // Traduite à CHAQUE rendu : la langue du compte, lue après le démarrage, la change (`t()` de la référence).
            display(greeting::said(cx).unwrap_or_default(), 30.0)
                .px_2()
                // La ligne du `h1` (`leading-none` d'`oc-display`) : 30 points, même avant que la phrase arrive.
                .min_h(px(30.0))
                .into_any_element(),
        );
        self.resume_shown = self.resume.update(cx, |card, cx| card.decide(cx));
        if self.resume_shown {
            sections.push(self.resume.clone().into_any_element());
        }
        match self.home.state() {
            Loadable::Loading => sections.push(components::loading_state().into_any_element()),
            Loadable::Failed(_) => sections.push(
                crate::components::empty::error(t!("music:common.error"), cx.listener(|view, _, _, cx| view.retry(cx)))
                    .into_any_element(),
            ),
            Loadable::Ready(home) => {
                tentacle_gpui_kit::launch_clock::mark("accueil d'Octave : contenu");
                let home = home.clone();
                let row = |items: Vec<CardItem>, window: &mut Window, cx: &mut Context<Self>| {
                    let items: Vec<CardItem> = items.into_iter().take(columns.max(1)).collect();
                    card_grid(&items, self.width, &self.hover, &me, |view| &mut view.hover, window, cx)
                        .into_any_element()
                };
                if !home.recently_played.is_empty() {
                    sections.push(quick_picks(&home.recently_played, self.width, window, cx).into_any_element());
                }
                // « Ambiances » (`MoodsShelf`) : une rangée PLEINE, dans l'ordre de l'extension ; rien sans elle.
                let moods: Vec<Mood> = self.moods.get().cloned().unwrap_or_default();
                if !moods.is_empty() {
                    let (_, card_width) = columns_for(self.width);
                    let cards = div().flex().gap(px(4.0)).children(
                        moods
                            .iter()
                            .take(columns.max(1))
                            .map(|mood| mood_card(mood, px(card_width), window, cx)),
                    );
                    sections.push(shelf(t!("music:moods.shelf"), None, cards.into_any_element()));
                }
                let for_you = &home.for_you;
                if !for_you.mixes.is_empty() {
                    let cards = row(for_you.mixes.iter().cloned().map(CardItem::Mix).collect(), window, cx);
                    // « Vos mixes », sa phrase dessous (`-mt-2 px-2 text-sm text-content-tertiary`), puis la rangée.
                    let hint = div()
                        .mt(px(-8.0))
                        .px_2()
                        .text_sm()
                        .line_height(px(20.0))
                        .text_color(tentacle_gpui_kit::theme::palette().text_tertiary)
                        .child(t!("music:octaveHome.mixesHint"));
                    sections.push(shelf(
                        t!("music:octaveHome.mixes"),
                        None,
                        div()
                            .flex()
                            .flex_col()
                            .gap_3()
                            .child(hint)
                            .child(cards)
                            .into_any_element(),
                    ));
                }
                if !for_you.recent_albums.is_empty() {
                    let cards = row(
                        for_you.recent_albums.iter().cloned().map(CardItem::Album).collect(),
                        window,
                        cx,
                    );
                    sections.push(shelf(t!("music:octaveHome.recentAlbums"), None, cards));
                }
                if !home.recently_added.is_empty() {
                    let cards = row(
                        home.recently_added.iter().cloned().map(CardItem::Album).collect(),
                        window,
                        cx,
                    );
                    sections.push(shelf(
                        t!("music:octaveHome.newInLibrary"),
                        Some(see_all(paths::LIBRARY)),
                        cards,
                    ));
                }
                for (artist, _, albums) in &for_you.because {
                    let cards = row(albums.iter().cloned().map(CardItem::Album).collect(), window, cx);
                    sections.push(shelf(t!("music:octaveHome.because", artist = artist), None, cards));
                }
                if !for_you.recent_artists.is_empty() {
                    let cards = row(
                        for_you.recent_artists.iter().cloned().map(CardItem::Artist).collect(),
                        window,
                        cx,
                    );
                    sections.push(shelf(t!("music:octaveHome.recentArtists"), None, cards));
                }
                let most: Vec<_> = home.most_played.iter().take(5).cloned().collect();
                if !most.is_empty() {
                    let list = track_list(
                        "octave-home-most",
                        &most,
                        "home:most",
                        ListShape {
                            row: RowShape {
                                artwork: true,
                                album: true,
                            },
                            ..ListShape::default()
                        },
                        window,
                        cx,
                    );
                    sections.push(shelf(t!("music:home.mostPlayed"), None, list.into_any_element()));
                }
                sections.extend(super::home_kept::nothing(&home));
                if !home.playlists.is_empty() {
                    let cards = row(
                        home.playlists.iter().cloned().map(CardItem::Playlist).collect(),
                        window,
                        cx,
                    );
                    sections.push(shelf(
                        t!("music:home.playlists"),
                        Some(see_all(paths::PLAYLISTS)),
                        cards,
                    ));
                }
                let width = self.width;
                let kept = super::home_kept::kept_shelves(&home, width, &self.hover, &me, window, cx);
                sections.extend(kept);
            }
        }
        div()
            .relative()
            .flex()
            .flex_col()
            .gap_10()
            .px_6()
            .pb_10()
            .pt_6()
            .child(
                canvas(
                    move |bounds, _, cx| {
                        // La largeur de CONTENU (sans le rembourrage `px-6`).
                        let width = f32::from(bounds.size.width);
                        let _ = measure.update(cx, |view, cx| {
                            if (view.width - width).abs() > 0.5 {
                                view.width = width;
                                cx.notify();
                            }
                        });
                    },
                    |_, _, _, _| {},
                )
                .absolute()
                .left(px(24.0))
                .right(px(24.0))
                .h(px(1.0)),
            )
            .children(sections)
    }
}
