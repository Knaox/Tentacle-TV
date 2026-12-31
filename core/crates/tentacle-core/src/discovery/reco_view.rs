//! « POUR VOUS » prêt à afficher (N1) : la page (`recoPage`, serveur ou cœur)
//! avec, pour chaque rangée, la clé i18n de son titre (`recoRowTitle`,
//! `packages/api-client/src/reco/recoRowTitles.ts`) et, pour chaque titre,
//! l'adresse de son affiche (`recoPosterUrl`, `reco/recoImages.ts` : Jellyfin
//! quand il est en bibliothèque — pas de fuite d'usage vers TMDB —, TMDB sinon).

use serde::{Deserialize, Serialize};
use serde_json::Value;
use ts_rs::TS;

use crate::context::CoreContext;
use crate::door::Refusal;
use crate::library::search::search_labels::SearchText;
use crate::session::Provider;

use super::reco_view_card::card;
pub use super::reco_view_card::{hero_facts, reco_poster_url, reco_poster_url_sized};

/// Clé de rangée → clé i18n (espace `reco`). Clé inconnue : « Pour vous ».
const ROW_TITLE_KEYS: &[(&str, &str)] = &[
    ("forYou", "rowForYou"),
    ("forYouMovies", "rowForYouMovies"),
    ("inLibrary", "rowInLibrary"),
    ("discover", "rowDiscover"),
    ("community", "rowCommunity"),
    ("exploration", "rowExploration"),
    ("trending", "rowTrending"),
    ("trendingNow", "rowTrendingNow"),
    ("serverPulse", "rowServerPulse"),
    ("bestOfLibrary", "rowBestOfLibrary"),
    ("anime", "rowAnime"),
];

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, rename = "DiscoveryRowTitle")]
pub struct RowTitle {
    /// Clé i18n dans l'espace `reco`.
    pub key: String,
    /// `title` (rangée « Parce que vous avez aimé ») ou `name` (« Avec … »).
    #[serde(default, deserialize_with = "crate::wire::fixed")]
    pub param_name: Option<crate::wire::FixedStr>,
    pub param_value: Option<String>,
}

/// `recoRowTitle` : le titre d'une rangée servie, ou d'une clé de l'accueil sans son préfixe `reco:`.
pub fn reco_row_title(key: &str, seed_title: Option<&str>) -> RowTitle {
    let seed = || Some(seed_title.unwrap_or("").to_owned());
    if key.starts_with("becauseYouLiked:") {
        return RowTitle {
            key: "rowBecauseYouLiked".into(),
            param_name: Some("title"),
            param_value: seed(),
        };
    }
    if key.starts_with("withActor:") {
        return RowTitle {
            key: "rowWithActor".into(),
            param_name: Some("name"),
            param_value: seed(),
        };
    }
    let known = ROW_TITLE_KEYS
        .iter()
        .find(|(row, _)| *row == key)
        .map(|(_, title)| *title);
    RowTitle {
        key: known.unwrap_or("rowForYou").into(),
        param_name: None,
        param_value: None,
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, rename = "DiscoveryRecoCard")]
pub struct RecoCard {
    pub key: String,
    pub title: String,
    pub year: Option<f64>,
    pub jellyfin_item_id: Option<String>,
    pub poster_url: Option<String>,
    pub vote_average: Option<f64>,
    /// Une proposition « Découverte » (hors du goût connu).
    pub exploration: bool,
    /// Pourquoi ce titre (`recoItemReasonText`, partie `reasons`) ; `null` : rien qui se dise.
    #[serde(default)]
    pub reason: Option<super::reco_reason::ReasonText>,
    /// La raison STRUCTURÉE (`why`), préférée à `reason` quand elle se dit.
    #[serde(default)]
    pub why: Option<super::reco_why::Phrase>,
    /// La correspondance (`recoMatchOf`, entier 0..100) ; `null` : le moteur ne s'engage pas.
    #[serde(default)]
    pub match_percent: Option<f64>,
    /// Sous l'affiche d'un titre de la bibliothèque : sa correspondance, « Découverte », sinon son année ; `null` : c'est un
    /// titre absent, l'extension qui le sert dit où il en est.
    #[serde(default)]
    pub line: Option<SearchText>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, rename = "DiscoveryRecoRowView")]
