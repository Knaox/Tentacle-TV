//! CE QUE LA SCÈNE ÉCRIT : « 94 % pour vous, parce que vous avez aimé Tears of Steel », le logo du film ou son
//! titre géant, ses faits (année, durée, genres, note, « À la demande »), son résumé ; puis ses gestes —
//! « Lire » (une série ouvre sa fiche ; « Reprendre » s'il est en cours), « Voir la fiche », et « Ne plus me
//! proposer ». Les faits et le logo viennent de la carte du titre.
use gpui::{AnyElement, Bounds, Context, Div, Pixels, Point, SharedString, Window, div, point, prelude::*, px, size};
use tentacle_client::{CardModel, RecoSpotlightItem};
use tentacle_gpui_kit::cards::markers::star_ink;
use tentacle_gpui_kit::components::{Button, ButtonSize, ButtonVariant, IconButton, Tone, tag, title};
use tentacle_gpui_kit::theme::{self, TitleSize, WEIGHT_650, WEIGHT_MEDIUM};
use tentacle_gpui_kit::title_logo::film_title;
use tentacle_gpui_kit::{Icon, arrival, i18n, icon, route, t};

use super::RecoPage;
use super::scene::Layout;
use crate::home::scene::glow::glow;
use crate::home::scene::words::rating;

/// La ligne de la raison et ce qui la suit ; celle des faits et ce qui la précède ; une ligne du résumé ; les
/// boutons et leur écart.
pub(super) const KICKER: f32 = 26.0 + 12.0;
pub(super) const FACTS: f32 = 16.0 + 24.0;
pub(super) const LINE: f32 = 25.0;
pub(super) const BUTTONS: f32 = 22.0 + 52.0;
/// Les lignes qui peuvent recevoir une lueur : la raison, les faits, trois de résumé.
pub(super) const GLOWS: usize = 5;
/// Le résumé tient en 52 caractères de large.
const OVERVIEW: f32 = 548.0;
const OVERVIEW_SIZE: f32 = 16.5;

/// « 94 % pour vous, parce que vous avez aimé … » : la correspondance et la raison, en une phrase. PUR.
fn sentence(matched: Option<String>, reason: Option<String>) -> Option<String> {
    match (matched, reason) {
        (Some(matched), Some(reason)) => {
            // Une phrase qui commence par sa cause se lie ; les autres (un nom, un genre) se suivent.
            let linked = ["Parce", "Because"].iter().any(|word| reason.starts_with(word));
            let mut letters = reason.chars();
            Some(match letters.next().filter(|_| linked) {
                Some(first) => format!("{matched}, {}{}", first.to_lowercase(), letters.as_str()),
                None => format!("{matched} · {reason}"),
            })
        }
        (matched, reason) => matched.or(reason),
    }
}

/// Les mots d'un titre, prêts à mesurer puis à dessiner.
pub(super) struct Words {
    why: Option<String>,
    name: String,
    logo: Option<String>,
    facts: Vec<String>,
    note: Option<f64>,
    on_demand: bool,
    overview: Option<String>,
    at: Layout,
    width: Pixels,
}

impl Words {
    pub fn new(item: &RecoSpotlightItem, card: Option<&CardModel>, at: Layout, width: Pixels) -> Self {
        let media = card.map(|card| &card.item);
        let year = item
            .year
            .map(|year| year as i64)
            .or(media.and_then(|media| media.production_year).map(i64::from));
        let genres = media
            .and_then(|media| media.genres.as_ref())
            .map(|genres| genres.iter().take(2).cloned().collect::<Vec<_>>().join(", "))
            .filter(|genres| !genres.is_empty());
        let runtime = card.and_then(tentacle_gpui_kit::cards::runtime);
        let matched = item
            .match_percent
            .map(|percent| i18n::tr_with("reco:spotlightMatch", &[("match", format!("{}", percent as i64))]));
        Self {
            why: sentence(
                matched,
                super::reason::card_words(item.why.as_ref(), item.reason.as_ref()),
            ),
            name: item.title.clone(),
            logo: card.and_then(|card| card.logo_url.clone()),
            facts: [year.map(|year| year.to_string()), genres, runtime]
                .into_iter()
                .flatten()
                .collect(),
            note: media
                .and_then(|media| media.community_rating)
                .or(item.vote_average)
                .filter(|note| *note > 0.0),
            on_demand: item.jellyfin_item_id.is_none(),
            overview: media
                .and_then(|media| media.overview.as_deref())
                .map(|text| text.trim().replace('\n', " "))
                .filter(|text| !text.is_empty() && at.overview_lines > 0),
            at,
            width,
        }
    }

