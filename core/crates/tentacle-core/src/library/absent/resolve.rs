//! TROUVER LE NOM ET L'AFFICHE d'un titre dont un serveur d'avant ne rend que la clé — gardé sur un autre appareil, ou
//! avant cette version. Trois sources, dans cet ordre, toutes déjà servies au compte :
//!
//! 1. les titres qu'il attend d'une extension de demandes (`titles.mine`) : nom, année, affiche d'un coup ;
//! 2. le serveur, qui sait nommer un titre TMDB (le verso d'une carte d'« Affiner ») ;
//! 3. la recherche de cette extension, à ce nom : le résultat de même identifiant donne l'année et l'affiche.
//!
//! En fond, un lot à la fois — quatre titres de front, jamais plus, même pour des dizaines de coups de cœur —, une fois
//! par titre et par lancement ; ce qui est trouvé se retient (`memory`), et la liste se relit de loin en loin.

use std::collections::HashSet;
use std::future::Future;
use std::pin::Pin;

use serde_json::Value;

use super::face::AbsentFace;
use super::memory::{self, Kept};
use super::read::lang;
use crate::context::CoreContext;
use crate::extensions::remote::search::{ExternalSearchAsk, external_search};
use crate::extensions::remote::titles::my_titles;
use crate::extensions::search::ExternalKind;
use crate::extensions::titles::parse_title_key;
use crate::library::live::gesture::tell_list;
use crate::library::remote::account::UserList;
use crate::library::remote::fetch::join_all;

/// Combien de titres se cherchent de front, et par lecture de la liste.
const ABREAST: usize = 4;
const MOST: usize = 60;
/// La recherche d'une extension peut s'étoffer : on repasse, pas indéfiniment.
const PASSES: u32 = 4;

/// La liste se relit une fois toutes les tant de trouvailles : elle est lue chez Jellyfin en entier.
const TELL_EVERY: usize = 12;

/// Ce qui a été cherché, et qui cherche : un seul lot à la fois, toutes listes confondues.
#[derive(Default)]
struct Search {
    tried: HashSet<String>,
    running: bool,
    /// Les listes qui ont demandé pendant un lot : elles se relisent quand il finit.
    waiting: HashSet<UserList>,
}

impl Search {
    /// Le prochain lot ; vide : rien de neuf, ou un autre est en cours. PUR.
    fn next(&mut self, list: UserList, keys: Vec<String>) -> Vec<String> {
        let fresh = keys.into_iter().filter(|key| !self.tried.contains(key));
        let fresh: Vec<String> = fresh.take(MOST).collect();
        if fresh.is_empty() {
            return fresh;
        }
        if self.running {
            self.waiting.insert(list);
            return Vec::new();
        }
        self.running = true;
        self.tried.extend(fresh.iter().cloned());
        fresh
    }

    /// Le lot est fini : les listes à relire — la sienne si elle a du neuf ou d'autres titres à chercher. PUR.
    fn done(&mut self, list: UserList, more: bool) -> Vec<UserList> {
        self.running = false;
        let mut lists: HashSet<UserList> = self.waiting.drain().collect();
        if more {
            lists.insert(list);
        }
        lists.into_iter().collect()
    }
}

/// Cherche ces titres en fond, ceux qui ne l'ont pas encore été.
pub fn in_background(context: &CoreContext, list: UserList, keys: Vec<String>) {
    let lot = context.with_state(|search: &mut Search| search.next(list, keys));
    if lot.is_empty() {
        return;
    }
    let context = context.clone();
    context.tasks.clone().spawn(async move {
        let full = lot.len() == MOST;
        let untold = search(&context, list, lot).await;
        let lists = context.with_state(|search: &mut Search| search.done(list, full || untold));
        for list in lists {
            tell_list(&context, list);
        }
    });
}

