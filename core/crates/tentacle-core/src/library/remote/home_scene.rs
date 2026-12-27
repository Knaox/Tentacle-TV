//! LA SCÈNE DE L'ACCUEIL, d'un seul appel (`library.homeScene`) : les titres qu'on y glisse et ceux de « Là où
//! vous en étiez », chacun avec son décor, son logo, ce qui se dit de lui et ce qui en reste. Les rangées se
//! demandent à côté (`homeRows`, `homeRowCards`).

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::card_model::CardModel;
use super::fetch::Remote;
use super::hero_slides::{HeroReco, HeroSlide, hero_slides, slide_thumb};
use super::hero_text::HeroPlay;
use super::home_page::{HeroDraw, HomePageState, HomeRowSource, home_page_drawn};
use super::home_resume::resumes;
use super::libraries::futures_pair;
use crate::context::CoreContext;
use crate::door::Refusal;
use crate::jellyfin::JellyfinClient;
use crate::library::home::scene::{SceneEpisode, SceneOrder, TimeLeft, scene_episode, scene_order, time_left};

/// Un titre de la scène.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct SceneTitle {
    pub id: String,
    /// Sa carte : son titre Jellyfin, ses marqueurs, son avancement, ce que visent ses gestes.
    pub card: CardModel,
    /// Le film, ou la série d'un épisode.
    pub name: String,
    pub episode: Option<SceneEpisode>,
    pub year: Option<i32>,
    pub official_rating: Option<String>,
    pub community_rating: Option<f64>,
    pub runtime: Option<String>,
    pub genres: Vec<String>,
    /// « 4K », « Vision »…
    pub quality: Vec<String>,
    pub languages: Option<String>,
    /// Le grand décor ; `null` : aucune image.
    pub backdrop_url: Option<String>,
    /// La même image, 640 de large : la fiche de « Là où vous en étiez ».
    pub thumb_url: Option<String>,
    /// La même image, 128 de large : c'est d'elle que se tirent les couleurs.
    pub small_url: Option<String>,
    pub logo_url: Option<String>,
    pub play: HeroPlay,
    /// La fiche à ouvrir (la série d'un épisode).
    pub detail_id: String,
    /// Commencé : on « reprend ».
    pub started: bool,
    pub left: Option<TimeLeft>,
    /// Une recommandation : sa clé (« Ne plus me proposer »), et pourquoi.
    pub reco: Option<HeroReco>,
}

impl SceneTitle {
    fn of(jellyfin: &JellyfinClient, slide: HeroSlide) -> Self {
        let HeroSlide { item, text, card, .. } = slide;
        Self {
            id: item.id.clone(),
            name: text.display_name,
            episode: scene_episode(&item),
            year: text.year,
            official_rating: text.official_rating,
            community_rating: text.community_rating.filter(|note| *note > 0.0),
            runtime: text.runtime,
            genres: text.genres,
            quality: text.quality.into_iter().map(|chip| chip.text).collect(),
            languages: text.languages.map(|pill| pill.text),
            backdrop_url: slide.image_url,
            thumb_url: slide_thumb(jellyfin, &item),
            small_url: slide.halo_url,
            logo_url: slide.logo_url,
            play: text.play,
            detail_id: text.detail_id,
            started: card.progress_percent > 0.0 && card.progress_percent < 100.0,
            left: time_left(&card.item),
            reco: slide.reco,
            card,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct HomeSceneModel {
    pub state: HomePageState,
    /// Les titres qu'on glisse.
    pub titles: Vec<SceneTitle>,
    /// « Là où vous en étiez » ; vide : la rangée est masquée, ou rien n'est commencé.
    pub resume: Vec<SceneTitle>,
    /// La scène passe par les reprises elles-mêmes : la rangée suit le doigt.
    pub follows: bool,
}

/// Le tirage de la scène, gardé tant que l'app est ouverte : revenir d'un film ne change pas les titres qu'on
/// glissait. Celui d'un compte ne sert pas à un autre.
#[derive(Default)]
struct SceneDraw(Option<(String, HeroDraw)>);

/// Oublie le tirage : la prochaine lecture en fait un autre.
pub fn renew_scene(context: &CoreContext) {
    context.with_state(|draw: &mut SceneDraw| draw.0 = None);
}

fn drawn(context: &CoreContext, user_id: &str) -> HeroDraw {
    context.with_state(|draw: &mut SceneDraw| match &draw.0 {
        Some((owner, kept)) if owner == user_id => kept.clone(),
        _ => {
            let fresh = HeroDraw::fresh();
            draw.0 = Some((user_id.to_owned(), fresh.clone()));
            fresh
        }
    })
}

/// La scène de l'accueil du compte.
pub async fn home_scene(context: &CoreContext) -> Result<HomeSceneModel, Refusal> {
    let remote = Remote::open(context)?;
    // De front : la page lit elle aussi les reprises, la même requête ne part qu'une fois (`net/coalesce.rs`).
    let draw = drawn(context, &remote.user_id);
    // La page entière tient sur le tas : portée par la pile, elle la débordait dans un fil de 2 Mo.
    let page = Box::pin(home_page_drawn(context, &draw));
    let (page, resume) = futures_pair(page, resumes(&remote)).await;
    let page = page?;
    if page.hero_mode == "random" && draw.titles.is_empty() {
        let titles = page.hero_slides.iter().map(|slide| slide.item.id.clone()).collect();
        context.with_state(|kept: &mut SceneDraw| {
            if let Some((_, kept)) = kept.0.as_mut().filter(|(owner, _)| *owner == remote.user_id) {
                kept.titles = titles;
            }
        });
    }
    let shown = page.rows.iter().any(|row| row.source == HomeRowSource::Resume);
    let items = if shown { resume.items } else { Vec::new() };
    let from_reco = page.hero_slides.iter().any(|slide| slide.reco_key.is_some());
    let follows = page.hero_mode == "resume" || (page.reco_hero_kind.is_some() && !from_reco);
    let titles = |slides: Vec<HeroSlide>| -> Vec<SceneTitle> {
        let of = |slide| SceneTitle::of(&remote.jellyfin, slide);
        slides.into_iter().map(of).collect()
    };
    let strip = titles(hero_slides(context, &remote, &items).await);
    let slides = titles(page.hero_slides);
    let resume_known = !strip.is_empty();
    let SceneOrder { strip, turning } = scene_order(strip, slides, follows);
    Ok(HomeSceneModel {
        state: page.state,
        follows: follows && resume_known,
        // Sans reprise, le bandeau n'a pas de rangée à lui : « Là où vous en étiez » serait faux.
        resume: if resume_known { strip } else { Vec::new() },
        titles: turning,
    })
}
