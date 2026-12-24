//! UN TITRE de la scène : ce qu'elle écrit et montre d'une reprise ou d'un titre du bandeau. Les faits
//! viennent du moteur (`CardModel`, `HeroSlide`) ; ici on les range sous une seule forme.
use tentacle_client::{CardModel, HeroPlay, HeroSlide};
use tentacle_gpui_kit::cards::{self, card_title};
use tentacle_gpui_kit::t;

/// Un titre prêt pour la scène.
#[derive(Clone, Debug, PartialEq)]
pub struct SceneTitle {
    /// L'identifiant du titre : la clé du choix, du fondu, des gestes.
    pub id: String,
    /// Sa carte : marqueurs, images de vignette, titres visés par les gestes.
    pub card: CardModel,
    /// Le film, ou la SÉRIE d'un épisode.
    pub name: String,
    pub year: Option<i32>,
    pub official_rating: Option<String>,
    pub community_rating: Option<f64>,
    pub runtime: Option<String>,
    pub genres: Vec<String>,
    /// « 4K », « Vision »… puis les langues.
    pub quality: Vec<String>,
    pub languages: Option<String>,
    /// Le grand décor ; `None` : pas encore su, ou aucune image.
    pub backdrop: Option<String>,
    /// Le logo du titre, ou de la série d'une reprise.
    pub logo: Option<String>,
    pub play: HeroPlay,
    /// La fiche que « Voir la fiche » ouvre (la série d'un épisode).
    pub detail_id: String,
    /// Une recommandation du bandeau : sa clé, pour « Ne plus me proposer ».
    pub reco_key: Option<String>,
}

impl SceneTitle {
    pub fn of_slide(slide: &HeroSlide) -> Self {
        let text = &slide.text;
        Self {
            id: slide.item.id.clone(),
            card: slide.card.clone(),
            name: text.display_name.clone(),
            year: text.year,
            official_rating: text.official_rating.clone(),
            community_rating: text.community_rating,
            runtime: text.runtime.as_deref().map(cards::spaced),
            genres: text.genres.clone(),
            quality: text.quality.iter().map(|chip| chip.text.clone()).collect(),
            languages: text.languages.as_ref().map(|pill| pill.text.clone()),
            backdrop: slide.image_url.clone(),
            logo: slide.logo_url.clone(),
            play: text.play.clone(),
            detail_id: text.detail_id.clone(),
            reco_key: slide.reco_key.clone(),
        }
    }

    /// Une reprise : sa carte (qui sait ses vignettes), et le bandeau s'il la montre aussi (ses langues,
    /// son grand décor) ; sinon `wide`, le grand décor demandé à part.
    pub fn of_resume(card: &CardModel, slide: Option<&HeroSlide>, wide: Option<String>) -> Self {
        let item = &card.item;
        if let Some(slide) = slide {
            return Self {
                card: card.clone(),
                ..Self::of_slide(slide)
            };
        }
        let series = item.series_id.clone().filter(|_| item.r#type == "Episode");
        let badges = card.quality_badges.iter().flatten();
        Self {
            id: item.id.clone(),
            name: card_title(card),
            year: item.production_year,
            official_rating: item.official_rating.clone().filter(|rating| !rating.is_empty()),
            community_rating: item.community_rating,
            runtime: cards::runtime(card),
            genres: item.genres.iter().flatten().take(3).cloned().collect(),
            quality: badges.map(|badge| badge.short.to_string()).collect(),
            languages: None,
            backdrop: wide.or_else(|| card.banner_url.clone()),
            logo: card.logo_url.clone(),
            play: HeroPlay::Watch(item.id.clone()),
            detail_id: series.unwrap_or_else(|| item.id.clone()),
            reco_key: None,
            card: card.clone(),
        }
    }

    pub fn episode(&self) -> bool {
        self.card.item.r#type == "Episode"
    }

    /// Déjà entamé : on « reprend ».
    pub fn started(&self) -> bool {
        self.card.progress_percent > 0.0 && self.card.progress_percent < 100.0
    }

    /// Ce qu'il reste à voir, en mots (« 5 min », « 1 h 05 ») ; rien d'un titre pas entamé.
    pub fn left(&self) -> Option<String> {
        let item = &self.card.item;
        let total = item.run_time_ticks.filter(|ticks| *ticks > 0)?;
        let at = item.user_data.as_ref()?.playback_position_ticks.filter(|at| *at > 0)?;
        let (hours, minutes) = minutes_left(total, at)?;
        Some(match hours {
            0 => t!("mue:scene.minutes", count = minutes),
            _ => t!("mue:scene.hours", hours = hours, minutes = format!("{minutes:02}")),
        })
    }

    /// « Saison 1, épisode 3 · Llamigos » d'un épisode ; ce que Jellyfin n'a pas numéroté garde son titre.
    pub fn episode_line(&self) -> Option<String> {
        if !self.episode() {
            return None;
        }
        let item = &self.card.item;
        let number = match (item.parent_index_number, item.index_number) {
            (Some(0), Some(episode)) => Some(t!("mue:scene.special", episode = episode)),
            (Some(season), Some(episode)) => Some(t!("mue:scene.episode", season = season, episode = episode)),
            _ => None,
        };
        let name = Some(item.name.clone()).filter(|name| !name.is_empty());
        let parts: Vec<String> = number.into_iter().chain(name).collect();
        (!parts.is_empty()).then(|| parts.join(" · "))
    }
}

/// Le temps restant, en heures et minutes, jamais sous une minute ; `None` : fini. PUR.
fn minutes_left(total: i64, at: i64) -> Option<(i64, i64)> {
    const MINUTE: i64 = 60 * 10_000_000;
    let left = total - at;
    (left > 0).then(|| {
        let minutes = ((left + MINUTE / 2) / MINUTE).max(1);
        (minutes / 60, minutes % 60)
    })
}

/// Le bandeau passe par tant de titres au plus (`HERO_MEDIA_MAX` du moteur).
const TURNING_MAX: usize = 5;

/// Les titres de la scène : ceux de la BANDE, et ceux qui TOURNENT (le bandeau).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SceneTitles {
    /// Les vignettes du pied : les reprises, sinon les titres du bandeau (à partir de deux).
    pub strip: Vec<SceneTitle>,
    /// Les titres du bandeau, dans leur ordre : ils passent l'un après l'autre.
    pub turning: Vec<SceneTitle>,
}