/// Un lot ; vrai : des trouvailles que la liste n'a pas encore apprises.
async fn search(context: &CoreContext, list: UserList, lot: Vec<String>) -> bool {
    let awaited = my_titles(context, lang(context)).await;
    let (mut found, mut unknown) = (Vec::new(), Vec::new());
    for key in lot {
        match awaited.iter().find(|title| title.key == key) {
            Some(title) if title.image_url.is_some() => found.push(AbsentFace {
                key,
                title: title.title.clone(),
                year: title.year.and_then(|year| i32::try_from(year).ok()),
                poster_url: title.image_url.clone(),
                ..AbsentFace::default()
            }),
            _ => unknown.push(key),
        }
    }
    let mut untold = keep(context, found).await;
    for few in unknown.chunks(ABREAST) {
        let asked: Vec<Pin<Box<dyn Future<Output = Option<AbsentFace>> + '_>>> = (few.iter())
            .map(|key| Box::pin(look_for(context, key)) as Pin<Box<dyn Future<Output = _>>>)
            .collect();
        untold += keep(context, join_all(asked).await.into_iter().flatten().collect()).await;
        if untold >= TELL_EVERY {
            untold = 0;
            tell_list(context, list);
        }
    }
    untold > 0
}

/// Retient ces titres ; rend combien.
async fn keep(context: &CoreContext, found: Vec<AbsentFace>) -> usize {
    let count = found.len();
    if count > 0 {
        let fresh = found.into_iter().map(|face| Kept { face, added_at: None });
        memory::remember(context, fresh.collect()).await;
    }
    count
}

/// Un titre par son nom, puis par la recherche ; `None` : personne ne sait le nommer.
async fn look_for(context: &CoreContext, key: &str) -> Option<AbsentFace> {
    let parsed = parse_title_key(key)?;
    let path = format!("/api/swipe/details/{}/{}", parsed.media_type.as_str(), parsed.tmdb_id);
    let told: Value = context
        .tentacle()
        .ok()?
        .get_with(&path, &[("lang", lang(context))])
        .await
        .ok()?;
    let title = told.get("title").and_then(Value::as_str)?.trim().to_owned();
    if title.is_empty() {
        return None;
    }
    let mut face = AbsentFace {
        key: key.to_owned(),
        title: title.clone(),
        runtime_minutes: told.get("runtimeMinutes").and_then(Value::as_f64),
        ..AbsentFace::default()
    };
    let mut ask = ExternalSearchAsk {
        query: title,
        lang: lang(context).to_owned(),
        limit: 20,
        kind: Some(if face.is_series() {
            ExternalKind::Series
        } else {
            ExternalKind::Movie
        }),
        ..ExternalSearchAsk::default()
    };
    for pass in 0..PASSES {
        ask.updates = pass;
        let answer = external_search(context, &ask).await;
        let same = answer
            .results
            .iter()
            .flat_map(|result| &result.items)
            .find(|item| item.tmdb_id == Some(parsed.tmdb_id));
        if let Some(item) = same {
            face.year = item.year.map(|year| year as i32);
            face.poster_url.clone_from(&item.image_url);
            break;
        }
        match answer.retry_ms {
            Some(wait) => context.timers.wait(wait.into()).await,
            None => break,
        }
    }
    Some(face)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn keys(count: usize) -> Vec<String> {
        (1..=count).map(|id| format!("movie:{id}")).collect()
    }

    #[test]
    fn one_batch_at_a_time_and_each_title_once() {
        let mut search = Search::default();
        assert_eq!(search.next(UserList::Favorites, keys(100)).len(), MOST);
        // La liste se relit pendant le lot, l'autre page s'ouvre : personne ne cherche de plus.
        assert!(search.next(UserList::Favorites, keys(100)).is_empty());
        assert!(search.next(UserList::Watchlist, vec!["tv:7".into()]).is_empty());
        let mut lists = search.done(UserList::Favorites, false);
        lists.sort_by_key(|list| *list == UserList::Watchlist);
        assert_eq!(lists, [UserList::Favorites, UserList::Watchlist]);
        // Le reste, puis plus rien : une page relue sans titre neuf ne demande rien.
        assert_eq!(search.next(UserList::Favorites, keys(100)).len(), 100 - MOST);
        assert!(search.done(UserList::Favorites, false).is_empty());
        assert!(search.next(UserList::Favorites, keys(100)).is_empty());
        assert!(!search.running && search.waiting.is_empty());
    }
}
