//! LES CASES d'une saison — `DownloadChecklists.tsx` (`EpisodeChecklist`) : un épisode par ligne, sa case
//! (`ui-check`), « 3. Le nom » (la feuille nomme déjà la saison), sa taille ; un épisode déjà sur
//! l'appareil n'est pas cochable et porte « Téléchargé ». Les épisodes viennent du moteur
//! (`FicheRow::Episodes`), ce qui est déjà gardé de sa liste (`List`), la taille de chacun de son plan.
use std::collections::{HashMap, HashSet};

use gpui::{Context, Div, SharedString, div, prelude::*, px};
use tentacle_client::{
    Client, FicheAnswer, FicheCard, FicheIntent, FicheRow, LibraryAnswer, LibraryIntent, OfflineAnswer,
    OfflineEngineAnswer, OfflineEngineIntent, OfflineIntent, Refused,
};
use tentacle_gpui_kit::components::{check, eyebrow};
use tentacle_gpui_kit::{Icon, bench, i18n, icon, t, theme};

use super::ask::{self, Choices};
use super::sheet::KeepSheet;
use crate::format;

/// Ce que la liste montre : les épisodes, ceux déjà gardés.
#[derive(Clone, Default)]
pub struct Episodes {
    pub cards: Vec<FicheCard>,
    pub on_device: HashSet<String>,
    /// Les épisodes déjà sur l'appareil, par saison (`SeasonChecklist` : une saison complète est verrouillée).
    pub kept_by_season: HashMap<String, usize>,
}

impl Episodes {
    /// Les épisodes d'une saison (une ligne du mode série) qui ne sont PAS encore sur l'appareil ;
    /// `None` : son compte est inconnu.
    pub fn season_left(&self, card: &FicheCard) -> Option<usize> {
        let total = card.episode_count? as usize;
        Some(total.saturating_sub(self.kept_by_season.get(&card.id).copied().unwrap_or(0)))
    }

    /// La ligne est-elle verrouillée : l'épisode est gardé, ou toute la saison l'est.
    pub fn locked(&self, card: &FicheCard, seasons: bool) -> bool {
        if seasons {
            self.season_left(card) == Some(0) && card.episode_count.unwrap_or(0.0) > 0.0
        } else {
            self.on_device.contains(&card.id)
        }
    }
}

/// `FicheRow::Episodes` de cette saison (ou `FicheRow::Seasons` de la série), puis la liste de l'appareil.
pub async fn episodes(client: Client, series_id: String, season_id: Option<String>) -> Result<Episodes, Refused> {
    let row = match season_id {
        Some(season_id) => FicheRow::Episodes { series_id, season_id },
        None => FicheRow::Seasons { series_id },
    };
    let cards = match client.ask(LibraryIntent::Fiche(FicheIntent::FicheRow { row })).await? {
        LibraryAnswer::Fiche(FicheAnswer::FicheRow(cards)) => cards,
        _ => return Err(Refused::internal()),
    };
    let entries = match client
        .ask(OfflineIntent::Engine(Box::new(OfflineEngineIntent::List)))
        .await
    {
        Ok(OfflineAnswer::Engine(answer)) => match *answer {
            OfflineEngineAnswer::List(entries) => entries,
            _ => Vec::new(),
        },
        _ => Vec::new(),
    };
    let mut kept_by_season = HashMap::new();
    for season in entries.iter().filter_map(|entry| entry.season_id.clone()) {
        *kept_by_season.entry(season).or_insert(0) += 1;
    }
    let on_device = entries.into_iter().map(|entry| entry.file.item_id).collect();
    Ok(Episodes {
        cards,
        on_device,
        kept_by_season,
    })
}

/// La taille de chaque épisode (son plan), l'un après l'autre.
pub async fn sizes(client: Client, ids: Vec<String>, choices: Choices, lang: String) -> HashMap<String, i64> {
    let mut sizes = HashMap::new();
    for id in ids {
        if let Ok(plan) = ask::plan(client.clone(), id.clone(), choices.clone(), lang.clone()).await
            && let Some(bytes) = plan.bytes
        {
            sizes.insert(id, bytes);
        }
    }
    sizes
}

