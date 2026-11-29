//! Les listes (ordre, fusion, file d'envoi), telles qu'elles traversent la porte.

use serde::{Deserialize, Serialize};
use serde_json::Value;
use ts_rs::TS;

use super::Unknown;
use crate::context::CoreContext;
use crate::door::Refusal;
use crate::octave::lists::list_order::{
    ListOrderSubject, MusicCustomEntry, MusicListNewcomers, MusicListPrefs, apply_custom_order, custom_entries_of,
    default_list_prefs, parse_list_key, parse_list_prefs,
};
use crate::octave::lists::list_sort::{MusicListSubject, sort_list};
use crate::octave::lists::order_merge::{OrderMembership, merge_order};
use crate::octave::lists::order_outbox::{
    FreshEntry, ListPrefsWrite, PlaylistOrderWrite, defer_order_write, enqueue_order_write, order_write_target,
    parse_order_queue, pending_list_prefs, replay_list_prefs, replay_playlist_order, replay_shelf_order,
    settle_order_write,
};

/// La fusion à trois voies d'un ordre changé sans réseau (`mergeOrder`).
#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[ts(export, export_to = "octave/")]
pub struct OrderMergeAsk {
    pub base: Vec<String>,
    pub local: Vec<String>,
    pub remote: Vec<String>,
    /// « remote » (défaut : une playlist) ou « union » (un ordre de clés).
    #[serde(default)]
    #[ts(optional)]
    pub membership: Option<String>,
}

pub fn order_merge(ask: &OrderMergeAsk) -> Vec<String> {
    let membership = if ask.membership.as_deref() == Some("union") {
        OrderMembership::Union
    } else {
        OrderMembership::Remote
    };
    merge_order(&ask.base, &ask.local, &ask.remote, membership)
}

/// Un geste sur la file d'envoi des ordres (`tentacle_octave_order_outbox`).
#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(tag = "op", rename_all = "camelCase")]
#[ts(export, export_to = "octave/")]
pub enum OrderQueueOp {
    /// La file relue du disque : ce qui est mal formé est ignoré.
    Parse,
    /// Un nouveau geste : il remplace l'écriture en attente de sa cible.
    Enqueue {
        #[ts(type = "Record<string, unknown>")]
        write: Unknown,
        #[ts(type = "number")]
        seq: Unknown,
    },
    /// Un envoi réussi.
    Settle {
        target: String,
        #[ts(type = "number")]
        seq: Unknown,
    },
    /// Un envoi échoué faute de réseau.
    Defer { target: String },
}

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[ts(export, export_to = "octave/")]
pub struct OrderQueueAsk {
    /// La file telle qu'elle est gardée (pour `parse` : ce qui a été relu, même illisible).
    #[ts(type = "unknown")]
    pub queue: Unknown,
    #[serde(flatten)]
    pub op: OrderQueueOp,
}

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[ts(export, export_to = "octave/")]
pub struct OrderQueueTold {
    #[ts(type = "Array<Record<string, unknown>>")]
    pub queue: Vec<Value>,
    /// La cible de l'écriture posée (`enqueue`).
    pub target: Option<String>,
}

pub fn order_queue(ask: OrderQueueAsk) -> OrderQueueTold {
    let queue = parse_order_queue(&ask.queue);
    match ask.op {
        OrderQueueOp::Parse => OrderQueueTold { queue, target: None },
        OrderQueueOp::Enqueue { write, seq } => OrderQueueTold {
            target: Some(order_write_target(&write)),
            queue: enqueue_order_write(&queue, &write, &seq),
        },
        OrderQueueOp::Settle { target, seq } => OrderQueueTold {
            queue: settle_order_write(&queue, &target, &seq),
            target: None,
        },
        OrderQueueOp::Defer { target } => OrderQueueTold {
            queue: defer_order_write(&queue, &target),
            target: None,
        },
    }
}

/// Une écriture en attente à rejouer, avec ce que le serveur a maintenant.
#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(tag = "kind", rename_all = "camelCase")]
#[ts(export, export_to = "octave/")]
pub enum OrderReplayAsk {
    ListPrefs {
        write: ListPrefsWrite,
        remote: MusicListPrefs,
    },
    PlaylistOrder {
        write: PlaylistOrderWrite,
        fresh: Vec<FreshEntry>,
    },
    ShelfOrder {
        base: Vec<String>,
        keys: Vec<String>,
        remote: Vec<String>,
    },
}

/// Ce qu'il faut écrire au rejeu.
#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(tag = "kind", rename_all = "camelCase")]
#[ts(export, export_to = "octave/")]
pub enum OrderReplayTold {
    ListPrefs {
        prefs: MusicListPrefs,
    },
    /// `null` : la playlist est déjà dans cet ordre, rien à envoyer.
    #[serde(rename_all = "camelCase")]
    PlaylistOrder {
        entry_ids: Option<Vec<String>>,
    },
    ShelfOrder {
        keys: Vec<String>,
    },
}

