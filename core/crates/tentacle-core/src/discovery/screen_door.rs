//! Sur la porte : les règles que « Pour vous » lit en dessinant — que faire de la page servie
//! pendant une visite, l'élision des phrases traduites, le seuil du démarrage à froid.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::door_cold::COLD_START_TARGET;
use super::reco_view::RecoPageView;
use super::reco_visit::{ServedPageVerdict, has_new_reco_content, served_page_verdict, without_removed};
use super::reco_why::elision::locale_text;

/// Le sort de la page servie.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct RecoServedPage {
    pub verdict: ServedPageVerdict,
    /// Elle apporte une rangée ou un titre que l'écran n'a pas : « Nouvelles suggestions » se propose.
    pub has_new: bool,
    /// `hold` sans rien de neuf : la page à l'écran, sans les titres qu'elle a perdus.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub page: Option<Box<RecoPageView>>,
}

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(tag = "type", rename_all = "camelCase", rename_all_fields = "camelCase")]
#[ts(export)]
pub enum DiscoveryScreenIntent {
    /// Une page vient d'être servie pendant qu'on en parcourt une autre ; `arriving` : on vient d'ouvrir.
    RecoServedPage {
        #[serde(default)]
        #[ts(optional = nullable)]
        shown: Option<Box<RecoPageView>>,
        #[serde(default)]
        #[ts(optional = nullable)]
        served: Option<Box<RecoPageView>>,
        #[serde(default)]
        arriving: bool,
    },
    /// Des phrases déjà traduites, élidées en français (« d'Iron Man », « du Prestige »).
    RecoPhrases { texts: Vec<String>, locale: String },
    /// Les signaux qu'il faut pour des recommandations personnalisées.
    ColdStartTarget,
}

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(tag = "type", content = "data", rename_all = "camelCase")]
#[ts(export)]
pub enum DiscoveryScreenAnswer {
    RecoServedPage(RecoServedPage),
    RecoPhrases(Vec<String>),
    ColdStartTarget(u32),
}

pub fn handle(intent: DiscoveryScreenIntent) -> DiscoveryScreenAnswer {
    use DiscoveryScreenAnswer as A;
    use DiscoveryScreenIntent as I;
    match intent {
        I::RecoServedPage {
            shown,
            served,
            arriving,
        } => {
            let verdict = served_page_verdict(shown.as_deref(), served.as_deref(), arriving);
            let both = shown.as_deref().zip(served.as_deref());
            let has_new = both.is_some_and(|(shown, served)| has_new_reco_content(shown, served));
            let page = both
                .filter(|_| verdict == ServedPageVerdict::Hold && !has_new)
                .map(|(shown, served)| Box::new(without_removed(shown, served)));
            A::RecoServedPage(RecoServedPage { verdict, has_new, page })
        }
        I::RecoPhrases { texts, locale } => {
            A::RecoPhrases(texts.iter().map(|text| locale_text(text, Some(&locale))).collect())
        }
        I::ColdStartTarget => A::ColdStartTarget(COLD_START_TARGET),
    }
}
