//! Ce que la porte rend de la fiche au-delà du titre lui-même (`library.*`) :
//! le plan de son carrousel d'extras, les extras locaux de ses titres, la page d'une personne.

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};
use ts_rs::TS;

use super::extras::{ExtrasPlan, fiche_extras_plan, local_extras};
use super::person::{Filmography, PersonView, person_details, person_filmography, person_view};
use super::person_page::{CalendarDate, PersonFacets, PersonProfile, person_facets, person_profile};
use super::title_sheet::{TitleSheetView, title_sheet};
use super::view::{FicheView, fiche_view};
use super::view_images::FicheCard;
use super::view_rows::{FicheRow, fiche_row};
use crate::context::CoreContext;
use crate::door::Refusal;
use crate::library::cards::image_url::CardImageSizes;
use crate::library::remote::fetch::Remote;

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(tag = "type", rename_all_fields = "camelCase")]
#[ts(export, rename = "LibraryFicheIntent")]
pub enum FicheIntent {
    /// Le plan du carrousel « Extras » : `type`, `seasonNumber`, `seasons`, `entries`, `language`, `catalog`.
    #[serde(rename = "ficheExtrasPlan")]
    FicheExtrasPlan {
        #[ts(type = "Record<string, unknown>")]
        input: Map<String, Value>,
    },
    /// Les extras LOCAUX de ces titres (`Id`, `LocalTrailerCount`, `SpecialFeatureCount`).
    #[serde(rename = "localExtras")]
    LocalExtras {
        #[ts(type = "unknown[]")]
        owners: Vec<Value>,
    },
    /// Le modèle de la fiche, prêt à afficher (faits, images, distribution, données du compte).
    #[serde(rename = "ficheView")]
    FicheView { item_id: String },
    /// La feuille d'un titre et les gestes de sa fiche : la lecture, les bascules, la note, les droits.
    #[serde(rename = "titleSheet")]
    TitleSheet { item_id: String },
    /// Le film en couleurs : ses chapitres, son ruban, sinon les planches que l'app doit prêter ; `sourceId` : la version.
    #[serde(rename = "titleReel")]
    TitleReel {
        item_id: String,
        #[serde(default)]
        #[ts(optional = nullable)]
        source_id: Option<String>,
    },
    /// Les pixels réduits d'une planche (RGBA, base64). Rend vrai quand le ruban est entier.
    #[serde(rename = "titleReelLearn")]
    TitleReelLearn {
        item_id: String,
        index: u32,
        pixels: String,
        width: usize,
        height: usize,
    },
    /// « Réanalyser maintenant » un titre que Jellyfin n'a pas trouvé ; `seriesId` : la série d'une saison, d'un épisode.
    #[serde(rename = "titleRescan")]
    TitleRescan {
        item_id: String,
        #[serde(default)]
        #[ts(optional = nullable)]
        series_id: Option<String>,
    },
    /// Une rangée de la fiche, en cartes prêtes à afficher.
    #[serde(rename = "ficheRow")]
    FicheRow { row: FicheRow },
    /// La saga d'un film (`useSaga`) : ses volets, rangés — ceux de la bibliothèque, et avec `lang`
    /// ceux que les extensions savent donner ; `null` : pas de rangée.
    #[serde(rename = "ficheSaga")]
    FicheSaga {
        collection_id: i64,
        current_id: String,
        /// La langue de l'interface (deux lettres) : les volets absents dans celle-ci (venu après).
        #[serde(default)]
        #[ts(optional = nullable)]
        lang: Option<String>,
        /// Les tailles des affiches : avec elles, la saga porte ses volets prêts à dessiner (`parts`).
        #[serde(default)]
        #[ts(optional = nullable)]
        image_sizes: Option<CardImageSizes>,
    },
    /// Les épisodes d'une saison, et ses tranches quand elle est longue.
    #[serde(rename = "ficheSeason")]
    FicheSeason { series_id: String, season_id: String },
    /// La personne telle que Jellyfin la connaît (biographie, naissance, identifiants).
    #[serde(rename = "personDetails")]
    PersonDetails { person_id: String },
    /// Ses titres dans la bibliothèque : l'index du serveur (rôles), sinon Jellyfin.
    #[serde(rename = "personFilmography")]
    PersonFilmography {
        person_id: String,
        #[serde(default)]
        #[ts(optional = nullable)]
        limit: Option<f64>,
    },
    /// La page d'une personne, prête à afficher (fiche, vie, biographie, facettes, décor, titres).
    #[serde(rename = "personView")]
    PersonView { person_id: String },
    /// La vie et la biographie d'après une fiche Jellyfin et le jour d'aujourd'hui (règle pure).
    #[serde(rename = "personProfile")]
    PersonProfile {
        #[ts(type = "unknown")]
        #[serde(default)]
        details: Value,
        today: CalendarDate,
    },
    /// Les facettes d'une filmographie `{ item, role }` et le titre qui prête son décor (règle pure).
    #[serde(rename = "personFacets")]
    PersonFacets {
        #[ts(type = "unknown[]")]
        entries: Vec<Value>,
    },
}

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(tag = "type", content = "data")]
#[ts(export, rename = "LibraryFicheAnswer")]
pub enum FicheAnswer {
    #[serde(rename = "ficheExtrasPlan")]
    FicheExtrasPlan(ExtrasPlan),
    /// `{ local, ownerOf }`.
    #[serde(rename = "localExtras")]
    LocalExtras(#[ts(type = "unknown")] Value),
    #[serde(rename = "ficheView")]
    FicheView(Box<FicheView>),
    #[serde(rename = "titleSheet")]
    TitleSheet(Box<TitleSheetView>),
    #[serde(rename = "titleReel")]
    TitleReel(crate::library::reel::TitleReel),
    #[serde(rename = "titleReelLearn")]
    TitleReelLearn(bool),
    #[serde(rename = "titleRescan")]
    TitleRescan(bool),
    #[serde(rename = "ficheRow")]
    FicheRow(Vec<FicheCard>),
    #[serde(rename = "ficheSaga")]
    FicheSaga(Option<super::saga::SagaView>),
    #[serde(rename = "ficheSeason")]
    FicheSeason(super::season_view::SeasonView),
    #[serde(rename = "personDetails")]
    PersonDetails(#[ts(type = "unknown")] Value),
    #[serde(rename = "personFilmography")]
    PersonFilmography(Filmography),
    #[serde(rename = "personView")]
    PersonView(Box<PersonView>),
    #[serde(rename = "personProfile")]
    PersonProfile(PersonProfile),
    #[serde(rename = "personFacets")]
    PersonFacets(PersonFacets),
}

pub async fn handle(context: &CoreContext, intent: FicheIntent) -> Result<FicheAnswer, Refusal> {
    Ok(match intent {
        FicheIntent::FicheExtrasPlan { input } => FicheAnswer::FicheExtrasPlan(fiche_extras_plan(&input)),
        FicheIntent::LocalExtras { owners } => {
            let remote = Remote::open(context)?;
            FicheAnswer::LocalExtras(local_extras(&remote, &owners).await?)
        }
        FicheIntent::FicheView { item_id } => {
            let mut view = fiche_view(context, &item_id).await?;
            if crate::connectivity::offline_now(context) {
                super::offline_scrub::fiche(&mut view);
            }
            FicheAnswer::FicheView(Box::new(view))
        }
        FicheIntent::TitleSheet { item_id } => FicheAnswer::TitleSheet(Box::new(title_sheet(context, &item_id).await?)),
        FicheIntent::TitleReel { item_id, source_id } => {
            FicheAnswer::TitleReel(crate::library::reel::title_reel(context, &item_id, source_id.as_deref()).await?)
        }
        FicheIntent::TitleReelLearn {
            item_id,
            index,
            pixels,
            width,
            height,
        } => FicheAnswer::TitleReelLearn(crate::library::reel::learn(
            context, &item_id, index, &pixels, width, height,
        )?),
        FicheIntent::TitleRescan { item_id, series_id } => {
            FicheAnswer::TitleRescan(super::missing_metadata::rescan(context, &item_id, series_id.as_deref()).await?)
        }
        FicheIntent::FicheRow { row } => FicheAnswer::FicheRow(row_here(context, &row).await?),
        FicheIntent::FicheSaga {
            collection_id,
            current_id,
            lang,
            image_sizes,
        } => FicheAnswer::FicheSaga(
            super::saga::fiche_saga(context, collection_id, &current_id, lang.as_deref(), image_sizes).await?,
        ),
        FicheIntent::FicheSeason { series_id, season_id } => {
            let cards = row_here(context, &FicheRow::Episodes { series_id, season_id }).await?;
            FicheAnswer::FicheSeason(super::season_view::season_view(cards))
        }
        FicheIntent::PersonDetails { person_id } => {
            FicheAnswer::PersonDetails(person_details(context, &person_id).await?)
        }
        FicheIntent::PersonFilmography { person_id, limit } => {
            let limit = limit
                .filter(|value| value.is_finite() && *value >= 1.0)
                .unwrap_or(200.0)
                .min(500.0);
            FicheAnswer::PersonFilmography(person_filmography(context, &person_id, limit as usize).await?)
        }
        FicheIntent::PersonView { person_id } => {
            FicheAnswer::PersonView(Box::new(person_view(context, &person_id).await?))
        }
        FicheIntent::PersonProfile { details, today } => FicheAnswer::PersonProfile(person_profile(&details, today)),
        FicheIntent::PersonFacets { entries } => FicheAnswer::PersonFacets(person_facets(&entries)),
    })
}

/// Une rangée, avec ce que l'appareil en a quand il est hors ligne.
async fn row_here(context: &CoreContext, row: &FicheRow) -> Result<Vec<FicheCard>, Refusal> {
    let mut cards = fiche_row(context, row)
        .await
        .or_else(|refusal| offline_empty(context, refusal))?;
    if crate::connectivity::offline_now(context) {
        super::offline_scrub::cards(&mut cards);
    }
    Ok(cards)
}

/// Hors ligne, une rangée que rien de gardé ne remplit (similaires, collection, extras) est VIDE —
/// elle ne se montre pas — plutôt qu'un refus (contrat du hors ligne, vague 4I).
fn offline_empty(context: &CoreContext, refusal: Refusal) -> Result<Vec<FicheCard>, Refusal> {
    if crate::connectivity::offline_now(context) {
        Ok(Vec::new())
    } else {
        Err(refusal)
    }
}