/// Une ligne (`Row` : `rounded-field px-2.5 py-2 gap-3`).
fn row(
    card: &FicheCard,
    (checked, locked, seasons, left): (bool, bool, bool, Option<usize>),
    size: Option<String>,
    cx: &mut Context<KeepSheet>,
) -> impl IntoElement {
    let p = theme::palette();
    let id = card.id.clone();
    let label = if seasons {
        season_label(card)
    } else {
        let prefix = card
            .index_number
            .map(|number| format!("{number}. "))
            .unwrap_or_default();
        format!("{prefix}{}", card.name)
    };
    // Une saison : « 3 épisodes · 77 Mio » (`SeasonChecklist`).
    let size = if seasons {
        // Ce qui reste à garder ; une saison complète dit tous ses épisodes.
        let count = match left {
            Some(0) | None => card.episode_count.map(|count| count as i64),
            Some(left) => Some(left as i64),
        }
        .map(|count| t!("downloads:episodesCount", count = count));
        let parts: Vec<String> = count.into_iter().chain(size).collect();
        (!parts.is_empty()).then(|| parts.join(" · "))
    } else {
        size
    };
    let name = SharedString::from(format!("offline.keep.episode.{}", card.id));
    div()
        .id(name.clone())
        .relative()
        .children(bench::probe(name))
        .flex()
        .w_full()
        .items_center()
        .gap(px(12.0))
        .rounded(theme::RADIUS_MD)
        .px(px(10.0))
        .py(px(8.0))
        .when(!locked, |line| {
            line.cursor_pointer()
                .hover(|style| style.bg(p.fill_faint))
                .on_click(cx.listener(move |sheet, _, _, cx| sheet.toggle_episode(&id, cx)))
        })
        .child(if locked {
            muted_check().into_any_element()
        } else {
            check(checked).into_any_element()
        })
        .child(
            div()
                .flex_1()
                .min_w_0()
                .truncate()
                .text_size(px(14.0))
                .text_color(if locked { p.text_tertiary } else { p.text_primary })
                .child(label),
        )
        .when(locked, |line| {
            line.child(
                div()
                    .flex_none()
                    .px(px(8.0))
                    .py(px(2.0))
                    .rounded(theme::RADIUS_PILL)
                    .bg(p.status_success_bg)
                    .text_size(px(12.0))
                    .text_color(p.status_success_fg)
                    .child(i18n::tr("downloads:downloadedBadge")),
            )
        })
        .children(size.map(|size| {
            div()
                .flex_none()
                .text_size(px(12.0))
                .text_color(p.text_tertiary)
                .child(size)
        }))
}

/// La case d'une ligne verrouillée (`CheckBox` muet) : cochée, en gris (`fill-strong`, encre secondaire).
fn muted_check() -> impl IntoElement {
    let p = theme::palette();
    div()
        .size(px(20.0))
        .flex_none()
        .flex()
        .items_center()
        .justify_center()
        .rounded(theme::RADIUS_SM)
        .bg(p.fill_strong)
        .child(icon(Icon::CheckBold, px(13.0), p.text_secondary))
}

/// « Saison 2 » : le numéro de la carte, sinon celui qui termine son nom (`groupBySeason` : « Saison 0 » pour les bonus).
fn season_label(card: &FicheCard) -> String {
    let number = card
        .index_number
        .or_else(|| card.name.rsplit(' ').next().and_then(|last| last.parse::<f64>().ok()));
    match number {
        Some(number) if number >= 0.0 => t!("downloads:seasonLabel", num = number),
        _ => card.name.clone(),
    }
}

/// La liste (`LIST` : `rounded-tile bg-surface-2 p-1`, 224 de haut au plus), et « N déjà sur la machine ».
pub fn list(
    episodes: &Episodes,
    (unchecked, sizes, seasons): (&HashSet<String>, &HashMap<String, i64>, bool),
    cx: &mut Context<KeepSheet>,
) -> Div {
    let p = theme::palette();
    let comma = i18n::current_lang().code() == "fr";
    let already = episodes
        .cards
        .iter()
        .filter(|card| !seasons && episodes.on_device.contains(&card.id))
        .count();
    let rows: Vec<_> = episodes
        .cards
        .iter()
        .map(|card| {
            let locked = episodes.locked(card, seasons);
            // Une saison complète ne dit pas de taille (rien ne part) ; un épisode gardé, la sienne.
            let size = sizes
                .get(&card.id)
                .filter(|_| !(locked && seasons))
                .map(|bytes| format::bytes(Some(*bytes), comma));
            let left = seasons.then(|| episodes.season_left(card)).flatten();
            row(card, (!unchecked.contains(&card.id), locked, seasons, left), size, cx).into_any_element()
        })
        .collect();
    div()
        .flex()
        .flex_col()
        .gap(px(8.0))
        // `SeasonChecklist` : « Saisons à télécharger » au-dessus de la liste.
        .when(seasons, |list| {
            list.child(eyebrow(i18n::tr("downloads:seasonsPickerLabel")))
        })
        .child(
            div()
                .id("offline.keep.episodes")
                .max_h(px(224.0))
                .overflow_y_scroll()
                .rounded(theme::RADIUS_XL)
                .bg(p.surface_2)
                .p(px(4.0))
                .children(rows),
        )
        .when(already > 0, |list| {
            list.child(
                div()
                    .text_size(px(12.0))
                    .text_color(p.text_tertiary)
                    .child(t!("downloads:alreadyOnDevice", count = already)),
            )
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn season(id: &str, episodes: f64) -> FicheCard {
        serde_json::from_value(serde_json::json!({
            "id": id, "kind": "Season", "name": "Saison", "wide": false,
            "progressPercent": 0.0, "watched": false, "selected": false, "episodeCount": episodes,
        }))
        .expect("une carte de saison")
    }

    #[test]
    fn une_saison_entierement_gardee_est_verrouillee() {
        let cards = vec![season("s1", 3.0), season("s2", 4.0)];
        let episodes = Episodes {
            cards: cards.clone(),
            on_device: HashSet::new(),
            kept_by_season: HashMap::from([("s1".to_owned(), 3), ("s2".to_owned(), 1)]),
        };
        assert!(episodes.locked(&cards[0], true));
        assert!(!episodes.locked(&cards[1], true));
        assert_eq!(episodes.season_left(&cards[1]), Some(3));
        // Une liste d'épisodes : verrou par identifiant.
        assert!(!episodes.locked(&cards[0], false));
    }
}
