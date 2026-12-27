//! Les ÉLÉMENTS, les NŒUDS d'une vue et le document entier — pendant de
//! `viewContractNodes.ts`. Liste FERMÉE de sortes (`kind`).

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::model::{ViewAction, ViewBadge, ViewImage, ViewLogo, ViewOpen, ViewProgress, ViewTone};
use super::model_fields::{ViewField, ViewMore};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export, rename = "ExtViewListItem")]
pub struct ViewListItem {
    pub id: String,
    pub title: String,
    pub subtitle: Option<String>,
    pub text: Option<String>,
    pub image: Option<ViewImage>,
    pub icon: Option<String>,
    pub badges: Vec<ViewBadge>,
    pub meta: Vec<String>,
    pub logos: Vec<ViewLogo>,
    pub progress: Option<ViewProgress>,
    pub subject: Option<String>,
    pub open: Option<ViewAction>,
    pub primary: Option<ViewAction>,
    pub actions: Vec<ViewAction>,
    pub controls: Vec<ViewField>,
    pub detail: Vec<ViewNode>,
    /// La part de SES COULEURS que l'image a déjà (0 grise, 1 entière) ; rien : l'app en juge. Additif (24/12) :
    /// absent du fil tant qu'il n'est pas posé, comme tous ceux de cette date.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub reveal: Option<f64>,
    /// Son parcours, en ruban d'étapes.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub journey: Option<ViewJourney>,
}

/// Un PARCOURS en ruban : deux à six étapes, et la phrase de la suite (« Arrive vers 21 h 40 »).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export, rename = "ExtViewJourney")]
pub struct ViewJourney {
    pub steps: Vec<ViewJourneyStep>,
    pub hint: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export, rename = "ExtViewJourneyStep")]
pub struct ViewJourneyStep {
    pub label: String,
    pub state: ViewStepState,
}

/// L'habit d'une liste : `wall`, un MUR de ses images ; absent, l'app en juge.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "lowercase")]
#[ts(export, rename = "ExtViewListLook")]
pub enum ViewListLook {
    Rows,
    Wall,
}

/// L'habit de filtres titrés : `chips`, une PUCE par section, qui s'ouvre sur ses champs.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "lowercase")]
#[ts(export, rename = "ExtViewFiltersLook")]
pub enum ViewFiltersLook {
    Panel,
    Chips,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "lowercase")]
#[ts(export, rename = "ExtViewGridLayout")]
pub enum ViewGridLayout {
    Poster,
    Landscape,
    Square,
    Round,
}

/// La forme de la vignette des lignes d'une liste.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "lowercase")]
#[ts(export, rename = "ExtViewThumb")]
pub enum ViewThumb {
    #[default]
    Square,
    Poster,
    Round,
    /// Une vignette 16:9 (l'image d'un épisode) — additif du 05/12/2026.
    Wide,
}

/// L'habit d'un bloc de gestes : des boutons, ou des tuiles pleine largeur.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "lowercase")]
#[ts(export, rename = "ExtViewActionsStyle")]
pub enum ViewActionsStyle {
    #[default]
    Buttons,
    Tiles,
}

/// Le bandeau d'état d'une affiche.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export, rename = "ExtViewBand")]
pub struct ViewBand {
    pub label: String,
    pub tone: ViewTone,
    pub value: Option<f64>,
    /// L'icône devant le libellé (« ⏱ Demandé »), sinon rien.
    pub icon: Option<String>,
}

