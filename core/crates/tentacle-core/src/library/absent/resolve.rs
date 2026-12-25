//! TROUVER LE NOM ET L'AFFICHE d'un titre dont un serveur d'avant ne rend que la clé — gardé sur un autre appareil, ou
//! avant cette version. Trois sources, dans cet ordre, toutes déjà servies au compte :
//!
//! 1. les titres qu'il attend d'une extension de demandes (`titles.mine`) : nom, année, affiche d'un coup ;
//! 2. le serveur, qui sait nommer un titre TMDB (le verso d'une carte d'« Affiner ») ;
//! 3. la recherche de cette extension, à ce nom : le résultat de même identifiant donne l'année et l'affiche.
//!
//! En fond, par petits lots, une fois par titre et par lancement ; ce qui est trouvé se retient (`memory`), et la
//! liste se relit.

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

#[derive(Default)]
struct Tried(HashSet<String>);

/// Cherche ces titres en fond, ceux qui ne l'ont pas encore été.
pub fn in_background(context: &CoreContext, list: UserList, keys: Vec<String>) {
    let fresh: Vec<String> = context.with_state(|tried: &mut Tried| {
        let fresh = keys.into_iter().filter(|key| !tried.0.contains(key)).take(MOST);
        let fresh: Vec<String> = fresh.collect();
        tried.0.extend(fresh.iter().cloned());
        fresh
    });
    if fresh.is_empty() {
        return;
    }
    let context = context.clone();
    context.tasks.clone().spawn(async move {
        let awaited = my_titles(&context, lang(&context)).await;
        let (mut found, mut unknown) = (Vec::new(), Vec::new());
        for key in fresh {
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
        keep(&context, list, found).await;
        for lot in unknown.chunks(ABREAST) {
            let asked: Vec<Pin<Box<dyn Future<Output = Option<AbsentFace>> + '_>>> = (lot.iter())
                .map(|key| Box::pin(look_for(&context, key)) as Pin<Box<dyn Future<Output = _>>>)
                .collect();
            let found = join_all(asked).await.into_iter().flatten().collect();
            keep(&context, list, found).await;
        }
    });
}

async fn keep(context: &CoreContext, list: UserList, found: Vec<AbsentFace>) {
    if found.is_empty() {
        return;
    }
    let fresh = found.into_iter().map(|face| Kept { face, added_at: None });
    memory::remember(context, fresh.collect()).await;
    tell_list(context, list);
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
