//! Sur la porte : les règles que les écrans du compte lisent en dessinant — l'entrée « Jumeler la
//! TV » ou « Connexion rapide », les mots d'un code approuvé, l'économie de données en vigueur.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::approve_code::ApproveOutcome;
use super::pair_entry::{PairEntry, pair_entry_with, quick_connect_outcome_key};
use super::settings_catalog::data_saver::{DATA_SAVER_STORAGE_KEY, resolve_data_saver};
use crate::context::CoreContext;
use crate::door::Refusal;
use crate::session::Provider;

/// L'économie de données de cet appareil.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct DataSaverView {
    /// En vigueur maintenant.
    pub on: bool,
    /// Ce que l'appareil garde (`auto`, `on`, `off`) ; `null` : rien, donc `auto`.
    pub stored: Option<String>,
    /// Sa clé de stockage. ⚠️ Jamais renommée.
    pub key: String,
}

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(tag = "type", rename_all = "camelCase", rename_all_fields = "camelCase")]
#[ts(export)]
pub enum AccountsScreenIntent {
    /// L'entrée du menu et sa page, d'après QUI rend `account.pairTv` et `account.quickConnect`
    /// (`capabilities`) ; `null` : personne, aucune entrée.
    PairEntry {
        #[serde(default)]
        #[ts(optional = nullable)]
        pair_tv: Option<Provider>,
        #[serde(default)]
        #[ts(optional = nullable)]
        quick_connect: Option<Provider>,
    },
    /// La clé i18n de ce qu'est devenu un code Quick Connect approuvé (`approveCode`).
    QuickConnectOutcome { outcome: ApproveOutcome },
    /// L'économie de données est-elle en vigueur ? `slowLink` : le lien est lent (mesuré par l'hôte).
    DataSaver {
        #[serde(default)]
        slow_link: bool,
    },
}

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(tag = "type", content = "data", rename_all = "camelCase")]
#[ts(export)]
pub enum AccountsScreenAnswer {
    PairEntry(Option<PairEntry>),
    QuickConnectOutcome(String),
    DataSaver(DataSaverView),
}

pub async fn handle(context: &CoreContext, intent: AccountsScreenIntent) -> Result<AccountsScreenAnswer, Refusal> {
    use AccountsScreenAnswer as A;
    use AccountsScreenIntent as I;
    Ok(match intent {
        I::PairEntry { pair_tv, quick_connect } => A::PairEntry(pair_entry_with(pair_tv, quick_connect)),
        I::QuickConnectOutcome { outcome } => A::QuickConnectOutcome(quick_connect_outcome_key(outcome).to_owned()),
        I::DataSaver { slow_link } => {
            let stored = context
                .services
                .store
                .get(DATA_SAVER_STORAGE_KEY)
                .await
                .map_err(|error| Refusal(error.code()))?;
            A::DataSaver(DataSaverView {
                on: resolve_data_saver(stored.as_deref(), slow_link),
                stored,
                key: DATA_SAVER_STORAGE_KEY.to_owned(),
            })
        }
    })
}
