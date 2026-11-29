//! Le NŒUD d'une vue — la liste fermée du contrat v1 (`ViewNode` de
//! `viewContractNodes.ts`).

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::model::{ViewAction, ViewBadge, ViewImage, ViewLogo, ViewProgress, ViewTone};
use super::model_fields::{ViewEmpty, ViewField, ViewMore, ViewSelect};
use super::model_nodes::{
    ViewActionsStyle, ViewCalendarEvent, ViewCalendarMode, ViewColumn, ViewFact, ViewFilterSection, ViewGridItem,
    ViewGridLayout, ViewListItem, ViewRow, ViewSlide, ViewStat, ViewStep, ViewTab, ViewTabsStyle, ViewTextStyle,
    ViewThumb,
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
    },
    Columns {
        children: Vec<ViewNode>,
    },
    Header {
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
    },
    Tabs {
        param: String,
        style: ViewTabsStyle,
        selected: Option<String>,
        tabs: Vec<ViewTab>,
        /// La barre reste accrochée en haut de la page au défilement (faux par défaut).
        sticky: bool,
    },
    List {
        total: Option<u32>,
        items: Vec<ViewListItem>,
        empty: Option<ViewEmpty>,
        more: Option<ViewMore>,
        select: Option<ViewSelect>,
        #[serde(default)]
        thumb: ViewThumb,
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