pub struct RecoRowView {
    pub key: String,
    pub title: RowTitle,
    /// Le titre d'une rangée à THÈME (son `why`), préféré à `title`.
    #[serde(default)]
    pub heading: Option<super::reco_why::Phrase>,
    pub items: Vec<RecoCard>,
    /// Sur « Pour vous » (`forYouPageRows` : avec « Tendances actuelles », `trending` n'y est pas).
    pub for_you: bool,
}

/// Le bandeau d'état de « Pour vous » — UN à la fois, le premier vrai gagne (`RecoStatusBanner.tsx`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, rename = "DiscoveryRecoBanner")]
pub enum RecoBanner {
    /// Pas de clé TMDB : rien ne s'active, quel que soit le réglage du compte.
    TmdbOff,
    /// La personnalisation coupée PAR L'UTILISATEUR.
    Disabled,
    Generating,
    /// Le goût attend encore des signaux.
    Cold,
    Exploring,
    Warming,
    Preliminary,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, rename = "DiscoveryRecoPageView")]
pub struct RecoPageView {
    pub provider: Provider,
    /// `ready`, `cold`, `disabled`… (le contrat `RecoState`) ; `signalCount` : la jauge du démarrage à froid.
    pub state: Option<String>,
    pub signal_count: u32,
    pub tmdb_configured: bool,
    /// La personnalisation est possible (perso allumée, clé TMDB) : « Vos acteurs » paraît.
    #[serde(default)]
    pub can_personalize: bool,
    pub rows: Vec<RecoRowView>,
    pub banner: Option<RecoBanner>,
    /// La page se construit et n'a encore aucune rangée : des squelettes tiennent sa place.
    pub generating: bool,
    /// L'accroche d'« Affiner » se pose APRÈS cette rangée de « Pour vous » ; `null` : nulle part.
    pub teaser_after: Option<f64>,
    /// La densité des cartes choisie par le compte (`compact`, `normal`, `large` — `useCardSize`).
    #[serde(default = "normal_density")]
    pub card_density: String,
    /// « À la une ce soir » (`RecoSpotlight`) : la tête de la page ; `null` : l'en-tête compact.
    #[serde(default)]
    pub spotlight: Option<super::reco_spotlight::RecoSpotlight>,
    /// « Ajouter la clé TMDB » (`useCanSetTmdbKey`) : un administrateur en session PERSONNELLE.
    #[serde(default)]
    pub can_set_tmdb_key: bool,
    /// Le filtre de plateformes de la page, comparable (`recoPageFilterKey` : « all » sans filtre).
    #[serde(default)]
    pub filter_key: String,
}

fn normal_density() -> String {
    "normal".to_owned()
}

pub(super) fn flag(page: &Value, name: &str) -> bool {
    page.get(name).and_then(Value::as_bool) == Some(true)
}

/// `recoPageFilterKey` : les plateformes du filtre, triées, jointes ; « all » sans filtre.
fn filter_key(page: &Value) -> String {
    let mut ids: Vec<i64> = page
        .pointer("/filter/providers")
        .and_then(Value::as_array)
        .map(|ids| ids.iter().filter_map(Value::as_f64).map(|id| id as i64).collect())
        .unwrap_or_default();
    if ids.is_empty() {
        return "all".to_owned();
    }
    ids.sort_unstable();
    ids.iter().map(i64::to_string).collect::<Vec<_>>().join(",")
}