    /// Où sont les lignes qui se lisent, dans la scène : la raison, les faits, le résumé. `foot` : le coin bas
    /// gauche des boutons.
    pub fn lines(&self, foot: Point<Pixels>, window: &Window) -> Vec<Bounds<Pixels>> {
        let measured = |text: &str, points: f32| {
            let mut style = window.text_style();
            style.font_family = theme::FONT_TEXT.into();
            let run = style.to_run(text.len());
            let text = SharedString::from(text.to_owned());
            f32::from(window.text_system().shape_line(text, px(points), &[run], None).width)
        };
        let long = self
            .overview
            .as_deref()
            .map_or(0.0, |text| measured(text, OVERVIEW_SIZE));
        let count = ((long / OVERVIEW).ceil() as usize).min(self.at.overview_lines);
        let gap = if count == 0 { 0.0 } else { 12.0 };
        let below = f32::from(foot.y) - BUTTONS;
        let overview = below - count as f32 * LINE;
        let facts = overview - gap - 24.0;
        let title = f32::from(theme::title(TitleSize::D0, window).line_height) * self.at.title_lines as f32;
        let line = |y: f32, width: f32, height: f32| Bounds::new(point(foot.x, px(y)), size(px(width), px(height)));
        let why = self.why.as_deref().map_or(200.0, |text| measured(text, 17.0));
        let mut lines = vec![
            line(facts - 16.0 - title - KICKER, why.min(f32::from(self.width)), 26.0),
            line(facts, 360.0, 24.0),
        ];
        lines.extend((0..count).map(|index| {
            let width = (long - OVERVIEW * index as f32).clamp(80.0, OVERVIEW);
            line(overview + LINE * index as f32, width, LINE)
        }));
        lines
    }

    fn facts_line(&self) -> Div {
        let p = theme::palette();
        div()
            .relative()
            .h(px(24.0))
            .flex()
            .items_center()
            .gap(px(14.0))
            .overflow_x_hidden()
            .whitespace_nowrap()
            .text_size(px(15.0))
            .line_height(px(24.0))
            .font_weight(WEIGHT_MEDIUM)
            .text_color(p.text_secondary)
            .children(self.facts.iter().map(|fact| div().child(fact.clone())))
            .children(self.note.map(|note| {
                div()
                    .flex()
                    .items_center()
                    .gap(px(5.0))
                    .child(icon(Icon::StarFill, px(13.0), star_ink()))
                    .child(rating(note))
            }))
            .children(self.on_demand.then(|| tag(t!("reco:onDemandBadge"), Tone::Key)))
    }