impl SceneTitles {
    /// `resume` : les reprises (vide si la rangée est masquée ou sans rien) ; `follows` : le bandeau est
    /// réglé sur « Reprendre », il passe par les premières ; `wide` : le grand décor d'un titre qui n'est
    /// pas au bandeau. PUR.
    pub fn of(
        resume: &[CardModel],
        slides: &[HeroSlide],
        follows: bool,
        wide: impl Fn(&CardModel) -> Option<String>,
    ) -> Self {
        let strip: Vec<SceneTitle> = resume
            .iter()
            .map(|card| {
                let slide = slides.iter().find(|slide| slide.item.id == card.item.id);
                SceneTitle::of_resume(card, slide, wide(card))
            })
            .collect();
        if follows && !strip.is_empty() {
            let turning = strip.iter().take(TURNING_MAX).cloned().collect();
            return Self { strip, turning };
        }
        let turning: Vec<SceneTitle> = slides.iter().map(SceneTitle::of_slide).collect();
        let strip = match (strip.is_empty(), turning.len()) {
            (true, 2..) => turning.clone(),
            _ => strip,
        };
        Self { strip, turning }
    }

    pub fn is_empty(&self) -> bool {
        self.strip.is_empty() && self.turning.is_empty()
    }

    /// Les titres où la scène a le plus de chances d'aller ensuite : ses voisins au bandeau et dans la bande.
    pub fn beside(&self, id: &str) -> impl Iterator<Item = &SceneTitle> {
        let at = self.strip.iter().position(|title| title.id == id);
        let strip = at
            .into_iter()
            .flat_map(|at| [at.checked_sub(1), Some(at + 1)])
            .flatten();
        [1, -1]
            .into_iter()
            .filter_map(move |delta| self.turned(id, delta))
            .chain(strip.filter_map(move |at| self.strip.get(at)))
            .filter(move |title| title.id != id)
    }

    /// Le titre de cet identifiant : la bande d'abord (elle en sait plus), puis le bandeau.
    pub fn find(&self, id: &str) -> Option<&SceneTitle> {
        self.strip.iter().chain(&self.turning).find(|title| title.id == id)
    }

    /// Ce que la scène montre d'abord : le bandeau décide (sa source est un réglage), sinon la bande.
    pub fn first(&self) -> Option<&SceneTitle> {
        let first = self.turning.first().or(self.strip.first())?;
        self.find(&first.id)
    }

    /// Le bandeau passe-t-il par des titres que la bande ne montre pas ? Il a alors ses tirets.
    pub fn turns_apart(&self) -> bool {
        self.turning.len() > 1
            && self
                .turning
                .iter()
                .any(|title| self.strip.iter().all(|shown| shown.id != title.id))
    }

    /// Le titre du bandeau à `delta` de celui-ci ; un titre qui n'y est pas : le premier.
    pub fn turned(&self, id: &str, delta: isize) -> Option<&SceneTitle> {
        let count = self.turning.len() as isize;
        if count == 0 {
            return None;
        }
        let next = match self.turning.iter().position(|title| title.id == id) {
            Some(at) => (at as isize + delta).rem_euclid(count) as usize,
            None => 0,
        };
        self.turning.get(next)
    }
}

#[cfg(test)]
#[path = "title_tests.rs"]
pub(super) mod tests;
