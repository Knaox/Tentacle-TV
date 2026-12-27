//! « LANCER LA SOIRÉE » : des titres choisis à lire à la suite. La liste la pose, le lecteur la suit : le titre
//! d'après y prend la place de l'épisode suivant. Un titre ouvert hors de la soirée ne la suit pas, et ne l'arrête
//! pas : y revenir la reprend. Rien n'est gardé d'un lancement à l'autre.
use std::future::Future;
use std::pin::Pin;

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::context::CoreContext;
use crate::door::Refusal;
use crate::library::absent::merge::is_absent;
use crate::library::cards::image_url::CardImageSizes;
use crate::library::detail::watch_state::{SeriesPlayTarget, WatchStatus, series_play_target};
use crate::library::remote::card_model::{CardModel, CardOptions};
use crate::library::remote::cards::build_cards;
use crate::library::remote::cards_door::by_ids;
use crate::library::remote::detail::series_watch_state;
use crate::library::remote::fetch::{Remote, join_all};

/// Une soirée ne va pas plus loin.
pub const MOST: usize = 40;

/// Un titre de la soirée, ce qu'il faut pour l'annoncer et l'ouvrir.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct EveningTitle {
    /// Ce qui se LIT : le film, ou l'épisode à reprendre d'une série.
    pub item_id: String,
    pub name: String,
    /// Le nom de la série d'un épisode.
    pub series: Option<String>,
    /// Son décor (16:9), sinon son affiche.
    pub image: Option<String>,
}

/// La soirée en cours, et ce qui entoure un titre. PUR.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Evening(pub Vec<EveningTitle>);

impl Evening {
    pub const fn none() -> Self {
        Self(Vec::new())
    }

    /// Ce qui suit ce titre ; `None` : il n'en est pas, ou c'est le dernier.
    pub fn after(&self, item_id: &str) -> Option<EveningTitle> {
        self.neighbour(item_id, 1)
    }

    /// Ce qui le précède.
    pub fn before(&self, item_id: &str) -> Option<EveningTitle> {
        self.neighbour(item_id, -1)
    }

    fn neighbour(&self, item_id: &str, step: isize) -> Option<EveningTitle> {
        let at = self.0.iter().position(|title| title.item_id == item_id)?;
        self.0.get(at.checked_add_signed(step)?).cloned()
    }
}

/// Ce qui entoure un titre dans la soirée.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct EveningAround {
    pub previous: Option<EveningTitle>,
    pub next: Option<EveningTitle>,
}

/// Les titres d'une soirée : ceux qui se montrent, dans leur ordre ; ceux qui sont vus n'en sont pas, sauf si l'on
/// ne montre qu'eux ; un titre à la demande n'a encore rien à lire. PUR.
pub fn chosen(cards: impl IntoIterator<Item = CardModel>, watched_only: bool) -> Vec<CardModel> {
    (cards.into_iter())
        .filter(|card| !is_absent(&card.item))
        .filter(|card| watched_only || card.watch_status != WatchStatus::Watched)
        .take(MOST)
        .collect()
}

/// Un titre retenu, ce que la soirée en lit : `item_id` est le film, l'épisode, ou celui qu'une série attend. PUR.
pub fn title_of(card: &CardModel, item_id: String) -> EveningTitle {
    EveningTitle {
        item_id,
        name: card.item.name.clone(),
        series: card.item.series_name.clone(),
        image: card.banner_url.clone().or_else(|| card.poster_url.clone()),
    }
}

/// Une série vue en entier n'a rien à lire : elle n'est pas de la soirée.
async fn played_of(remote: &Remote, card: &CardModel) -> Option<EveningTitle> {
    let item = &card.item;
    if item.r#type != "Series" {
        return Some(title_of(card, item.id.clone()));
    }
    let found = series_watch_state(remote, &item.id).await.ok()?;
    match series_play_target(Some(&found)) {
        SeriesPlayTarget::Episode { episode_id } => Some(title_of(card, episode_id)),
        _ => None,
    }
}

/// La soirée du compte qui l'a posée.
#[derive(Default)]
struct Running(Option<(String, Evening)>);

/// Pose la soirée de ces titres (dans leur ordre) ; elle remplace la précédente. Rend ce qu'elle lira.
pub async fn start(
    context: &CoreContext,
    ids: &[String],
    watched_only: bool,
    sizes: Option<CardImageSizes>,
) -> Result<Vec<EveningTitle>, Refusal> {
    let remote = Remote::open(context)?;
    let options = CardOptions {
        image_sizes: sizes,
        ..CardOptions::default()
    };
    // Une liste peut en compter des milliers : on n'en relit que ce qu'il faut pour remplir la soirée.
    let mut cards = Vec::new();
    for lot in ids.chunks(MOST) {
        let read = build_cards(context, &remote, by_ids(&remote, lot).await?, options).await;
        cards.extend(chosen(read, watched_only));
        if cards.len() >= MOST {
            break;
        }
    }
    cards.truncate(MOST);
    // Les séries demandent chacune leur épisode : toutes ensemble.
    type Asked<'a> = Pin<Box<dyn Future<Output = Option<EveningTitle>> + 'a>>;
    let asked = cards.iter().map(|card| Box::pin(played_of(&remote, card)) as Asked<'_>);
    let titles: Vec<EveningTitle> = join_all(asked.collect()).await.into_iter().flatten().collect();
    let evening = Evening(titles.clone());
    context.with_state(|running: &mut Running| running.0 = Some((remote.user_id.clone(), evening)));
    Ok(titles)
}

pub fn stop(context: &CoreContext) {
    context.with_state(|running: &mut Running| running.0 = None);
}

/// Les voisins d'un titre dans la soirée en cours : la séance de lecture les lit d'elle-même.
pub fn around(context: &CoreContext, item_id: &str) -> EveningAround {
    let account = context.session.user_id();
    context.read_state(|running: &Running| {
        let mine = running.0.as_ref().filter(|(owner, _)| Some(owner) == account.as_ref());
        mine.map_or_else(EveningAround::default, |(_, evening)| EveningAround {
            previous: evening.before(item_id),
            next: evening.after(item_id),
        })
    })
}
