//! La VUE LISTE de Ma liste — `WatchlistListBody`, `WatchlistRow`, `WatchProgressLine` du web :
//! une tuile par titre (affiche, titre, métadonnées, où l'on en est), et ses deux gestes TOUJOURS
//! visibles, Lire (ou Reprendre) et Retirer (le signet plein). Toute la tuile ouvre la fiche.
//! Les faits (étape, jauge, reste, durée) viennent du moteur (`UserListPage::rows`).
use gpui::{Context, Div, SharedString, Stateful, div, prelude::*, px};
use tentacle_client::{CardModel, RemainingInfo, WatchStage, WatchlistRowFacts};
use tentacle_gpui_kit::cards::card_title;
use tentacle_gpui_kit::components::{Button, ButtonVariant, IconButton};
use tentacle_gpui_kit::images::{ImageBox, Placeholder, image_id};
use tentacle_gpui_kit::theme::{self, WEIGHT_MEDIUM, WEIGHT_SEMIBOLD};
use tentacle_gpui_kit::{Icon, bench, i18n, route};

use super::ListPage;

/// « Reste 52 min », « Reste 1 h 10 min », « 3 épisodes restants ».
fn remaining_label(left: &RemainingInfo) -> String {
    match *left {
        RemainingInfo::Episodes { value } => {
            i18n::tr_with("watchlist:remainingEpisodes", &[("count", value.to_string())])
        }
        RemainingInfo::Minutes { value } if value < 60.0 => {
            i18n::tr_with("watchlist:remainingMinutes", &[("count", (value as i64).to_string())])
        }
        RemainingInfo::Minutes { value } => {
            let minutes = value as i64;
            i18n::tr_with(
                "watchlist:remainingHours",
                &[
                    ("hours", (minutes / 60).to_string()),
                    ("minutes", (minutes % 60).to_string()),
                ],
            )
        }
    }
}

/// La progression, en jauge ET en mots — jamais la couleur seule.
fn progress_line(facts: &WatchlistRowFacts) -> Div {
    let p = theme::palette();
    if facts.stage == WatchStage::New {
        return div()
            .text_size(px(12.0))
            .text_color(p.text_tertiary)
            .child(i18n::tr("watchlist:notStarted"));
    }
    let watched = facts.stage == WatchStage::Watched;
    let label = if watched {
        i18n::tr("watchlist:finished")
    } else {
        [
            facts
                .progress
                .map(|percent| i18n::tr_with("watchlist:progressPercent", &[("percent", percent.round().to_string())])),
            facts.remaining.as_ref().map(remaining_label),
        ]
        .into_iter()
        .flatten()
        .collect::<Vec<_>>()
        .join(" · ")
    };
    div()
        .flex()
        .items_center()
        .gap(px(12.0))
        .max_w(px(448.0))
        .children(facts.progress.map(|percent| {
            div()
                .flex_1()
                .min_w(px(64.0))
                .h(px(4.0))
                .rounded(theme::RADIUS_PILL)
                .bg(p.fill_soft)
                .overflow_hidden()
                .child(
                    div()
                        .h_full()
                        .w(gpui::relative((percent / 100.0).clamp(0.0, 1.0) as f32))
                        .bg(theme::gauge_gradient()),
                )
        }))
        .child(
            div()
                .flex_none()
                .text_size(px(12.0))
                .font_weight(WEIGHT_MEDIUM)
                .text_color(if watched { p.accent } else { p.text_tertiary })
                .child(label),
        )
}

/// « 2008 · Série · 1h 42min · Drame, Crime ».
fn meta_line(card: &CardModel, facts: &WatchlistRowFacts) -> String {
    let item = &card.item;
    [
        item.production_year.map(|year| year.to_string()),
        Some(i18n::tr(if item.r#type == "Movie" {
            "common:movie"
        } else {
            "common:series"
        })),
        facts.duration.clone(),
        Some(
            item.genres
                .iter()
                .flatten()
                .take(2)
                .cloned()
                .collect::<Vec<_>>()
                .join(", "),
        )
        .filter(|g| !g.is_empty()),
    ]
    .into_iter()
    .flatten()
    .collect::<Vec<_>>()
    .join(" · ")
}

impl ListPage {
    /// Une tuile de la vue liste.
    pub(super) fn list_row(
        &self,
        card: &CardModel,
        facts: &WatchlistRowFacts,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let p = theme::palette();
        let id = card.item.id.clone();
        let name = SharedString::from(format!("watchlist.row.{id}"));
        let resume = facts.stage == WatchStage::InProgress;
        let (open, play, remove) = (card.clone(), card.clone(), card.clone());
        div()
            .id(name.clone())
            .relative()
            .children(bench::probe(name))
            .flex()
            .items_center()
            .gap(px(16.0))
            .p(px(12.0))
            .rounded(theme::RADIUS_LG)
            .bg(p.surface_1)
            .hover(move |style| style.bg(p.surface_2))
            .cursor_pointer()
            .on_click(cx.listener(move |page, _, _, cx| {
                // Sous les cases, le clic coche ; sinon il ouvre la fiche.
                if page.selecting {
                    page.toggle_selected(open.list_target_id.clone(), cx);
                    return;
                }
                tentacle_gpui_kit::arrival::hand_over(cx, &open.item.id, open.clone());
                route::navigate(format!("/media/{}{}", open.item.id, open.detail_query).as_str(), cx);
            }))
            .when(self.selecting, |row| {
                row.child(super::selection::check_mark(
                    self.selected.contains(&card.list_target_id),
                ))
            })
            .child(
                div()
                    .relative()
                    .flex_none()
                    .w(px(64.0))
                    .h(px(96.0))
                    .rounded(theme::RADIUS_MD)
                    .overflow_hidden()
                    .bg(p.surface_2)
                    .child(
                        ImageBox::new(image_id(format!("watchlist-row-{id}")), card.poster_url.clone())
                            .placeholder(Placeholder::None),
                    )
                    .children(tentacle_gpui_kit::comeback::halo(&id, theme::RADIUS_MD, cx)),
            )
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .child(
                        div()
                            .truncate()
                            .text_size(px(15.0))
                            .font_weight(WEIGHT_SEMIBOLD)
                            .text_color(p.text_primary)
                            .child(card_title(card)),
                    )
                    .child(
                        div()
                            .mt(px(2.0))
                            .truncate()
                            .text_size(px(12.0))
                            .text_color(p.text_tertiary)
                            .child(meta_line(card, facts)),
                    )
                    .child(div().mt(px(8.0)).child(progress_line(facts))),
            )
            .when(!self.selecting, |row| {
                row.child(
                    div()
                        .flex_none()
                        .flex()
                        .items_center()
                        .gap(px(8.0))
                        // Les gestes au-dessus de la tuile : leur clic n'ouvre pas la fiche.
                        .on_mouse_down(gpui::MouseButton::Left, |_, _, cx| cx.stop_propagation())
                        .child(
                            Button::new(
                                SharedString::from(format!("watchlist.play.{}", card.item.id)),
                                i18n::tr(if resume { "watchlist:resume" } else { "watchlist:play" }),
                            )
                            .icon(Icon::Play)
                            .variant(ButtonVariant::Solid)
                            .on_click(cx.listener(move |page, _, _, cx| page.play(&play, cx))),
                        )
                        .child(
                            IconButton::new(
                                SharedString::from(format!("watchlist.remove.{}", card.item.id)),
                                Icon::BookmarkSimpleFill,
                            )
                            .on(true)
                            .on_click(cx.listener(move |page, _, _, cx| page.remove(&remove, cx))),
                        ),
                )
            })
    }
}