/// La vue d'une page servie ; `image` : l'adresse Jellyfin d'une affiche.
pub fn reco_page_view(provider: Provider, page: &Value, image: impl Fn(&str) -> String) -> RecoPageView {
    let served = page.get("rows").and_then(Value::as_array);
    let has_head = served.is_some_and(|rows| rows.iter().any(|row| row["key"] == "trendingNow"));
    let rows: Vec<RecoRowView> = served
        .map(|rows| {
            rows.iter()
                .filter_map(|row| {
                    let key = row.get("key")?.as_str()?.to_owned();
                    let seed = row.get("seedTitle").and_then(Value::as_str);
                    let items: Vec<RecoCard> = row
                        .get("items")?
                        .as_array()?
                        .iter()
                        .filter_map(|i| card(i, (seed, row.get("why")), &image))
                        .collect();
                    let title = reco_row_title(&key, seed);
                    let heading = super::reco_why::row_heading(row);
                    let for_you = !(has_head && key == "trending");
                    (!items.is_empty()).then_some(RecoRowView {
                        key,
                        title,
                        heading,
                        items,
                        for_you,
                    })
                })
                .collect()
        })
        .unwrap_or_default();
    let shown = rows.iter().filter(|row| row.for_you).count();
    // `Math.min(1, rows.length - 1)` : après la deuxième rangée, la première s'il n'y en a qu'une.
    let personalized = page.get("personalized").and_then(Value::as_bool) != Some(false);
    let teaser_after = (personalized && shown > 0).then(|| (shown - 1).min(1) as f64);
    RecoPageView {
        provider,
        state: page.get("state").and_then(Value::as_str).map(str::to_owned),
        signal_count: page.get("signalCount").and_then(Value::as_u64).unwrap_or(0) as u32,
        tmdb_configured: page.get("tmdbConfigured").and_then(Value::as_bool) != Some(false),
        can_personalize: personalized && page.get("tmdbConfigured").and_then(Value::as_bool) != Some(false),
        banner: super::reco_banner::banner(page, &rows),
        generating: flag(page, "generating") && shown == 0,
        teaser_after,
        rows,
        card_density: normal_density(),
        spotlight: None,
        can_set_tmdb_key: false,
        filter_key: filter_key(page),
    }
}

/// La page « Pour vous » prête à afficher.
pub async fn reco_view(context: &CoreContext) -> Result<RecoPageView, Refusal> {
    // D-45 : la page et la porte des titres hors bibliothèque, lues DE FRONT.
    let (page, external) = super::reco_gate::join2(
        super::door_reco::reco_page_for_view(context),
        crate::extensions::title_gate::external_titles_allowed(context),
    )
    .await;
    let mut page = page?;
    if !external {
        super::reco_gate::library_only(&mut page.page);
    }
    let jellyfin = context.jellyfin()?;
    let image = |id: &str| {
        jellyfin.url(
            &format!("/Items/{id}/Images/Primary"),
            &[("maxHeight", "450"), ("quality", "90")],
        )
    };
    let mut view = reco_page_view(page.provider, &page.page, image);
    let admin = context.session.current().is_some_and(|session| session.view().is_admin);
    view.can_set_tmdb_key = admin && !super::reco_gate::profile_session(context).await;
    view.spotlight = super::reco_spotlight::reco_spotlight(&page.page, |id: &str, width: u32, quality: u32| {
        let (width, quality) = (width.to_string(), quality.to_string());
        jellyfin.url(
            &format!("/Items/{id}/Images/Backdrop"),
            &[("maxWidth", width.as_str()), ("quality", quality.as_str())],
        )
    });
    // La densité de l'accueil vaut pour toutes les rangées de cartes (`useCardSize`) ; illisible : normale.
    let home = crate::accounts::prefs::ACCOUNT_PREF_DOCUMENTS
        .iter()
        .find(|document| document.name == "home-layout");
    if let (Some(mode), Some(home)) = (context.session.mode(), home) {
        let document = crate::accounts::prefs::read_pref_document(context, home)
            .await
            .ok()
            .flatten();
        view.card_density = crate::library::home::prefs::layout_from_document(document, mode).card_density;
    }
    Ok(view)
}

#[cfg(test)]
#[path = "reco_view_tests.rs"]
mod tests;
