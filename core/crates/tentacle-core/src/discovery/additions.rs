//! Les ARRIVÉES dans la bibliothèque, annoncées EN DIFFÉRÉ quand il n'y a pas
//! de serveur Tentacle pour les pousser : l'hôte réveille le cœur (tâche de
//! fond du système, ou retour au premier plan), le cœur regarde ce qui est
//! arrivé depuis sa dernière visite et dit QUOI annoncer ; l'hôte pose la
//! notification locale. Avec un serveur, rien ne change : c'est lui qui pousse.
//!
//! La détection est celle du serveur, réduite à ce qu'un appareil peut tenir :
//! un DIFF d'identifiants contre ce qu'il a déjà vu (base locale, par compte).
//! - La première visite d'un compte ne dit rien : elle prend ses marques.
//! - Un titre dont les métadonnées ne sont pas prêtes attend la visite suivante.
//! - Sur l'Apple TV la base est un cache : vidée, la visite suivante reprend
//!   ses marques (une annonce manquée, jamais une rafale).

use rusqlite::params;
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::additions_format::{AnnouncementText, LibItem, PushLang, compose_items, push_target};
use crate::context::CoreContext;
use crate::door::Refusal;
use crate::extensions::titles::tmdb_id_text;
use crate::storage::{DomainMigrations, Migration, StorageError};

/// Ce qu'on demande à Jellyfin : les derniers films et épisodes ajoutés.
pub const ADDITIONS_LIMIT: usize = 50;
/// Au plus autant d'identifiants gardés par compte.
const KNOWN_MAX: i64 = 400;
/// La ligne qui dit « ce compte a pris ses marques » (une bibliothèque vide n'en laisse pas d'autre).
const BASELINE: &str = "";

pub const MIGRATIONS: DomainMigrations = DomainMigrations {
    domain: "discovery",
    migrations: &[Migration {
        version: 1,
        name: "seen_additions",
        sql: "CREATE TABLE discovery_seen_additions (
                  user_id TEXT NOT NULL,
                  item_id TEXT NOT NULL,
                  seen_at INTEGER NOT NULL,
                  PRIMARY KEY (user_id, item_id)
              ) STRICT;",
    }],
};

/// Les métadonnées d'un titre sont-elles prêtes pour une annonce propre ?
/// (Le serveur attend aussi l'identité TMDB de la SÉRIE d'un épisode, qu'il
/// résout à part : pas ici.)
pub fn is_ready(item: &LibItem) -> bool {
    match item.r#type.as_str() {
        "Episode" => item.series_name.is_some() && item.parent_index_number.is_some() && item.index_number.is_some(),
        "Movie" => {
            let tmdb = item
                .provider_ids
                .as_ref()
                .and_then(|ids| ids.get("Tmdb"))
                .and_then(|raw| tmdb_id_text(raw));
            !item.name.is_empty() && tmdb.is_some()
        }
        _ => true,
    }
}

/// Ce qu'une visite décide : quoi annoncer, quoi retenir.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct AdditionsPlan {
    pub announce: Vec<LibItem>,
    pub remember: Vec<String>,
}

/// Règle PURE. `known` : ce que le compte a déjà vu ; `None` : sa première
/// visite. `latest` : les derniers ajouts, le plus récent d'abord.
pub fn plan_additions(latest: &[LibItem], known: Option<&[String]>) -> AdditionsPlan {
    let Some(known) = known else {
        return AdditionsPlan {
            announce: Vec::new(),
            remember: latest.iter().map(|item| item.id.clone()).collect(),
        };
    };
    let fresh: Vec<&LibItem> = latest
        .iter()
        .filter(|item| !known.contains(&item.id) && is_ready(item))
        .collect();
    AdditionsPlan {
        announce: fresh.iter().map(|item| (*item).clone()).collect(),
        remember: fresh.iter().map(|item| item.id.clone()).collect(),
    }
}

/// Ce que le compte a déjà vu ; `None` s'il n'a jamais pris ses marques.
fn known_additions(context: &CoreContext, user_id: &str) -> Result<Option<Vec<String>>, StorageError> {
    context.storage.run(|db| {
        let mut statement = db.prepare("SELECT item_id FROM discovery_seen_additions WHERE user_id = ?1")?;
        let ids: Vec<String> = statement
            .query_map(params![user_id], |row| row.get(0))?
            .collect::<Result<_, _>>()?;
        Ok(if ids.is_empty() {
            None
        } else {
            Some(ids.into_iter().filter(|id| id != BASELINE).collect())
        })
    })
}

