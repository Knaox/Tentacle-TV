//! Ce qui traverse la porte pour les pages d'extension : ce qu'un client demande, ce qu'elles répondent.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::progress::{self, ProgressQuery};
use super::registry::ViewPage;
use super::request::ViewClientContext;
use super::{marks, nav, slots, title};
use crate::extensions::views::{MoreKind, ViewActionResult, ViewDo, ViewDocument, ViewMore, ViewMorePage, ViewValue};

/// Ce qu'un client demande aux pages d'extension.
#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(tag = "type", rename_all = "camelCase", rename_all_fields = "camelCase")]
#[ts(export, rename = "ExtViewsIntent")]
pub enum ViewsIntent {
    /// Les pages que la navigation montre, dessinées par une vue (relit `/api/plugins/active`) ;
    /// `platform` : celles que l'extension déclare pour cette plateforme (`web`, `desktop`, `mobile`, `tv`).
    ViewPages {
        lang: String,
        platform: String,
    },
    /// Au lancement : les pages et leurs entrées telles que l'appareil les a gardées, avant toute réponse du serveur
    /// (`viewPages` les confirme ensuite). Rien de gardé : `null`.
    ViewPagesKept {
        lang: String,
        platform: String,
    },
    /// La dernière vue connue de cet appareil, sans rien demander au serveur. Rien de gardé : `null`.
    ViewKept {
        plugin_id: String,
        path: String,
        #[serde(default)]
        state: BTreeMap<String, String>,
        client: ViewClientContext,
    },
    /// Les entrées de navigation des pages d'extension (place dans la barre, épingles de l'appareil).
    ViewNav {
        lang: String,
        platform: String,
    },
    /// Épingle une page d'extension dans la barre ou l'en retire (`key` : `<extension>:<chemin>`).
    ViewNavPin {
        lang: String,
        platform: String,
        key: String,
        pin: bool,
    },
    /// Les emplacements qu'une extension déclare hors de ses pages (accueil, fiche, recherche).
    ViewSlots {
        lang: String,
    },
    /// Les compteurs des lignes de navigation d'extension, du moment.
    ViewBadges {
        lang: String,
    },
    /// Lit une vue, une fois.
    ViewOpen {
        plugin_id: String,
        path: String,
        #[serde(default)]
        state: BTreeMap<String, String>,
        client: ViewClientContext,
    },
    /// Lit une vue et la SURVEILLE (relectures, génération) jusqu'à `viewUnwatch`.
    ViewWatch {
        plugin_id: String,
        path: String,
        #[serde(default)]
        state: BTreeMap<String, String>,
        client: ViewClientContext,
    },
    /// Change l'état d'une vue surveillée (onglet, filtre, période) et la relit ; `values` :
    /// des valeurs de champ (filtres), mises en texte par le moteur, posées par-dessus `state`.
    ViewRestate {
        handle: u32,
        state: BTreeMap<String, String>,
        #[serde(default)]
        values: BTreeMap<String, ViewValue>,
    },
    /// Relit une vue surveillée maintenant ; `fresh` : la relecture SUIT un geste abouti de
    /// l'utilisateur (« Actualiser », un `call`, un geste de titre) — la clé réservée `fresh=1`.
    ViewRefresh {
        handle: u32,
        #[serde(default)]
        #[ts(optional)]
        fresh: Option<bool>,
    },
    ViewUnwatch {
        handle: u32,
    },
    /// Fait partir un geste `call` ; `values` : ce que l'utilisateur a saisi, `ids` : la sélection.
    ViewCall {
        plugin_id: String,
        action: Box<ViewDo>,
        #[serde(default)]
        values: BTreeMap<String, ViewValue>,
        #[serde(default)]
        #[ts(optional)]
        ids: Option<Vec<String>>,
        client: ViewClientContext,
    },
    /// La page suivante d'une liste ou d'une grille.
    ViewMore {
        plugin_id: String,
        more: ViewMore,
        kind: MoreKind,
        client: ViewClientContext,
    },
    /// Les progressions qui avancent seules, à l'heure dite.
    ViewProgress(ProgressQuery),
    /// Où est un titre TMDB d'une vue dans la bibliothèque du compte (gestes d'app `title`).
    ViewTitle {
        title: String,
    },
    /// Les images d'une vue servies par l'extension, rendues affichables (adresse absolue, jeton
    /// du compte) pour un hôte qui ne joint ni cookie ni en-tête à une image.
    ViewImages {
        urls: Vec<String>,
    },
    /// Bascule Ma liste ou « j'aime » d'un titre TMDB d'une vue (gestes d'app `title`) ; `on` :
    /// le sens voulu quand l'app le connaît, sinon il est lu au moment du geste.
    ViewMark {
        title: String,
        kind: marks::MarkKind,
        #[serde(default)]
        #[ts(optional)]
        on: Option<bool>,
    },
    /// La note du compte sur un titre TMDB d'une vue.
    ViewScore {
        title: String,
    },
    /// Pose la note du compte (1 à 10) sur un titre TMDB d'une vue, ou la retire (`score` absent).
    ViewRate {
        title: String,
        #[serde(default)]
        #[ts(optional)]
        score: Option<f64>,
    },
}

/// Ce que les pages répondent — une variante par intention, du MÊME `type`.
#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(tag = "type", content = "data", rename_all = "camelCase")]
#[ts(export, rename = "ExtViewsAnswer")]
pub enum ViewsAnswer {
    ViewPages(Vec<ViewPage>),
    ViewPagesKept(Option<KeptPages>),
    ViewKept(Option<Box<ViewDocument>>),
    ViewNav(Vec<nav::NavEntry>),
    ViewNavPin(Vec<nav::NavEntry>),
    ViewSlots(Vec<slots::SlotEntry>),
    ViewBadges(Vec<slots::NavBadge>),
    ViewOpen(Box<ViewDocument>),
    ViewWatch(WatchedView),
    ViewRestate(Box<ViewDocument>),
    ViewRefresh(bool),
    ViewUnwatch(bool),
    ViewCall(Box<ViewActionResult>),
    ViewMore(Box<ViewMorePage>),
    ViewProgress(progress::ProgressValues),
    ViewTitle(title::TitleTarget),
    ViewImages(Vec<String>),
    ViewMark(marks::MarkOutcome),
    ViewScore(marks::TitleScore),
    ViewRate(marks::TitleScore),
}

/// Une vue surveillée : son numéro (pour `viewRestate`, `viewUnwatch`, les évènements) et la vue lue.
#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[ts(export, rename = "ExtWatchedView")]
pub struct WatchedView {
    pub handle: u32,
    pub view: Box<ViewDocument>,
}

/// Les pages gardées sur l'appareil, et leurs entrées de navigation.
#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[ts(export, rename = "ExtKeptPages")]
pub struct KeptPages {
    pub pages: Vec<ViewPage>,
    pub nav: Vec<nav::NavEntry>,
}
