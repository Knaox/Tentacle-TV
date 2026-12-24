//! LA FEUILLE « garder hors ligne » d'un FILM ou d'un épisode (`downloads/DownloadDialog.tsx`,
//! mode `single`) : l'en-tête (« Télécharger », le titre), la qualité (Original, Allégé et ses
//! paliers), « Supprimer après visionnage », puis le pied (la taille du lot, l'espace libre,
//! « Annuler », « Télécharger le film »). Le moteur fait le plan et la file ; ici on choisit et on dit.
use gpui::{Context, IntoElement, Render, SharedString, Window, div, prelude::*, px};
use tentacle_client::OfflineTitlePlan;
use tentacle_gpui_kit::components::{modal, toast};
use tentacle_gpui_kit::engine::{self, Resource};
use tentacle_gpui_kit::{i18n, t, theme};

use super::ask::{self, Choices};
use super::{checklist, frame, parts, scope, season};
use crate::{driver, format};

/// L'espace libre inconnu : le moteur ne refuse pas pour la place (le disque dira s'il est plein).
const UNKNOWN_FREE: i64 = i64::MAX / 4;

pub struct KeepSheet {
    pub(super) item_id: String,
    pub(super) title: SharedString,
    /// Un épisode : « Télécharger l'épisode » ; sinon « Télécharger le film ».
    pub(super) episode: bool,
    /// Une saison entière : le titre et l'envoi disent ses épisodes.
    pub(super) season: bool,
    /// Une série entière (« Télécharger la série »).
    pub(super) series: bool,
    choices: Choices,
    plan: Resource<OfflineTitlePlan>,
    /// Le menu « Supprimer après visionnage » est ouvert.
    pub(super) delete_menu: bool,
    busy: bool,
    /// Le refus du moteur faute de place, écrit.
    refusal: Option<String>,
    /// Le mode saison : les épisodes à cocher (`season.rs`).
    pub(super) pick: Option<season::SeasonPick>,
    /// Ouverte depuis un épisode d'une série : le choix du périmètre (`scope.rs`).
    pub(super) scope: Option<scope::ScopeState>,
}

fn lang() -> String {
    i18n::current_lang().code().to_owned()
}

impl KeepSheet {
    pub fn new(
        item_id: String,
        title: String,
        (episode, season, series, series_id): (bool, bool, bool, Option<String>),
        (season_id, series_name, season_number): (Option<String>, Option<String>, Option<f64>),
        picked: Option<Vec<String>>,
        cx: &mut Context<Self>,
    ) -> Self {
        let scope = episode
            .then(|| {
                scope::ScopeState::of(
                    &item_id,
                    &title,
                    (series_id.clone(), season_id),
                    (series_name, season_number),
                )
            })
            .flatten();
        let wanted = item_id.clone();
        // Une saison : ses épisodes à cocher ; une série : ses saisons.
        let pick = series_id.filter(|_| season || series).map(|series_id| {
            let season_id = (!series).then(|| item_id.clone());
            let mut pick = season::SeasonPick::new(series_id, season_id, cx);
            pick.only = picked.map(|ids| ids.into_iter().collect());
            pick
        });
        let choices = Choices::default();
        let asked = choices.clone();
        Self {
            plan: Resource::load(
                cx,
                |sheet| &mut sheet.plan,
                move |client| ask::plan(client, wanted, asked, lang()),
            ),
            item_id,
            title: title.into(),
            episode,
            season,
            series,
            choices,
            delete_menu: false,
            busy: false,
            refusal: None,
            pick,
            scope,
        }
    }

    /// Un choix change : le plan se refait (la taille d'un Allégé dépend de sa qualité).
    pub(super) fn choose(&mut self, change: impl FnOnce(&mut Choices), cx: &mut Context<Self>) {
        change(&mut self.choices);
        if self.choices.light && self.choices.preset.is_none() {
            self.choices.preset = self
                .plan
                .get()
                .and_then(|plan| plan.light_presets.first())
                .map(|preset| preset.id.clone());
        }
        self.refusal = None;
        let (wanted, asked) = (self.item_id.clone(), self.choices.clone());
        self.plan.reload(
            cx,
            |sheet| &mut sheet.plan,
            move |client| ask::plan(client, wanted, asked, lang()),
        );
        cx.notify();
    }

    pub(super) fn choices(&self) -> &Choices {
        &self.choices
    }

