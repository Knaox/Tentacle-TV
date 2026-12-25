//! LA VUE LISTE de Ma liste (`.prog`) : une ligne par titre — sa petite affiche, son nom en grand, son année et
//! son genre, et son RUBAN, long comme le film dure ; à droite sa durée (ou ce qu'il en reste), Lire et Retirer,
//! toujours visibles. Toute la ligne ouvre la fiche ; visée, elle habille la page de ses couleurs.
//! Les faits (étape, part vue, reste) viennent du moteur (`UserListPage::rows`). La liste est fenêtrée.
use gpui::{
    AnyElement, App, ClickEvent, Context, Div, SharedString, WeakEntity, Window, div, prelude::*, px, relative,
};
use tentacle_client::{CardModel, RemainingInfo, WatchStage, WatchlistRowFacts};
use tentacle_gpui_kit::cards::{card_title, markers};
use tentacle_gpui_kit::components::{ButtonVariant, IconButton, TitleSize, title};
use tentacle_gpui_kit::images::{ImageBox, Placeholder, image_id};
use tentacle_gpui_kit::near::{Reach, near};
use tentacle_gpui_kit::ribbon::{Ribbon, RibbonLook, RibbonSource};
use tentacle_gpui_kit::theme::{self, WEIGHT_BOLD};
use tentacle_gpui_kit::{Icon, arrival, bench, comeback, i18n, route, t};

use super::actions::play_title;
use super::{ListPage, absent};
use crate::library::{grid, length};

/// L'affiche, sa marge haute et basse, et la hauteur d'une ligne.
const POSTER: (f32, f32) = (62.0, 93.0);
const PAD: f32 = 13.0;
pub(super) const STRIDE: f32 = POSTER.1 + PAD * 2.0;
/// La ligne déborde de sa colonne : son fond, au survol, respire.
const BLEED: f32 = 14.0;
/// Un titre sans durée connue (une série) a le ruban d'un épisode.
const EPISODE_MINUTES: f64 = 45.0;

/// « Reste 52 min », « Reste 1 h 10 min », « 3 épisodes restants ».
fn remaining_label(left: &RemainingInfo) -> String {
    match *left {
        RemainingInfo::Episodes { value } => {
            i18n::tr_with("watchlist:remainingEpisodes", &[("count", value.to_string())])
        }
        RemainingInfo::Minutes { value } => {
            let time = length((value * 600_000_000.0) as i64).unwrap_or_default();
            t!("mue:scene.left", time = time)
        }
    }
}

/// La durée d'un titre, en minutes.
fn minutes(card: &CardModel) -> f64 {
    (card.item.run_time_ticks.filter(|ticks| *ticks > 0)).map_or(EPISODE_MINUTES, |ticks| ticks as f64 / 600_000_000.0)
}

