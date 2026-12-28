//! L'ACCUEIL ET SES RECOMMANDATIONS, en une demande : le bandeau, la taille des cartes, ce qui se recommande, le compte
//! lié. Un geste relit la mise en page du compte et n'y change que SON champ ; les rangées ont leur éditeur (`home_rows`).

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use ts_rs::TS;

use super::here::personal;
use super::reco::{self, HandheldReco, HandheldRecoChange};
use crate::accounts::account_actions::{
    AccountActionAnswer, AccountActionIntent, LinkedAccounts, handle_account_action,
};
use crate::accounts::home_rows;
use crate::accounts::pref_shapes::{HOME_LAYOUT, read_shaped_pref};
use crate::accounts::prefs::write_pref_document;
use crate::accounts::prefs_lock::home_layout_turn;
use crate::context::CoreContext;
use crate::door::Refusal;
use crate::library::home::hero::{hero_mode_copy_keys, hero_modes_offered};
use crate::library::remote::detail::item;
use crate::library::remote::fetch::Remote;
use crate::session::SessionMode;

const DENSITIES: [&str; 3] = ["compact", "normal", "large"];

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct HandheldHeroChoice {
    /// ⚠️ Traverse le réseau : ne se renomme pas (`resume`, `reco`, `fixed`…).
    pub mode: String,
    pub label_key: String,
    pub hint_key: String,
}

/// Le titre fixe du bandeau.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct HandheldHeroTitle {
    pub id: String,
    /// `null` : il n'est plus dans la bibliothèque, ou elle ne répond pas.
    pub name: Option<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct HandheldHome {
    pub hero: String,
    pub heroes: Vec<HandheldHeroChoice>,
    pub hero_title: Option<HandheldHeroTitle>,
    /// `compact`, `normal`, `large`.
    pub density: String,
    /// `null` : sans serveur Tentacle, rien ne tient ce profil.
    pub reco: Option<HandheldReco>,
    /// `null` : pas de compte à lier ici (en direct, ou au nom d'un autre profil).
    pub linked: Option<LinkedAccounts>,
}

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(tag = "setting", content = "value", rename_all = "camelCase")]
#[ts(export)]
pub enum HandheldHomeChange {
    Hero(String),
    /// Le titre fixe ; `null` : aucun.
    HeroTitle(Option<String>),
    Density(String),
    Reco(HandheldRecoChange),
}

/// La mise en page elle-même, dans l'enveloppe du serveur. PUR.
fn layout_of(document: &Value) -> Value {
    document.get("layout").unwrap_or(document).clone()
}

fn text(layout: &Value, name: &str) -> Option<String> {
    layout.get(name).and_then(Value::as_str).map(str::to_owned)
}

pub async fn read(context: &CoreContext) -> Result<HandheldHome, Refusal> {
    let layout = layout_of(&read_shaped_pref(context, &HOME_LAYOUT).await?);
    let hero = text(&layout, "heroMode").unwrap_or_else(|| "resume".to_owned());
    let capabilities: Vec<String> = context.capabilities.server().into_iter().map(str::to_owned).collect();
    let heroes = hero_modes_offered(&capabilities, Some(&hero))
        .into_iter()
        .map(|mode| {
            let (label_key, hint_key) = hero_mode_copy_keys(mode);
            HandheldHeroChoice {
                mode: mode.to_owned(),
                label_key,
                hint_key,
            }
        })
        .collect();
    let hero_title = match text(&layout, "heroFixedItemId").filter(|_| hero == "fixed") {
        Some(id) => Some(HandheldHeroTitle {
            name: match Remote::open(context) {
                Ok(remote) => item(&remote, &id).await.ok().map(|item| item.name),
                Err(_) => None,
            },
            id,
        }),
        None => None,
    };
    Ok(HandheldHome {
        hero,
        heroes,
        hero_title,
        density: text(&layout, "cardDensity").unwrap_or_else(|| "normal".to_owned()),
        reco: reco::read(context).await.ok().flatten(),
        linked: linked(context).await,
    })
}

async fn linked(context: &CoreContext) -> Option<LinkedAccounts> {
    if context.session.mode() != Some(SessionMode::Server) || !personal(context).await {
        return None;
    }
    match handle_account_action(context, AccountActionIntent::LinkedAccounts).await {
        Ok(AccountActionAnswer::LinkedAccounts { accounts }) => Some(accounts),
        _ => None,
    }
}

pub async fn set(context: &CoreContext, change: HandheldHomeChange) -> Result<HandheldHome, Refusal> {
    let field = match change {
        HandheldHomeChange::Reco(change) => {
            reco::set(context, change).await?;
            return read(context).await;
        }
        HandheldHomeChange::Hero(mode) => ("heroMode", json!(mode)),
        HandheldHomeChange::HeroTitle(id) => ("heroFixedItemId", json!(id)),
        HandheldHomeChange::Density(density) if DENSITIES.contains(&density.as_str()) => {
            ("cardDensity", json!(density))
        }
        HandheldHomeChange::Density(_) => return Err(Refusal("accounts_pref_invalid")),
    };
    let turn = home_layout_turn(context).await;
    let document = read_shaped_pref(context, &HOME_LAYOUT).await?;
    let mut layout = layout_of(&document);
    // Un compte qui n'a encore rien choisi : ses rangées s'écrivent telles qu'on les VOIT. Sans leurs bibliothèques, elles
    // passaient au bout de l'accueil dès qu'on touchait à la taille des cartes.
    if document.get("stored") == Some(&Value::Bool(false))
        && let Ok((_, rows, ..)) = home_rows::layout(context).await
    {
        layout["rows"] = json!(rows);
    }
    layout[field.0] = field.1;
    if let Some(object) = layout.as_object_mut() {
        // Lues, jamais écrites : la route les refuse, ou garde les siennes.
        for read_only in ["stored", "catalog", "extensionRows"] {
            object.remove(read_only);
        }
    }
    write_pref_document(context, &HOME_LAYOUT.document, &layout).await?;
    drop(turn);
    read(context).await
}