pub fn order_replay(ask: &OrderReplayAsk) -> OrderReplayTold {
    match ask {
        OrderReplayAsk::ListPrefs { write, remote } => OrderReplayTold::ListPrefs {
            prefs: replay_list_prefs(write, remote),
        },
        OrderReplayAsk::PlaylistOrder { write, fresh } => OrderReplayTold::PlaylistOrder {
            entry_ids: replay_playlist_order(write, fresh),
        },
        OrderReplayAsk::ShelfOrder { base, keys, remote } => OrderReplayTold::ShelfOrder {
            keys: replay_shelf_order(base, keys, remote),
        },
    }
}

/// La préférence d'ordre d'une liste : la lire, ou savoir ce qui est en attente.
#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[ts(export, export_to = "octave/")]
pub struct ListPrefsAsk {
    /// La clé de la liste telle que reçue (« liked », `playlist:<id>`).
    #[ts(type = "unknown")]
    pub key: Unknown,
    /// Une préférence reçue, à valider.
    #[serde(default)]
    #[ts(optional, type = "unknown")]
    pub value: Option<Unknown>,
    /// La file d'envoi : la préférence en attente pour cette liste en sort.
    #[serde(default)]
    #[ts(optional, type = "unknown")]
    pub queue: Option<Unknown>,
}

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[ts(export, export_to = "octave/")]
pub struct ListPrefsTold {
    /// La clé normalisée ; `null` : ce n'est pas une liste.
    pub key: Option<String>,
    /// La préférence d'office de cette liste.
    pub defaults: Option<MusicListPrefs>,
    /// `value` validée ; `null` : absente ou mal formée.
    pub parsed: Option<MusicListPrefs>,
    /// La préférence en attente d'envoi pour cette liste, telle que gardée.
    #[ts(type = "Record<string, unknown> | null")]
    pub pending: Option<Value>,
}

pub fn list_prefs(ask: &ListPrefsAsk) -> ListPrefsTold {
    let key = parse_list_key(&ask.key);
    let queue = ask.queue.as_ref().map(parse_order_queue).unwrap_or_default();
    // La file est rangée par la clé telle que le client l'a donnée à l'écriture.
    let asked = ask.key.as_str().unwrap_or("");
    ListPrefsTold {
        defaults: key.as_deref().map(default_list_prefs),
        parsed: ask.value.as_ref().and_then(parse_list_prefs),
        pending: pending_list_prefs(&queue, asked).cloned(),
        key,
    }
}

/// L'ordre personnalisé d'une liste : l'appliquer, ou le relever de ce qui est montré.
#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[ts(export, export_to = "octave/")]
pub struct ListCustomOrderAsk {
    /// Les titres dans l'ordre NATUREL de la source.
    pub subjects: Vec<ListOrderSubject>,
    #[serde(default)]
    pub custom: Option<Vec<MusicCustomEntry>>,
    #[serde(default)]
    pub newcomers: MusicListNewcomers,
    /// Pour relever l'ordre montré : `pending[i]` dit le titre n° i en attente.
    #[serde(default)]
    #[ts(optional)]
    pub pending: Option<Vec<bool>>,
}

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[ts(export, export_to = "octave/")]
pub struct ListCustomOrderTold {
    /// Les rangs naturels, dans l'ordre à montrer.
    pub order: Vec<usize>,
    /// L'ordre donné, tel qu'il se garde comme ordre personnalisé.
    pub entries: Vec<MusicCustomEntry>,
}

pub fn list_custom_order(ask: &ListCustomOrderAsk) -> ListCustomOrderTold {
    ListCustomOrderTold {
        order: apply_custom_order(&ask.subjects, ask.custom.as_deref(), ask.newcomers),
        entries: custom_entries_of(&ask.subjects, ask.pending.as_deref().unwrap_or(&[])),
    }
}

/// Le tri d'une liste selon sa préférence (les textes sont comparés par l'hôte).
#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[ts(export, export_to = "octave/")]
pub struct ListSortAsk {
    /// Les titres dans l'ordre NATUREL de la source.
    pub subjects: Vec<MusicListSubject>,
    pub prefs: MusicListPrefs,
    #[serde(default)]
    pub newcomers: MusicListNewcomers,
}

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[ts(export, export_to = "octave/")]
pub struct ListSortTold {
    /// Les rangs naturels, dans l'ordre à montrer.
    pub order: Vec<usize>,
}

pub async fn list_sort(context: &CoreContext, ask: &ListSortAsk) -> Result<ListSortTold, Refusal> {
    let order = sort_list(&context.services, &ask.subjects, &ask.prefs, ask.newcomers).await;
    Ok(ListSortTold {
        order: order.map_err(|_| Refusal("octave_unavailable"))?,
    })
}
