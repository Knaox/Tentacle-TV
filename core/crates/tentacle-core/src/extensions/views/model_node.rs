//! Le NŒUD d'une vue — la liste fermée du contrat v1 (`ViewNode` de
//! `viewContractNodes.ts`).

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::model::{ViewAction, ViewBadge, ViewImage, ViewLogo, ViewProgress, ViewTone};
use super::model_fields::{ViewEmpty, ViewField, ViewMore, ViewSelect};
use super::model_nodes::{
    ViewActionsStyle, ViewAlign, ViewCalendarDay, ViewCalendarEvent, ViewCalendarMode, ViewColumn, ViewFact,
    ViewFilterSection, ViewFiltersLook, ViewGridItem, ViewGridLayout, ViewJourney, ViewListItem, ViewListLook, ViewRow,
    ViewSectionLook, ViewSlide, ViewStat, ViewStep, ViewTab, ViewTabsStyle, ViewTextStyle, ViewThumb,
};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(tag = "kind", rename_all = "camelCase", rename_all_fields = "camelCase")]
#[ts(export, rename = "ExtViewNode")]
pub enum ViewNode {
    Text {
        text: String,
        style: ViewTextStyle,
        tone: ViewTone,
        clamp: Option<u8>,
    },
    Section {
        title: Option<String>,
        subtitle: Option<String>,
        collapsed: Option<bool>,
        actions: Vec<ViewAction>,
        children: Vec<ViewNode>,
        /// L'icône devant le titre de la section, sinon rien.
        icon: Option<String>,
        /// L'habit de la section (`settings` : les lignes groupées), sinon le rendu d'avant. Additif :
        /// absent du fil tant qu'il n'est pas posé.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[ts(optional)]
        look: Option<ViewSectionLook>,
    },
    Columns {
        children: Vec<ViewNode>,
        /// La DERNIÈRE colonne est une colonne de côté (plus étroite, ses sections en panneaux). Additif : absent
        /// du fil tant qu'il n'est pas posé.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[ts(optional)]
        aside: Option<bool>,
    },
    Header {
        /// Le surtitre (« MEILLEUR RÉSULTAT », « FILM · 1999 · 2H 16MIN »), sinon rien.
        #[serde(default)]
        eyebrow: Option<String>,
        title: String,
        subtitle: Option<String>,
        image: Option<ViewImage>,
        backdrop: Option<ViewImage>,
        meta: Vec<String>,
        text: Option<String>,
        badges: Vec<ViewBadge>,
        logos: Vec<ViewLogo>,
        subject: Option<String>,
        open: Option<Box<ViewAction>>,
        actions: Vec<ViewAction>,
        /// La tuile d'icône d'un en-tête d'ADMINISTRATION (sans image ni fond) : il se dessine en carte.
        /// Additif : absent du fil tant qu'il n'est pas posé.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[ts(optional)]
        icon: Option<String>,
        /// Le LOGO du titre, à la place du titre écrit ; son parcours en ruban (additifs, 24/12).
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[ts(optional)]
        logo: Option<ViewImage>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[ts(optional)]
        journey: Option<ViewJourney>,
    },
    Tabs {
        param: String,
        style: ViewTabsStyle,
        selected: Option<String>,
        tabs: Vec<ViewTab>,
        /// La barre reste accrochée en haut de la page au défilement (faux par défaut).
        sticky: bool,
        /// Sa place dans la rangée d'outils (le début par défaut).
        #[serde(default)]
        align: ViewAlign,
    },
    List {
        total: Option<u32>,
        items: Vec<ViewListItem>,
        empty: Option<ViewEmpty>,
        more: Option<ViewMore>,
        select: Option<ViewSelect>,
        #[serde(default)]
        thumb: ViewThumb,
        /// L'habit de la liste (additif, 24/12).
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[ts(optional)]
        look: Option<ViewListLook>,
    },
    Grid {
        layout: ViewGridLayout,
        row: bool,
        total: Option<u32>,
        items: Vec<ViewGridItem>,
        empty: Option<ViewEmpty>,
        more: Option<ViewMore>,
        select: Option<ViewSelect>,
        see_all: Option<Box<ViewAction>>,
    },
    Carousel {
        slides: Vec<ViewSlide>,
    },
    Calendar {
        mode: ViewCalendarMode,
        param: String,
        value: String,
        title: String,
        prev: Option<String>,
        next: Option<String>,
        today: Option<String>,
        events: Vec<ViewCalendarEvent>,
        /// Les jours à montrer, rangés par le moteur (`pages::arrange`) pour l'app qui le demande ; l'extension ne les
        /// sert jamais.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[ts(optional)]
        days: Option<Vec<ViewCalendarDay>>,
    },
    Rating {
        label: Option<String>,
        value: Option<f64>,
        min: f64,
        max: f64,
        step: f64,
        submit: Box<ViewAction>,
        clear: Option<Box<ViewAction>>,
    },
    Form {
        id: String,
        fields: Vec<ViewField>,
        submit: Box<ViewAction>,
        secondary: Vec<ViewAction>,
    },
    Filters {
        sections: Vec<ViewFilterSection>,
        result_count: Option<u32>,
        live: bool,
        /// Sa place dans la rangée d'outils (le début par défaut).
        #[serde(default)]
        align: ViewAlign,
        /// L'habit de filtres titrés (additif, 24/12).
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[ts(optional)]
        look: Option<ViewFiltersLook>,
    },
    Table {
        columns: Vec<ViewColumn>,
        rows: Vec<ViewRow>,
        empty: Option<ViewEmpty>,
    },
    Notice {
        tone: ViewTone,
        title: Option<String>,
        text: String,
        actions: Vec<ViewAction>,
    },
    Stats {
        items: Vec<ViewStat>,
    },
    Facts {
        rows: Vec<ViewFact>,
    },
    Progress {
        progress: ViewProgress,
    },
    Steps {
        items: Vec<ViewStep>,
    },
    Code {
        text: String,
        copy: bool,
    },
    Image {
        image: ViewImage,
        caption: Option<String>,
    },
    Actions {
        items: Vec<ViewAction>,
        #[serde(default)]
        style: ViewActionsStyle,
    },
    Empty {
        empty: ViewEmpty,
    },
    Divider,
}
