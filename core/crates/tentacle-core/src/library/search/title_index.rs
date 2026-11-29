//! L'INDEX des titres de la bibliothèque, pour la recherche tolérante aux
//! fautes en connexion directe (F-26) : les noms de tous les films, séries et
//! collections que le compte voit, lus chez Jellyfin par pages, gardés dix
//! minutes en mémoire (quelques Mo pour vingt mille titres).
//!
//! Rien de lent à la frappe : l'index se charge EN FOND à la première
//! recherche ; une saisie ne l'attend que brièvement (`WAIT_MS`) — une petite
//! bibliothèque l'a aussitôt, une grande répond d'abord à la lettre et tolère
//! dès la frappe suivante. Périmé, il sert encore pendant qu'il se relit.

use std::collections::HashSet;
use std::rc::Rc;

use serde_json::Value;

use super::fuzzy::{IndexedTitle, tolerant_ids, worth_tolerance};
use crate::context::CoreContext;
use crate::library::remote::fetch::Remote;

const TTL_MS: i64 = 600_000;
const PAGE: usize = 5_000;
/// Au-delà, la suite de la bibliothèque n'est pas relue (une borne de mémoire et de temps).
const MAX_TITLES: usize = 60_000;
/// Ce qu'une saisie attend d'un index en cours de chargement, par pas.
const WAIT_STEP_MS: u64 = 50;
const WAIT_STEPS: usize = 7;

/// L'index gardé : à qui il est, quand il a été lu.
#[derive(Default)]
pub struct TitleIndexState {
    owner: String,
    loaded_at: i64,
    titles: Option<Rc<Vec<IndexedTitle>>>,
    loading: bool,
}

fn indexed(item: &Value) -> Option<IndexedTitle> {
    let id = item.get("Id").and_then(Value::as_str)?;
    let name = item.get("Name").and_then(Value::as_str)?;
    let original = item.get("OriginalTitle").and_then(Value::as_str);
    Some(IndexedTitle::new(id, name, original))
}

/// Lit les noms de la bibliothèque, par pages. Une panne : ce qui a été lu (ou rien).
async fn load(remote: &Remote) -> Option<Vec<IndexedTitle>> {
    let mut titles = Vec::new();
    let limit = PAGE.to_string();
    while titles.len() < MAX_TITLES {
        let start = titles.len().to_string();
        let query = [
            ("Recursive", "true"),
            ("IncludeItemTypes", "Movie,Series,BoxSet"),
            ("Fields", "OriginalTitle"),
            ("SortBy", "SortName"),
            ("EnableImages", "false"),
            ("EnableUserData", "false"),
            ("EnableTotalRecordCount", "false"),
            ("StartIndex", start.as_str()),
            ("Limit", limit.as_str()),
        ];
        let page: Result<Value, _> = remote.get(&remote.user_path("Items"), &query).await;
        let Ok(page) = page else {
            break;
        };
        let rows = page.get("Items").and_then(Value::as_array).cloned().unwrap_or_default();
        titles.extend(rows.iter().filter_map(indexed));
        if rows.len() < PAGE {
            return Some(titles);
        }
    }
    (!titles.is_empty()).then_some(titles)
}

fn owner_of(remote: &Remote) -> String {
    format!("{}|{}", remote.user_id, remote.jellyfin.access().base_url)
}

/// Lance la lecture en fond si personne ne lit déjà pour ce compte.
fn refresh(context: &CoreContext, owner: &str) {
    let started = context.with_state(|state: &mut TitleIndexState| {
        if state.loading && state.owner == owner {
            return false;
        }
        if state.owner != owner {
            // Un autre compte : son index n'est pas le nôtre.
            *state = TitleIndexState {
                owner: owner.to_owned(),
                ..TitleIndexState::default()
            };
        }
        state.loading = true;
        true
    });
    if !started {
        return;
    }
    let (context, owner) = (context.clone(), owner.to_owned());
    // La poignée lâchée, la tâche continue seule.
    let _ = context.clone().tasks.spawn(async move {
        let titles = match Remote::open(&context) {
            Ok(remote) if owner_of(&remote) == owner => load(&remote).await,
            _ => None,
        };
        let now = context.now_ms();
        context.with_state(|state: &mut TitleIndexState| {
            if state.owner != owner {
                return;
            }
            state.loading = false;
            if let Some(titles) = titles {
                state.titles = Some(Rc::new(titles));
                state.loaded_at = now;
            }
        });
    });
}

/// L'index du compte de la session : celui qu'on a (relu en fond s'il est périmé), sinon
/// celui qui arrive dans l'instant ; `None` : pas encore là — la saisie suivante l'aura.
pub async fn title_index(context: &CoreContext, remote: &Remote) -> Option<Rc<Vec<IndexedTitle>>> {
    let owner = owner_of(remote);
    let now = context.now_ms();
    let held = |state: &TitleIndexState| {
        (state.owner == owner)
            .then(|| {
                state
                    .titles
                    .clone()
                    .map(|titles| (titles, now - state.loaded_at < TTL_MS))
            })
            .flatten()
    };
    match context.read_state(held) {
        Some((titles, true)) => return Some(titles),
        Some((titles, false)) => {
            refresh(context, &owner);
            return Some(titles);
        }
        None => refresh(context, &owner),
    }
    for _ in 0..WAIT_STEPS {
        context.timers.wait(WAIT_STEP_MS).await;
        if let Some((titles, _)) = context.read_state(held) {
            return Some(titles);
        }
    }
    None
}

/// Les titres qui répondent à la saisie à une faute près, hors ceux que Jellyfin a déjà trouvés
/// (`found`, ses lignes) : leurs identifiants, `room` au plus, les moins fautifs d'abord.
pub async fn tolerant_ids_for(
    context: &CoreContext,
    remote: &Remote,
    query: &str,
    found: &[Value],
    room: usize,
) -> Vec<String> {
    if room == 0 || !worth_tolerance(query) {
        return Vec::new();
    }
    let Some(index) = title_index(context, remote).await else {
        return Vec::new();
    };
    let known: HashSet<&str> = found
        .iter()
        .filter_map(|row| row.get("Id").and_then(Value::as_str))
        .collect();
    let known: Vec<&str> = known.into_iter().collect();
    tolerant_ids(&index, query, &known, room)
}

/// Range des lignes dans l'ordre de ces identifiants (Jellyfin les rend dans le sien).
pub fn in_order(mut rows: Vec<Value>, ids: &[String]) -> Vec<Value> {
    rows.sort_by_key(|row| {
        let id = row.get("Id").and_then(Value::as_str).unwrap_or("");
        ids.iter().position(|known| known == id).unwrap_or(usize::MAX)
    });
    rows
}