/// Une case de grille ; `subject` : l'app joue l'aperçu de CE titre et y pose ses marques.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export, rename = "ExtViewGridItem")]
pub struct ViewGridItem {
    pub id: String,
    pub title: String,
    pub subtitle: Option<String>,
    pub image: Option<ViewImage>,
    /// L'image de FOND du titre (16:9) : la mini-carte de son aperçu s'y pose ; sinon l'affiche.
    #[serde(default)]
    pub backdrop: Option<ViewImage>,
    pub badges: Vec<ViewBadge>,
    pub band: Option<ViewBand>,
    pub lines: Vec<String>,
    pub logos: Vec<ViewLogo>,
    pub progress: Option<ViewProgress>,
    pub rating: Option<f64>,
    pub subject: Option<String>,
    pub open: Option<ViewAction>,
    pub primary: Option<ViewAction>,
    pub actions: Vec<ViewAction>,
    /// La part de SES COULEURS que l'image a déjà (additif, 24/12).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub reveal: Option<f64>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export, rename = "ExtViewCalendarEvent")]
pub struct ViewCalendarEvent {
    pub id: String,
    pub date: String,
    pub time: Option<String>,
    pub title: String,
    pub subtitle: Option<String>,
    pub image: Option<ViewImage>,
    pub tone: ViewTone,
    pub badges: Vec<ViewBadge>,
    pub logos: Vec<ViewLogo>,
    pub subject: Option<String>,
    pub open: Option<ViewAction>,
    /// L'image de FOND (16:9), là où une colonne la montre (additif, 24/12).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub backdrop: Option<ViewImage>,
}

/// Où est un jour par rapport à aujourd'hui, chez l'utilisateur.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "lowercase")]
#[ts(export, rename = "ExtViewDayWhen")]
pub enum ViewDayWhen {
    Past,
    Today,
    Coming,
}

/// Un jour d'un calendrier, prêt à dessiner.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export, rename = "ExtViewCalendarDay")]
pub struct ViewCalendarDay {
    pub date: String,
    /// Son numéro dans le mois, et son nom court (« jeu. ») ; rien si ce n'est pas une date.
    pub number: Option<u32>,
    pub weekday: Option<String>,
    /// « Jeudi ».
    pub name: String,
    /// « jeu. 24 déc. ».
    pub label: String,
    /// Du mois montré (les jours des mois voisins complètent les semaines).
    pub inside: bool,
    /// Rien si l'extension ne dit pas quel jour on est.
    pub when: Option<ViewDayWhen>,
    /// Ses sorties, par leur rang dans `events`.
    pub events: Vec<u32>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "lowercase")]
#[ts(export, rename = "ExtViewCalendarMode")]
pub enum ViewCalendarMode {
    Month,
    Week,
    Agenda,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export, rename = "ExtViewTab")]
pub struct ViewTab {
    pub value: String,
    pub label: String,
    pub badge: Option<ViewBadge>,
    /// L'icône posée devant le libellé (liste fermée des icônes), sinon rien.
    pub icon: Option<String>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "lowercase")]
#[ts(export, rename = "ExtViewTabsStyle")]
pub enum ViewTabsStyle {
    Tabs,
    Segmented,
    /// Des PASTILLES séparées (les états d'une liste, chacun avec son compte).
    Pills,
}

/// La largeur voulue d'une vue : en feuille 448 / 768 / 1 024 ; en page une colonne centrée ou toute la largeur.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "lowercase")]
#[ts(export, rename = "ExtViewWidth")]
pub enum ViewWidth {
    Narrow,
    Medium,
    Wide,
}

/// L'habit d'une section : `settings`, les LIGNES GROUPÉES des Réglages (titre en petites capitales,
/// ses listes en un panneau à séparateurs, tuile d'icône, état à droite, chevron d'une ligne qui
/// s'ouvre ; la phrase sous le groupe) ; `card`, une CARTE (panneau bordé : titre, phrase, puis ses
/// enfants — les blocs d'administration d'une extension dans CEF). Absent : le rendu d'avant.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "lowercase")]
#[ts(export, rename = "ExtViewSectionLook")]
pub enum ViewSectionLook {
    Settings,
    Card,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "lowercase")]
#[ts(export, rename = "ExtViewStepState")]
pub enum ViewStepState {
    Done,
    Current,
    Todo,
    Error,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export, rename = "ExtViewStep")]