    fn start(&mut self, cx: &mut Context<Self>) {
        if self.busy {
            return;
        }
        self.busy = true;
        self.refusal = None;
        cx.notify();
        let client = engine::client(cx);
        let (item_id, choices) = (self.item_id.clone(), self.choices.clone());
        let free = driver::disk::free_bytes().unwrap_or(UNKNOWN_FREE);
        // Le mode saison : seuls les épisodes cochés, un à un.
        if let Some(pick) = &self.pick {
            let ids = pick.selected();
            cx.spawn(async move |sheet, cx| {
                let (accepted, refused) = season::keep_each(client, ids, choices, free, lang()).await;
                sheet
                    .update(cx, |sheet, cx| {
                        sheet.busy = false;
                        if let Some((needed, free)) = refused {
                            sheet.refusal = Some(t!("downloads:notEnoughSpace", needed = needed, free = free));
                        } else if accepted > 0 {
                            toast::show(cx, t!("downloads:seasonQueued", count = accepted));
                            modal::close(cx);
                        } else {
                            toast::failed(cx, i18n::tr("downloads:startFailed"));
                        }
                        cx.notify();
                    })
                    .ok();
            })
            .detach();
            return;
        }
        cx.spawn(async move |sheet, cx| {
            let kept = ask::keep(client, item_id, choices, free, lang()).await;
            sheet
                .update(cx, |sheet, cx| {
                    sheet.busy = false;
                    match kept {
                        Ok(kept) if kept.outcome.accepted => {
                            let count = kept.outcome.file_ids.len();
                            toast::show(
                                cx,
                                if count > 1 {
                                    t!("downloads:seasonQueued", count = count)
                                } else {
                                    i18n::tr("downloads:queued")
                                },
                            );
                            modal::close(cx);
                        }
                        Ok(kept) => {
                            sheet.refusal = Some(t!(
                                "downloads:notEnoughSpace",
                                needed = kept.needed_text,
                                free = kept.free_text
                            ));
                        }
                        Err(_) => toast::failed(cx, i18n::tr("downloads:startFailed")),
                    }
                    cx.notify();
                })
                .ok();
        })
        .detach();
    }
}

impl Render for KeepSheet {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let p = theme::palette();
        self.ensure_sizes(cx);
        let plan = self.plan.get().cloned();
        let comma = i18n::current_lang().code() == "fr";
        let free = driver::disk::free_bytes();
        // En mode saison, ce qui est COCHÉ : sa taille et son nombre.
        let picked = self.pick.as_ref().filter(|pick| pick.episodes.get().is_some());
        let bytes = match picked {
            Some(pick) => pick.total(),
            None => plan.as_ref().and_then(|plan| plan.bytes),
        };
        let size = format::bytes(bytes, comma);
        let caption = i18n::tr(if self.choices.light {
            "downloads:dialogSizeEstimated"
        } else {
            "downloads:dialogSizeExact"
        });
        let free_text = t!("downloads:dialogFreeSpace", size = format::bytes(free, comma));
        let tight = matches!((bytes, free), (Some(size), Some(free)) if size > free);
        let count = match picked {
            Some(pick) => pick.episode_count(),
            None => plan.as_ref().map_or(0, |plan| plan.count),
        };
        // `EpisodeChecklist` : seulement s'il y a plus d'un épisode (`sourceItems.length > 1`).
        let list = picked
            .filter(|pick| pick.seasons || pick.episodes.get().is_some_and(|episodes| episodes.cards.len() > 1))
            .and_then(|pick| {
                pick.episodes
                    .get()
                    .cloned()
                    .map(|episodes| (episodes, pick.unchecked.clone(), pick.sizes.clone(), pick.seasons))
            })
            .map(|(episodes, unchecked, sizes, seasons)| checklist::list(&episodes, (&unchecked, &sizes, seasons), cx));
        let start_label = if self.season || self.series {
            t!("downloads:dialogStartEpisodes", count = count)
        } else {
            i18n::tr(if self.episode {
                "downloads:episodeDownload"
            } else {
                "downloads:dialogStartMovie"
            })
        };
        let heading = if self.series {
            i18n::tr("downloads:dialogTitleSeries")
        } else if self.season {
            let all = plan.as_ref().map_or(count, |plan| plan.count);
            t!("downloads:dialogTitleSeason", count = all)
        } else {
            i18n::tr("downloads:dialogTitle")
        };
        let body = div()
            .flex()
            .flex_col()
            .gap(px(20.0))
            .px(px(24.0))
            .py(px(20.0))
            .children(scope::choice(self, cx))
            .children(list)
            .child(parts::quality(self, plan.as_ref(), cx))
            .child(parts::delete_row(self, cx))
            .children(self.refusal.clone().map(frame::refusal));
        div()
            .flex()
            .flex_col()
            .text_color(p.text_primary)
            .child(frame::header(
                heading,
                self.title.clone(),
                cx.listener(|_, _, _, cx| modal::close(cx)),
            ))
            .child(body)
            .child(frame::footer(
                frame::Footer {
                    size,
                    caption,
                    free: free_text,
                    tight,
                    start: start_label,
                    disabled: self.busy || plan.is_none() || count == 0,
                },
                cx.listener(|_, _, _, cx| modal::close(cx)),
                cx.listener(|sheet, _, _, cx| sheet.start(cx)),
            ))
    }
}