fn remember_additions(context: &CoreContext, user_id: &str, ids: &[String], now_ms: i64) -> Result<(), StorageError> {
    context.storage.transaction(|db| {
        let mut insert = db.prepare(
            "INSERT OR IGNORE INTO discovery_seen_additions (user_id, item_id, seen_at) VALUES (?1, ?2, ?3)",
        )?;
        insert.execute(params![user_id, BASELINE, now_ms])?;
        for id in ids {
            insert.execute(params![user_id, id, now_ms])?;
        }
        // Les plus anciens s'en vont : un titre sorti des derniers ajouts ne reviendra pas comme une nouveauté.
        db.execute(
            "DELETE FROM discovery_seen_additions WHERE user_id = ?1 AND item_id <> ?2 AND rowid NOT IN (
                 SELECT rowid FROM discovery_seen_additions WHERE user_id = ?1 AND item_id <> ?2
                 ORDER BY seen_at DESC, rowid DESC LIMIT ?3)",
            params![user_id, BASELINE, KNOWN_MAX],
        )?;
        Ok(())
    })
}

#[derive(Serialize, Deserialize)]
struct ItemsEnvelope {
    #[serde(rename = "Items", default)]
    items: Vec<LibItem>,
}

/// Où mène l'annonce : la fiche d'un titre.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, rename = "DiscoveryAnnouncementTarget")]
pub struct AnnouncementTarget {
    #[serde(deserialize_with = "crate::wire::fixed")]
    pub kind: crate::wire::FixedStr,
    pub item_id: String,
}

/// Les données d'une annonce — celles de la notification poussée par le serveur aujourd'hui.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, rename = "DiscoveryAnnouncementData")]
pub struct AnnouncementData {
    #[serde(deserialize_with = "crate::wire::fixed")]
    pub r#type: crate::wire::FixedStr,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub ref_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub target: Option<AnnouncementTarget>,
}

/// Une annonce prête à poser : ses mots, et où elle mène.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export, rename = "DiscoveryAnnouncement")]
pub struct Announcement {
    pub title: String,
    pub body: String,
    pub data: AnnouncementData,
}

pub fn announcement(items: &[LibItem], lang: PushLang) -> Announcement {
    let AnnouncementText { title, body } = compose_items(items, lang);
    let item_id = push_target(items);
    let target = item_id
        .clone()
        .map(|item_id| AnnouncementTarget { kind: "item", item_id });
    Announcement {
        title,
        body,
        data: AnnouncementData {
            r#type: "library_added",
            ref_id: item_id,
            target,
        },
    }
}

/// La visite : lit les derniers ajouts chez Jellyfin, les compare à ce que le
/// compte a déjà vu, retient, et rend l'annonce à poser (ou rien).
pub async fn check_additions(context: &CoreContext, lang: PushLang) -> Result<Option<Announcement>, Refusal> {
    let jellyfin = context.jellyfin()?;
    let user_id = context.session.user_id().ok_or(Refusal("no_session"))?;
    let limit = ADDITIONS_LIMIT.to_string();
    let query = [
        ("Recursive", "true"),
        ("IncludeItemTypes", "Movie,Episode"),
        ("SortBy", "DateCreated"),
        ("SortOrder", "Descending"),
        ("Limit", limit.as_str()),
        ("Fields", "ProviderIds"),
        ("EnableImages", "false"),
        ("EnableTotalRecordCount", "false"),
    ];
    let latest: ItemsEnvelope = jellyfin.get(&format!("/Users/{user_id}/Items"), &query).await?;
    let known = known_additions(context, &user_id).map_err(|error| Refusal(error.code()))?;
    let plan = plan_additions(&latest.items, known.as_deref());
    remember_additions(context, &user_id, &plan.remember, context.now_ms()).map_err(|error| Refusal(error.code()))?;
    Ok((!plan.announce.is_empty()).then(|| announcement(&plan.announce, lang)))
}
