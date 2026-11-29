//! Ce que MONTRE une liste de titres (une playlist, « Titres likés ») — le
//! port de `octave/lists/listView.ts` : triée par la préférence du compte
//! (l'ordre naturel départage, `sort_list`), puis filtrée et cherchée ; les
//! filtres qui ont un sens pour CETTE liste ; les tris offerts ; pourquoi le
//! glisser n'est pas possible. Le cœur rend des RANGS de l'ordre naturel :
//! l'écran garde ses titres et les montre dans cet ordre.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::list_order::{MUSIC_LIST_SORT_KEYS, MusicListNewcomers, MusicListPrefs};
use super::list_sort::{MusicListSubject, fold, list_alias, sort_list};
use crate::host::{HostError, HostServices};

pub const LIST_FILTERS: [&str; 4] = ["all", "library", "elsewhere", "unplayed"];
/// Sans écoutes connues, ces tris ne montreraient rien.
const LISTEN_SORTS: [&str; 3] = ["plays", "lastPlayed", "added"];

/// Une rangée de la liste, dans l'ordre NATUREL de la source.
#[derive(Clone, Debug, Default, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase", default)]
#[ts(export, export_to = "octave/")]
pub struct ListViewRow {
    /// Ce que le titre offre au tri (son premier artiste, ses statistiques…) ;
    /// `recording` : son MBID d'enregistrement, le cœur en tire l'identité.
    #[serde(flatten)]
    pub subject: MusicListSubject,
    /// TOUS ses artistes : la recherche les lit tous.
    pub artists: Vec<String>,
    /// Le titre est dans la bibliothèque (`availability === "library"`).
    pub library: bool,
}

/// La liste et l'état de son écran.
#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, export_to = "octave/")]
pub struct ListViewAsk {
    pub rows: Vec<ListViewRow>,
    pub prefs: MusicListPrefs,
    /// Ce qui est tapé dans la recherche de la liste.
    #[serde(default)]
    pub query: String,
    /// Le filtre choisi : « all », « library », « elsewhere », « unplayed ».
    #[serde(default)]
    #[ts(optional)]
    pub filter: Option<String>,
    /// Une playlist partagée : un titre que l'ordre ne connaît pas va à la fin.
    #[serde(default)]
    pub newcomers: MusicListNewcomers,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export, export_to = "octave/")]
pub struct ListViewTold {
    /// Les rangs naturels MONTRÉS, dans l'ordre.
    pub order: Vec<usize>,
    /// Les filtres qui ont un sens pour cette liste (« all » toujours en tête).
    pub filters: Vec<String>,
    /// Le filtre appliqué : celui choisi, « all » s'il n'a pas de sens ici.
    pub filter: String,
    /// Pourquoi le glisser n'est pas possible : « search », « filter », ou rien.
    pub block: Option<String>,
    /// Les tris offerts, dans l'ordre du contrat.
    pub sorts: Vec<String>,
}

/// Les mots tapés, repliés (« Beyoncé » se trouve en tapant « beyonce »).
pub fn search_tokens(query: &str) -> Vec<String> {
    let folded = fold(query);
    if folded.is_empty() {
        Vec::new()
    } else {
        folded.split(' ').map(str::to_owned).collect()
    }
}

/// Chaque mot tapé est dans le titre, un artiste ou l'album.
fn row_matches(row: &ListViewRow, tokens: &[String]) -> bool {
    if tokens.is_empty() {
        return true;
    }
    let mut parts = vec![row.subject.title.as_str()];
    parts.extend(row.artists.iter().map(String::as_str));
    parts.push(row.subject.album.as_str());
    let haystack = fold(&parts.join(" "));
    tokens.iter().all(|token| haystack.contains(token.as_str()))
}

fn plays(row: &ListViewRow) -> f64 {
    row.subject.stats.as_ref().and_then(|stats| stats.plays).unwrap_or(0.0)
}

fn row_in_filter(row: &ListViewRow, filter: &str) -> bool {
    match filter {
        "library" => row.library,
        "elsewhere" => !row.library,
        "unplayed" => plays(row) == 0.0,
        _ => true,
    }
}

/// Les filtres qui ont un sens (jamais une puce qui ne garde rien ou garde tout).
pub fn useful_filters(rows: &[ListViewRow]) -> Vec<String> {
    let elsewhere = rows.iter().any(|row| !row.library);
    let library = rows.iter().any(|row| row.library);
    let played = rows.iter().any(|row| plays(row) > 0.0);
    let unplayed = rows.iter().any(|row| plays(row) == 0.0);
    LIST_FILTERS
        .iter()
        .filter(|filter| match **filter {
            "all" => true,
            "unplayed" => played && unplayed,
            _ => elsewhere && library,
        })
        .map(|filter| (*filter).to_owned())
        .collect()
}

/// Pourquoi le glisser n'est pas possible (`None` : il l'est).
pub fn reorder_block(query: &str, filter: &str) -> Option<String> {
    if !search_tokens(query).is_empty() {
        return Some("search".to_owned());
    }
    (filter != "all").then(|| "filter".to_owned())
}

pub async fn list_view(services: &HostServices, ask: &ListViewAsk) -> Result<ListViewTold, HostError> {
    let filters = useful_filters(&ask.rows);
    let wanted = ask.filter.as_deref().unwrap_or("all");
    let filter = if filters.iter().any(|known| known == wanted) {
        wanted
    } else {
        "all"
    };
    // L'identité de l'ordre personnalisé : le MBID reçu, sinon « titre | artiste » replié (`listAlias`, idempotent).
    let subjects: Vec<MusicListSubject> = ask
        .rows
        .iter()
        .map(|row| {
            let mut subject = row.subject.clone();
            subject.recording = list_alias(subject.recording.as_deref(), &subject.title, &subject.artist);
            subject
        })
        .collect();
    let sorted = sort_list(services, &subjects, &ask.prefs, ask.newcomers).await?;
    let tokens = search_tokens(&ask.query);
    let order = sorted
        .into_iter()
        .filter(|index| row_in_filter(&ask.rows[*index], filter) && row_matches(&ask.rows[*index], &tokens))
        .collect();
    let known = ask.rows.iter().any(|row| row.subject.stats.is_some());
    let sorts = MUSIC_LIST_SORT_KEYS
        .iter()
        .filter(|sort| known || !LISTEN_SORTS.contains(sort))
        .map(|sort| (*sort).to_owned())
        .collect();
    Ok(ListViewTold {
        order,
        filters,
        filter: filter.to_owned(),
        block: reorder_block(&ask.query, filter),
        sorts,
    })
}
