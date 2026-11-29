//! Ce que chaque entrée de la vue d'ensemble DIT et PROPOSE (`attentionCopy.ts`) :
//! ses clés i18n (espace `adminOverview`, la variante d'abord) et son unique
//! action. De l'affichage : quel texte, quelle page — aucune décision.

use tentacle_gpui_kit::i18n::{current_lang, lookup, translate_with};

/// L'action d'une entrée.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EntryAction {
    /// La page qui règle le problème (`section`, ancre).
    Link {
        section: &'static str,
        anchor: &'static str,
        label: &'static str,
    },
    /// Une carte de la vue d'ensemble (la mise à jour du serveur).
    Anchor { target: &'static str, label: &'static str },
    /// L'entrée se déplie sur son détail.
    Toggle { label: &'static str, hide: &'static str },
}

pub fn entry_action(id: &str) -> EntryAction {
    use EntryAction::*;
    match id {
        "jellyfinNotConfigured" => Link {
            section: "services",
            anchor: "jellyfin",
            label: "configure",
        },
        "jellyfinUnreachable" => Link {
            section: "services",
            anchor: "jellyfin",
            label: "entry_jellyfinUnreachable_action",
        },
        "jellyfinKeyRejected" => Link {
            section: "services",
            anchor: "jellyfin",
            label: "entry_jellyfinKeyRejected_action",
        },
        "databaseDown" => Link {
            section: "system",
            anchor: "database",
            label: "entry_databaseDown_action",
        },
        "jellyfinIncompatible" => Link {
            section: "services",
            anchor: "compat",
            label: "entry_jellyfinIncompatible_action",
        },
        "serverUpdateRequired" => Anchor {
            target: "server-update",
            label: "entry_serverUpdateRequired_action",
        },
        "extensionsRefused" => Link {
            section: "plugins",
            anchor: "",
            label: "entry_extensionsRefused_action",
        },
        "databaseSourceChanged" => Link {
            section: "system",
            anchor: "database",
            label: "entry_databaseSourceChanged_action",
        },
        "databaseNeverMigrated" => Link {
            section: "system",
            anchor: "database",
            label: "entry_databaseNeverMigrated_action",
        },
        "publicUrl" => Link {
            section: "services",
            anchor: "publicurl",
            label: "configure",
        },
        "tmdbKey" => Link {
            section: "metadata",
            anchor: "tmdb",
            label: "configure",
        },
        "jellyfin" => Toggle {
            label: "entry_jellyfin_action",
            hide: "entry_jellyfin_hideAction",
        },
        "segmentPlugins" => Link {
            section: "services",
            anchor: "segments",
            label: "entry_segmentPlugins_action",
        },
        "directPlay" => Link {
            section: "services",
            anchor: "directstreaming",
            label: "configure",
        },
        _ => Toggle {
            label: "entry_removeMariadb_action",
            hide: "entry_removeMariadb_hideAction",
        },
    }
}

/// Le texte d'une partie (`title`, `body`, `details`) : la clé la plus précise qui existe.
pub fn entry_text(id: &str, variant: Option<&str>, part: &str, values: &[(&str, String)]) -> String {
    let lang = current_lang();
    let precise = variant.map(|v| format!("adminOverview:entry_{id}_{v}_{part}"));
    let plain = format!("adminOverview:entry_{id}_{part}");
    let key = precise.filter(|key| lookup(lang, key).is_some()).unwrap_or(plain);
    translate_with(lang, &key, values)
}

/// Les entrées dont le détail n'est qu'une phrase.
pub fn has_text_details(id: &str) -> bool {
    matches!(
        id,
        "jellyfinNotConfigured"
            | "jellyfinUnreachable"
            | "jellyfinKeyRejected"
            | "databaseDown"
            | "jellyfinIncompatible"
            | "serverUpdateRequired"
            | "extensionsRefused"
            | "databaseSourceChanged"
            | "databaseNeverMigrated"
            | "tmdbKey"
    )
}