    pub fn draw(self, lines: &[Bounds<Pixels>], glows: &[f32]) -> Div {
        let p = theme::palette();
        let glow = |index: usize| glow(p.surface_0, glows.get(index).copied().unwrap_or(0.0));
        let written = title(self.name.clone(), TitleSize::D0)
            .max_width(self.width)
            .lines(self.at.title_lines)
            .color(p.text_primary);
        let facts = self.facts_line();
        let behind: Vec<Div> = lines
            .iter()
            .enumerate()
            .skip(2)
            .filter_map(|(index, line)| {
                let place = div().absolute().left_0().top(px(LINE * (index - 2) as f32));
                Some(place.w(line.size.width).h(px(LINE)).child(glow(index)?))
            })
            .collect();
        div()
            .children(self.why.map(|why| {
                div().mb(px(12.0)).flex().child(
                    div().relative().min_w_0().children(glow(0)).child(
                        div()
                            .relative()
                            .truncate()
                            .text_size(px(17.0))
                            .line_height(px(26.0))
                            .font_weight(WEIGHT_650)
                            .text_color(p.accent)
                            .child(why),
                    ),
                )
            }))
            .child(film_title("reco", self.name, self.logo.as_deref(), written).room(self.width))
            .child(
                div()
                    .mt(px(16.0))
                    .flex()
                    .child(div().relative().min_w_0().children(glow(1)).child(facts)),
            )
            .children(self.overview.map(|overview| {
                div()
                    .relative()
                    .mt(px(12.0))
                    .max_w(px(OVERVIEW))
                    .children(behind)
                    .child(
                        div()
                            .relative()
                            .text_size(px(OVERVIEW_SIZE))
                            .line_height(px(LINE))
                            .text_color(p.text_secondary)
                            .line_clamp(self.at.overview_lines)
                            .text_ellipsis()
                            .child(overview),
                    )
            }))
    }
}

impl RecoPage {
    pub(super) fn gestures(&self, item: &RecoSpotlightItem, card: Option<&CardModel>, cx: &mut Context<Self>) -> Div {
        let series = item.media_type == "tv";
        let library = item.jellyfin_item_id.clone().map(|id| {
            let started = !series && card.is_some_and(|card| card.progress_percent > 0.0);
            let detail = format!("/media/{id}");
            let play = if series { detail.clone() } else { format!("/watch/{id}") };
            let card = card.cloned().filter(|_| !series);
            [
                Button::new(
                    "reco.spotlight.play",
                    i18n::tr(if started { "cards:resume" } else { "cards:play" }),
                )
                .variant(ButtonVariant::Play)
                .size(ButtonSize::Large)
                .icon(Icon::PlayFill)
                .on_click(move |_, _, cx| {
                    // Un film : le lecteur montre aussitôt son titre et son décor (`kit::arrival`).
                    if let Some(card) = card.clone() {
                        arrival::hand_over(cx, &id, card);
                    }
                    route::navigate(play.as_str(), cx)
                }),
                Button::new("reco.spotlight.detail", i18n::tr("reco:heroOpenDetail"))
                    .variant(ButtonVariant::OnMedia)
                    .size(ButtonSize::Large)
                    .on_click(move |_, _, cx| route::navigate(detail.as_str(), cx)),
            ]
        });
        let key = item.key.clone();
        let dismiss = IconButton::new("reco.spotlight.dismiss", Icon::Prohibit)
            .variant(ButtonVariant::OnMedia)
            .size(ButtonSize::Large)
            .title(i18n::tr("reco:dismissAction"))
            .on_click(cx.listener(move |page, _, _, cx| page.dismiss(key.clone(), cx)));
        let buttons = library.into_iter().flatten().map(IntoElement::into_any_element);
        div()
            .flex()
            .flex_none()
            .items_center()
            .gap(px(10.0))
            .children(buttons.collect::<Vec<AnyElement>>())
            .child(dismiss)
    }
}

#[cfg(test)]
mod tests {
    use super::sentence;

    #[test]
    fn the_match_and_its_cause_make_one_sentence() {
        let said = |a: Option<&str>, b: Option<&str>| sentence(a.map(Into::into), b.map(Into::into));
        assert_eq!(
            said(Some("94 % pour vous"), Some("Parce que vous avez aimé Sintel")).as_deref(),
            Some("94 % pour vous, parce que vous avez aimé Sintel")
        );
        assert_eq!(
            said(Some("88 % pour vous"), Some("Musique de Jan")).as_deref(),
            Some("88 % pour vous · Musique de Jan")
        );
        assert_eq!(said(None, Some("Éloge")).as_deref(), Some("Éloge"));
        assert_eq!(said(None, None), None);
    }
}
