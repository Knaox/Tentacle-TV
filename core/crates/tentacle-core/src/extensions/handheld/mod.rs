//! LES EXTENSIONS D'UN TÉLÉPHONE OU D'UNE TABLETTE. Là, une extension a une place à elle dans la barre, ses pages sont des
//! rubriques, et l'une d'elles peut n'avoir qu'une page web (sans vues, ou servie par un serveur d'avant) : l'app la montre
//! alors telle quelle. Le moteur dit la liste entière, où mène un lien, et ce qu'ouvre une notification ; l'app dessine.
//!
//! Aucune ligne propre à une extension.

pub mod counts;
pub mod form;
pub mod hold;
pub mod landing;
pub mod list;
pub mod patience;
pub mod tap;
pub mod target;
#[cfg(test)]
mod tests;
#[cfg(test)]
mod tests_hold;
#[cfg(test)]
mod tests_tap;

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::context::CoreContext;
use crate::door::Refusal;
use crate::extensions::views::{ViewAction, ViewField, ViewValue};
use counts::ExtensionCounts;
use form::ViewForm;
use hold::{HeldView, HoldAsk};
use landing::{LandingAsk, ViewLanding};
use list::ExtensionList;
use tap::{NotificationTap, TapAsk};

/// Le nom de cette plateforme chez une extension (`platforms`).
pub const MOBILE: &str = "mobile";

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(tag = "type", rename_all = "camelCase", rename_all_fields = "camelCase")]
#[ts(export, rename = "ExtHandheldIntent")]
pub enum HandheldIntent {
    /// Toutes les extensions du compte qui ont une page ici, avec ou sans vues. Refusée tant que le serveur n'a rien dit : une
    /// liste vide, elle, veut dire « aucune ».
    ExtensionList { lang: String },
    /// Ce que l'appareil en a gardé, en attendant. Rien de gardé : `null`. Elle montre une page, elle ne prouve jamais une absence.
    ExtensionListKept { lang: String },
    /// Les compteurs de l'onglet, et quand les redemander.
    ExtensionCounts { lang: String },
    /// Où mène un lien vers une page d'extension, ou un titre que la bibliothèque n'a pas.
    ViewLanding(LandingAsk),
    /// Lit une vue et la surveille, avec la patience d'une ouverture. Jamais refusée : la réponse dit pourquoi et quand redemander.
    ViewHold(HoldAsk),
    /// Une offre montrée de mémoire, telle que l'extension la fait maintenant ; `null` : elle ne la fait plus.
    ViewOffer { view: HoldAsk, action: Box<ViewAction> },
    /// Ce qui partirait d'un formulaire, et ce qui y manque.
    ViewForm {
        fields: Vec<ViewField>,
        #[serde(default)]
        edited: BTreeMap<String, ViewValue>,
    },
    /// Ce qu'ouvre une notification touchée, dans la cloche ou dans le centre du système.
    NotificationTap(TapAsk),
}

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(tag = "type", content = "data", rename_all = "camelCase")]
#[ts(export, rename = "ExtHandheldAnswer")]
pub enum HandheldAnswer {
    ExtensionList(Box<ExtensionList>),
    ExtensionListKept(Option<Box<ExtensionList>>),
    ExtensionCounts(ExtensionCounts),
    ViewLanding(Box<ViewLanding>),
    ViewHold(HeldView),
    ViewOffer(Option<Box<ViewAction>>),
    ViewForm(ViewForm),
    NotificationTap(NotificationTap),
}

pub async fn handle(context: &CoreContext, intent: HandheldIntent) -> Result<HandheldAnswer, Refusal> {
    Ok(match intent {
        HandheldIntent::ExtensionList { lang } => {
            HandheldAnswer::ExtensionList(Box::new(list::read(context, &lang).await?))
        }
        HandheldIntent::ExtensionListKept { lang } => {
            HandheldAnswer::ExtensionListKept(list::kept(context, &lang).map(Box::new))
        }
        HandheldIntent::ExtensionCounts { lang } => {
            HandheldAnswer::ExtensionCounts(counts::read(context, &lang).await?)
        }
        HandheldIntent::ViewLanding(ask) => {
            HandheldAnswer::ViewLanding(Box::new(landing::resolve(context, &ask).await?))
        }
        HandheldIntent::ViewHold(ask) => HandheldAnswer::ViewHold(hold::hold(context, &ask).await),
        HandheldIntent::ViewOffer { view, action } => {
            HandheldAnswer::ViewOffer(hold::offer(context, &view, *action).await.map(Box::new))
        }
        HandheldIntent::ViewForm { fields, edited } => HandheldAnswer::ViewForm(form::form_of(&fields, &edited)),
        HandheldIntent::NotificationTap(ask) => HandheldAnswer::NotificationTap(tap::open(context, &ask).await),
    })
}