pub struct ViewStep {
    pub title: String,
    pub state: ViewStepState,
    pub text: Option<String>,
    pub children: Vec<ViewNode>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export, rename = "ExtViewStat")]
pub struct ViewStat {
    pub label: String,
    pub value: String,
    pub hint: Option<String>,
    pub tone: ViewTone,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export, rename = "ExtViewFact")]
pub struct ViewFact {
    pub label: String,
    pub value: String,
    pub tone: ViewTone,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export, rename = "ExtViewSlide")]
pub struct ViewSlide {
    pub id: String,
    /// Le surtitre au-dessus du titre (« Tendance cette semaine », 60), sinon rien.
    pub eyebrow: Option<String>,
    pub title: String,
    pub subtitle: Option<String>,
    pub text: Option<String>,
    pub backdrop: Option<ViewImage>,
    pub poster: Option<ViewImage>,
    pub badges: Vec<ViewBadge>,
    pub subject: Option<String>,
    pub open: Option<ViewAction>,
    pub actions: Vec<ViewAction>,
    /// Le LOGO du titre, à la place du titre écrit (additif, 24/12).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub logo: Option<ViewImage>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export, rename = "ExtViewFilterSection")]
pub struct ViewFilterSection {
    pub title: Option<String>,
    pub summary: Option<String>,
    pub collapsed: bool,
    pub fields: Vec<ViewField>,
    /// Un de ses champs est posé : dit par le moteur (`pages::arrange`) à l'app qui le demande.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub posed: Option<bool>,
}

/// La place d'une colonne de tableau, d'un outil dans sa rangée : au début (défaut) ou au BOUT.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "lowercase")]
#[ts(export, rename = "ExtViewAlign")]
pub enum ViewAlign {
    #[default]
    Start,
    End,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export, rename = "ExtViewColumn")]
pub struct ViewColumn {
    pub key: String,
    pub label: String,
    pub align: ViewAlign,
}

/// Une cellule : un texte, une pastille, ou un champ qui enregistre aussitôt.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export, rename = "ExtViewCell")]
pub struct ViewCell {
    pub text: Option<String>,
    pub badge: Option<ViewBadge>,
    pub control: Option<ViewField>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export, rename = "ExtViewRow")]
pub struct ViewRow {
    pub id: String,
    pub cells: Vec<ViewCell>,
    pub open: Option<ViewAction>,
    pub actions: Vec<ViewAction>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "lowercase")]
#[ts(export, rename = "ExtViewTextStyle")]
pub enum ViewTextStyle {
    Body,
    Caption,
    Title,
    Heading,
}

pub use super::model_node::ViewNode;

/// Une vue servie par une extension, LUE.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, rename = "ExtViewDocument")]
pub struct ViewDocument {
    pub contract: u8,
    pub title: String,
    pub subtitle: Option<String>,
    pub state: BTreeMap<String, String>,
    pub refresh_ms: Option<u32>,
    pub toolbar: Vec<ViewAction>,
    pub body: Vec<ViewNode>,
    /// La largeur voulue (rien : celle de l'app — une feuille de 1 024, une page pleine).
    #[serde(default)]
    pub width: Option<ViewWidth>,
    /// Une vue à ouvrir À L'ARRIVÉE de la page, une fois (un lien profond : une fiche par-dessus
    /// la page) — en feuille par défaut. Jamais rejouée par une relecture ni un changement d'état.
    #[serde(default)]
    pub open: Option<ViewOpen>,
}

/// Une page suivante : lignes d'une liste OU cases d'une grille.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(untagged)]
#[ts(export, rename = "ExtViewMorePage")]
pub enum ViewMorePage {
    List {
        items: Vec<ViewListItem>,
        more: Option<ViewMore>,
    },
    Grid {
        items: Vec<ViewGridItem>,
        more: Option<ViewMore>,
    },
}