/// « 1958 · Thriller » ; une série le dit.
fn meta_line(card: &CardModel) -> String {
    let item = &card.item;
    let genre = item.genres.as_ref().and_then(|genres| genres.first().cloned());
    [
        item.production_year.map(|year| year.to_string()),
        (item.r#type != "Movie").then(|| i18n::tr("common:series")),
        genre,
    ]
    .into_iter()
    .flatten()
    .collect::<Vec<_>>()
    .join(" · ")
}

/// Ce que la droite de la ligne dit : où l'on en est, sinon combien le titre dure.
fn state_line(card: &CardModel, facts: &WatchlistRowFacts) -> String {
    match facts.stage {
        WatchStage::Watched => i18n::tr("watchlist:finished"),
        WatchStage::InProgress => facts.remaining.as_ref().map(remaining_label).unwrap_or_default(),
        WatchStage::New => (card.item.run_time_ticks)
            .filter(|_| card.item.r#type == "Movie")
            .and_then(length)
            .or_else(|| facts.remaining.as_ref().map(remaining_label))
            .or_else(|| facts.duration.clone())
            .unwrap_or_default(),
    }
}

impl ListPage {
    /// Les lignes, dans une boîte haute comme la liste entière ; celles qui approchent de l'écran se construisent.
    pub(super) fn list_rows(
        &self,
        rows: Vec<(CardModel, WatchlistRowFacts)>,
        top: f32,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> Div {
        let longest = rows.iter().map(|(card, _)| minutes(card)).fold(1.0, f64::max);
        let placed = grid::placed_rows(rows.len(), top, f32::from(window.viewport_size().height), STRIDE);
        let (first, total) = (placed.start, rows.len());
        let shown = rows.into_iter().skip(first).take(placed.len()).enumerate();
        let views = shown.map(|(index, (card, facts))| {
            let row = Row {
                share: ((minutes(&card) / longest) as f32).clamp(0.03, 1.0),
                matched: self.match_of(&card),
                selecting: self.selecting,
                selected: self.selected.contains(&card.list_target_id),
                page: cx.entity().downgrade(),
                card,
                facts,
            };
            let line = near(px(STRIDE), move |reach, window, cx| {
                (reach == Reach::Close).then(|| row.view(window, cx))
            });
            let place = div().absolute().left(px(-BLEED)).right(px(-BLEED));
            place.top(px((first + index) as f32 * STRIDE)).child(line)
        });
        let views: Vec<Div> = views.collect();
        div().relative().w_full().h(px(total as f32 * STRIDE)).children(views)
    }
}

/// Une ligne et ce qu'elle sait de la page.
struct Row {
    card: CardModel,
    facts: WatchlistRowFacts,
    /// La longueur de son ruban, contre le plus long de la liste.
    share: f32,
    /// Combien il correspond aux goûts du compte, quand la liste est rangée ainsi.
    matched: Option<f64>,
    selecting: bool,
    selected: bool,
    page: WeakEntity<ListPage>,
}

impl Row {
    fn view(self, window: &mut Window, cx: &mut App) -> AnyElement {
        let (card, facts) = (&self.card, &self.facts);
        let p = theme::palette();
        let id = card.item.id.clone();
        let name = SharedString::from(format!("watchlist.row.{id}"));
        let (open, over) = (card.clone(), card.poster_url.clone());
        let (hovering, clicked, selecting) = (self.page.clone(), self.page.clone(), self.selecting);
        let points = px((f32::from(window.viewport_size().width) * 0.03).clamp(28.0, 42.0));
        let source = RibbonSource::new(&id, card.banner_url.as_deref().or(card.poster_url.as_deref()));
        let ribbon = Ribbon::new(source).look(RibbonLook::Thick);
        let on_demand = absent::key_of(card).map(str::to_owned);
        let ribbon = match (facts.stage, facts.progress) {
            (WatchStage::InProgress, Some(percent)) => ribbon.progress((percent / 100.0) as f32),
            _ => ribbon,
        };
        let poster = div()
            .relative()
            .flex_none()
            .w(px(POSTER.0))
            .h(px(POSTER.1))
            .rounded(px(7.0))
            .bg(p.surface_2)
            .child(
                ImageBox::new(image_id(format!("watchlist-row-{id}")), card.poster_url.clone())
                    .rounded(px(7.0))
                    .placeholder(Placeholder::None),
            )
            .children(comeback::halo(&id, px(7.0), cx));
        let note = card.item.community_rating.filter(|note| *note > 0.0).map(|note| {
            div()
                .flex()
                .items_center()
                .gap(px(4.0))
                .child(tentacle_gpui_kit::icon(Icon::StarFill, px(12.0), markers::star_ink()))
                .child(markers::community_rating(note))
        });
        let heading = div()
            .flex()
            .items_baseline()
            .gap(px(16.0))
            .child(
                div()
                    .min_w_0()
                    .child(title(card_title(card), TitleSize::D2).points(points).lines(1)),
            )
            .child(
                div()
                    .flex()
                    .flex_none()
                    .gap(px(12.0))
                    .text_size(px(15.0))
                    .line_height(px(20.0))
                    .text_color(p.text_tertiary)
                    .whitespace_nowrap()
                    .children(self.matched.map(|percent| {
                        let words = super::matches::words(percent);
                        div().text_color(p.accent).font_weight(WEIGHT_BOLD).child(words)
                    }))
                    .child(meta_line(card))
                    .children(note),
            );
        let middle = div()
            .flex_1()
            .min_w_0()
            .child(heading)
            .child(div().mt(px(9.0)).map(|place| match &on_demand {
                Some(key) => place.child(absent::track(key, self.share, cx)),
                None => place.w(relative(self.share)).child(ribbon),
            }));
        let (state, ink) = match &on_demand {
            Some(key) => absent::state(key, cx),
            None => (state_line(card, facts), p.text_primary),
        };
        let gestures = (!self.selecting).then(|| self.gestures(cx));
        div()
            .id(name.clone())
            .relative()
            .children(bench::probe(name))
            .w_full()
            .h(px(STRIDE))
            .flex()
            .items_center()
            .gap(px(22.0))
            .px(px(BLEED))
            .rounded(px(16.0))
            .hover(move |style| style.bg(p.fill_subtle))
            .cursor_pointer()
            .on_hover(move |hovered, _, cx| {
                let _ = hovering.update(cx, |page, cx| page.over(over.clone().filter(|_| *hovered), cx));
            })
            .on_click(move |_, _, cx| {
                // Sous les cases, le clic coche ; sinon il ouvre la fiche.
                if selecting {
                    let target = open.list_target_id.clone();
                    let _ = clicked.update(cx, |page, cx| page.toggle_selected(target, cx));
                    return;
                }
                if let Some(key) = absent::key_of(&open) {
                    absent::open(key, cx);
                    return;
                }
                arrival::hand_over(cx, &open.item.id, open.clone());
                route::navigate(format!("/media/{}{}", open.item.id, open.detail_query).as_str(), cx);
            })
            .when(self.selecting, |row| {
                row.child(tentacle_gpui_kit::components::check(self.selected))
            })
            .child(poster)
            .child(middle)
            .child(
                div()
                    .flex_none()
                    .min_w(px(70.0))
                    .text_right()
                    .text_size(px(15.0))
                    .font_weight(WEIGHT_BOLD)
                    .text_color(ink)
                    .child(state),
            )
            .children(gestures)
            .into_any_element()
    }

    /// Lire (ou Reprendre ; à la demande : Demander) et Retirer (le signet plein) : leur clic n'ouvre pas la fiche.
    fn gestures(&self, cx: &App) -> Div {
        let (card, facts, page) = (&self.card, &self.facts, self.page.clone());
        let id = &card.item.id;
        let resume = facts.stage == WatchStage::InProgress;
        let (play, remove) = (card.clone(), card.clone());
        let play_button = IconButton::new(SharedString::from(format!("watchlist.play.{id}")), Icon::PlayFill)
            .variant(ButtonVariant::Soft)
            .title(i18n::tr(if resume { "watchlist:resume" } else { "watchlist:play" }))
            .on_click(move |_: &ClickEvent, _, cx| {
                cx.stop_propagation();
                play_title(&play, cx);
            });
        div()
            .flex_none()
            .flex()
            .items_center()
            .gap(px(4.0))
            .on_mouse_down(gpui::MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .children(match absent::key_of(card) {
                Some(_) => absent::ask_button(card, cx),
                None => Some(play_button),
            })
            .child(
                IconButton::new(
                    SharedString::from(format!("watchlist.remove.{id}")),
                    Icon::BookmarkSimpleFill,
                )
                .variant(ButtonVariant::Ghost)
                .title(t!("mue:library.leaveList"))
                .on_click(move |_: &ClickEvent, _, cx| {
                    cx.stop_propagation();
                    let _ = page.update(cx, |page, cx| page.remove(&remove, cx));
                }),
            )
    }
}
