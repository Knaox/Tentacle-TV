//! LES ALBUMS D'AILLEURS VUS DÉFILER, préparés quand le défilement s'arrête (`albumWarmup.ts`) : l'extension qui sait préparer
//! des albums reçoit UNE liste ; sinon la vue d'un seul est demandée d'avance, au compte-gouttes.

use std::collections::{HashMap, VecDeque};

use serde_json::Value;

use crate::context::CoreContext;
use crate::octave::extension::MusicProvider;
use crate::octave::extension::provider::read_extension;
use crate::octave::extension::requests::prefetch;

/// Les albums d'une liste envoyée à l'extension.
const SIGNAL_MAX: usize = 12;
/// La même liste, ou le même album, pas deux fois dans ce délai.
const DEDUP_MS: i64 = 10 * 60_000;
const FETCH_PER_MINUTE: usize = 4;
const MINUTE_MS: i64 = 60_000;

#[derive(Default)]
struct WarmBook {
    /// Les vues déjà demandées d'avance, et quand.
    sent: HashMap<String, i64>,
    fetches: VecDeque<i64>,
    last_signal: String,
    last_signal_at: i64,
    /// Les vues rendues depuis peu : rien à préparer.
    answered: HashMap<String, i64>,
}

/// Une vue vient d'être rendue.
pub(super) fn answered(context: &CoreContext, target: &str) {
    let now = context.now_ms();
    context.with_state(|book: &mut WarmBook| {
        book.answered.retain(|_, at| now - *at < MINUTE_MS);
        book.answered.insert(target.to_owned(), now);
    });
}

/// Un album à préparer : la clé de sa vue, son identifiant chez l'extension.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Candidate {
    target: String,
    id: String,
}

/// Ceux de CETTE extension, lisibles, une fois chacun (`warmCandidates`). PUR.
fn candidates(albums: &[Value], plugin_id: &str) -> Vec<Candidate> {
    let mut out: Vec<Candidate> = Vec::new();
    for album in albums {
        let external = &album["external"];
        if album["jellyfinId"].is_string() || external["pluginId"] != plugin_id || !album["unavailable"].is_null() {
            continue;
        }
        let Some(id) = external["id"].as_str() else { continue };
        let target = format!("ext:{plugin_id}:{id}");
        if out.iter().all(|known| known.target != target) {
            out.push(Candidate {
                target,
                id: id.to_owned(),
            });
        }
    }
    out
}

impl WarmBook {
    fn fresh(&self, target: &str, now: i64) -> bool {
        self.answered.get(target).is_some_and(|at| now - at < MINUTE_MS)
    }

    /// La liste à signaler ; vide : rien de neuf depuis la dernière.
    fn signal(&mut self, seen: Vec<Candidate>, now: i64) -> Vec<Candidate> {
        let list: Vec<Candidate> = seen
            .into_iter()
            .filter(|one| !self.fresh(&one.target, now))
            .take(SIGNAL_MAX)
            .collect();
        let joined = list
            .iter()
            .map(|one| one.target.as_str())
            .collect::<Vec<_>>()
            .join("\n");
        if list.is_empty() || (joined == self.last_signal && now - self.last_signal_at < DEDUP_MS) {
            return Vec::new();
        }
        self.last_signal = joined;
        self.last_signal_at = now;
        list
    }

    /// La vue à demander d'avance : une par arrêt, quatre par minute.
    fn fetch(&mut self, seen: Vec<Candidate>, now: i64) -> Option<String> {
        self.sent.retain(|_, at| now - *at < DEDUP_MS);
        while self.fetches.front().is_some_and(|at| now - at >= MINUTE_MS) {
            self.fetches.pop_front();
        }
        if self.fetches.len() >= FETCH_PER_MINUTE {
            return None;
        }
        let one = seen
            .into_iter()
            .find(|one| !self.sent.contains_key(&one.target) && !self.fresh(&one.target, now))?;
        self.sent.insert(one.target.clone(), now);
        self.fetches.push_back(now);
        Some(one.target)
    }
}

fn takes_albums(provider: &MusicProvider) -> bool {
    provider.route("prefetch").is_some() && provider.music.get("prefetchAlbums") == Some(&Value::Bool(true))
}

/// Le défilement s'est arrêté sur ces albums. Rend les vues que l'écran demande d'avance ; vide : rien à faire de plus.
pub async fn albums_shown(context: &CoreContext, albums: &[Value]) -> Vec<String> {
    let Some(provider) = read_extension(context).await.ok().flatten() else {
        return Vec::new();
    };
    if provider.route("album").is_none() {
        return Vec::new();
    }
    let seen = candidates(albums, &provider.plugin_id);
    let now = context.now_ms();
    if !takes_albums(&provider) {
        return context
            .with_state(|book: &mut WarmBook| book.fetch(seen, now))
            .into_iter()
            .collect();
    }
    let ids: Vec<String> = context
        .with_state(|book: &mut WarmBook| book.signal(seen, now))
        .into_iter()
        .map(|one| one.id)
        .collect();
    // Un conseil : son échec ne se voit jamais, et l'écran n'a pas à l'attendre.
    let task = context.clone();
    context
        .tasks
        .spawn(async move { prefetch(&task, &provider, &ids, "albums").await });
    Vec::new()
}
