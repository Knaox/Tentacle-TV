//! LE PÉRIMÈTRE — `ScopeChoice.tsx`, `useDownloadScope.ts` : en tête de la feuille ouverte depuis un
//! ÉPISODE d'une série, « Ce qu'on télécharge » : cet épisode, sa saison ou toute la série. Le contenu
//! change sur place (jamais une seconde fenêtre) : la saison montre ses épisodes à cocher, la série ses
//! saisons ; le titre et le sujet de la feuille suivent. Un segmenté neutre (`SheetSegments`).
use gpui::{Context, Div, SharedString, div, prelude::*, px};
use tentacle_gpui_kit::components::eyebrow;
use tentacle_gpui_kit::{bench, i18n, t, theme};

use super::season::SeasonPick;
use super::sheet::KeepSheet;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Scope {
    Episode,
    Season,
    Series,
}

/// Ce que l'épisode de départ dit de sa série : de quoi changer de périmètre.
#[derive(Clone)]
pub struct ScopeState {
    pub scope: Scope,
    episode_id: String,
    episode_title: String,
    season_id: String,
    season_number: Option<f64>,
    series_id: String,
    series_name: String,
}

impl ScopeState {
    /// Seulement depuis un épisode dont la série et la saison sont connues.
    pub fn of(
        episode_id: &str,
        title: &str,
        (series_id, season_id): (Option<String>, Option<String>),
        (series_name, season_number): (Option<String>, Option<f64>),
    ) -> Option<Self> {
        Some(Self {
            scope: Scope::Episode,
            episode_id: episode_id.to_owned(),
            episode_title: title.to_owned(),
            season_id: season_id?,
            season_number,
            series_id: series_id?,
            series_name: series_name.unwrap_or_default(),
        })
    }
}

impl KeepSheet {
    /// Change de périmètre : le titre visé, le sujet, les cases, puis le plan.
    fn set_scope(&mut self, scope: Scope, cx: &mut Context<Self>) {
        let Some(state) = self.scope.as_mut() else {
            return;
        };
        if state.scope == scope {
            return;
        }
        state.scope = scope;
        let state = state.clone();
        self.episode = scope == Scope::Episode;
        self.season = scope == Scope::Season;
        self.series = scope == Scope::Series;
        // `subjectOf` : « Série — Épisode », « Série · Saison 2 », « Série ».
        let (item_id, title) = match scope {
            Scope::Episode => (state.episode_id.clone(), state.episode_title.clone()),
            Scope::Season => {
                let title = match state.season_number {
                    Some(number) => format!("{} · {}", state.series_name, t!("downloads:seasonLabel", num = number)),
                    None => state.series_name.clone(),
                };
                (state.season_id.clone(), title)
            }
            Scope::Series => (state.series_id.clone(), state.series_name.clone()),
        };
        self.item_id = item_id;
        self.title = title.into();
        self.pick = match scope {
            Scope::Episode => None,
            Scope::Season => Some(SeasonPick::new(state.series_id, Some(state.season_id), cx)),
            Scope::Series => Some(SeasonPick::new(state.series_id, None, cx)),
        };
        self.choose(|_| {}, cx);
    }
}

/// « Ce qu'on télécharge » et son segmenté (`ctl-segmented`, comme les paliers de l'Allégé).
pub fn choice(sheet: &KeepSheet, cx: &mut Context<KeepSheet>) -> Option<Div> {
    let current = sheet.scope.as_ref()?.scope;
    let p = theme::palette();
    let options = [
        (Scope::Episode, "episode", "downloads:scopeEpisode"),
        (Scope::Season, "season", "downloads:scopeSeason"),
        (Scope::Series, "series", "downloads:scopeSeries"),
    ];
    let segments = div()
        .flex()
        .self_start()
        .gap(px(2.0))
        .p(px(3.0))
        .rounded(theme::RADIUS_PILL)
        .bg(p.surface_2)
        .children(options.into_iter().map(|(scope, name, key)| {
            let id = SharedString::from(format!("offline.keep.scope.{name}"));
            div()
                .id(id.clone())
                .relative()
                .children(bench::probe(id))
                .flex()
                .items_center()
                .justify_center()
                .min_h(px(34.0))
                .px(px(12.0))
                .rounded(theme::RADIUS_PILL)
                .text_size(px(13.0))
                .font_weight(theme::WEIGHT_SEMIBOLD)
                .cursor_pointer()
                .map(|segment| {
                    if scope == current {
                        segment.bg(p.surface_4).text_color(p.text_primary)
                    } else {
                        segment
                            .text_color(p.text_secondary)
                            .hover(|style| style.bg(p.fill_soft))
                    }
                })
                .child(i18n::tr(key))
                .on_click(cx.listener(move |sheet, _, _, cx| sheet.set_scope(scope, cx)))
        }));
    Some(
        div()
            .flex()
            .flex_col()
            .gap(px(10.0))
            .child(eyebrow(i18n::tr("downloads:scopeLabel")))
            .child(segments),
    )
}
