//! LA MISE EN PAGE de l'accueil du COMPTE — lue et écrite par la mécanique
//! des préférences (`crate::accounts`) : avec un serveur Tentacle sa route
//! `/api/preferences/home-layout`, en direct les préférences d'affichage de
//! Jellyfin. Le pendant de `useHomeLayout` (api-client), du catalogue et de la
//! validation du serveur (`homeRowCatalog.ts`, `preferences.homeLayout.ts`).
//!
//! Avec un serveur, c'est LUI qui dit le catalogue des rangées qu'il sait
//! servir. En direct, le catalogue est celui que le cœur sert seul : les
//! rangées de la bibliothèque et du compte, sans recommandations.

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use ts_rs::TS;

use super::extension_rows::{self, HomeExtensionRow};
use super::extension_rows_kept;
use super::hero::is_hero_mode;
use super::layout::{HOME_ROW_CAPABILITIES, HomeRowDescriptor, LibraryRef, reconcile_home_rows};
use crate::accounts::{PrefDocument, read_pref_document, write_pref_document};
use crate::context::CoreContext;
use crate::door::Refusal;
use crate::session::SessionMode;

pub const REFUSAL_HOME_LAYOUT_INVALID: &str = "library_home_layout_invalid";

/// Le document de préférences de la mise en page (celui que connaît `accounts`).
pub(super) const HOME_LAYOUT_DOCUMENT: PrefDocument = PrefDocument {
    name: "home-layout",
    server_path: "/api/preferences/home-layout",
};
const CARD_DENSITIES: [&str; 3] = ["compact", "normal", "large"];

/// Toutes les clés de rangée que le contrat connaît (`HOME_ROW_KEYS` du
/// serveur) — elles traversent le réseau, elles ne se renomment pas.
pub const HOME_ROW_KEYS: [&str; 15] = [
    "resume",
    "nextUp",
    "reco:forYou",
    "watched",
    "watchlist",
    "favorites",
    "reco:forYouMovies",
    "reco:inLibrary",
    "reco:anime",
    "reco:discover",
    "reco:trending",
    "reco:serverPulse",
    "reco:community",
    "reco:exploration",
    "reco:bestOfLibrary",
];

/// Les rangées que le cœur sert SEUL, en direct, et celles qui sont allumées d'office.
const DIRECT_HOME_ROWS: [(&str, bool); 5] = [
    ("resume", true),
    ("nextUp", true),
    ("watched", true),
    ("watchlist", true),
    ("favorites", false),
];

/// Une clé connue : une rangée du contrat, ou une bibliothèque (`library:<id>`).
pub fn is_known_home_row_key(key: &str) -> bool {
    HOME_ROW_KEYS.contains(&key)
        || key
            .strip_prefix("library:")
            .is_some_and(|id| !id.is_empty() && id.bytes().all(|byte| byte.is_ascii_alphanumeric() || byte == b'-'))
}

pub fn direct_home_catalog() -> Vec<HomeRowDescriptor> {
    DIRECT_HOME_ROWS
        .iter()
        .map(|(key, enabled)| HomeRowDescriptor {
            key: (*key).to_owned(),
            enabled: *enabled,
        })
        .collect()
}

/// La mise en page du compte, telle que les clients la lisent (`HomeLayoutData`).
#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct HomeLayout {
    pub hero_mode: String,
    pub hero_fixed_item_id: Option<String>,
    pub rows: Vec<HomeRowDescriptor>,
    pub card_density: String,
    /// Faux : le compte n'a encore rien choisi (c'est la mise en page par défaut).
    #[serde(default)]
    pub stored: bool,
    /// Les rangées que le fournisseur sait servir.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub catalog: Option<Vec<HomeRowDescriptor>>,
    /// Les rangées que les extensions posent sur l'accueil, telles que le compte les a réglées
    /// (`extension_rows.rs`) ; `HomeLayoutInput` ne les porte pas : le serveur garde alors les siennes.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    #[ts(optional, as = "Option<Vec<HomeExtensionRow>>")]
    pub extension_rows: Vec<HomeExtensionRow>,
}

/// Ce qu'on écrit : la mise en page sans ce que le fournisseur y ajoute.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct HomeLayoutInput {
    pub hero_mode: String,
    #[serde(default)]
    pub hero_fixed_item_id: Option<String>,
    pub rows: Vec<HomeRowDescriptor>,
    pub card_density: String,
}

fn default_layout(catalog: Vec<HomeRowDescriptor>) -> HomeLayout {
    HomeLayout {
        hero_mode: "reco".to_owned(),
        hero_fixed_item_id: None,
        rows: catalog.clone(),
        card_density: "normal".to_owned(),
        stored: false,
        catalog: Some(catalog),
        extension_rows: Vec::new(),
    }
}

/// Les rangées d'extension d'un document de serveur ; illisibles ou absentes : aucune.
pub fn extension_rows_of(document: &Value) -> Vec<HomeExtensionRow> {
    let rows = document.get("layout").and_then(|layout| layout.get("extensionRows"));
    rows.and_then(|rows| serde_json::from_value(rows.clone()).ok())
        .unwrap_or_default()
}

/// La mise en page d'après le document lu : la réponse du serveur
/// (`{ stored, layout, catalog }`), ou en direct ce qu'on y a écrit.
pub fn layout_from_document(document: Option<Value>, mode: SessionMode) -> HomeLayout {
    let read =
        |value: Option<&Value>| value.and_then(|value| serde_json::from_value::<HomeLayoutInput>(value.clone()).ok());
    match mode {
        SessionMode::Server => {
            let document = document.unwrap_or(Value::Null);
            let catalog: Option<Vec<HomeRowDescriptor>> = document
                .get("catalog")
                .and_then(|catalog| serde_json::from_value(catalog.clone()).ok());
            match read(document.get("layout")) {
                Some(layout) => HomeLayout {
                    hero_mode: layout.hero_mode,
                    hero_fixed_item_id: layout.hero_fixed_item_id,
                    rows: layout.rows,
                    card_density: layout.card_density,
                    stored: document.get("stored").and_then(Value::as_bool) == Some(true),
                    catalog,
                    extension_rows: extension_rows_of(&document),
                },
                None => HomeLayout {
                    catalog: catalog.clone(),
                    ..default_layout(catalog.unwrap_or_default())
                },
            }
        }
        SessionMode::Direct => match read(document.as_ref()) {
            Some(layout) => HomeLayout {
                hero_mode: layout.hero_mode,
                hero_fixed_item_id: layout.hero_fixed_item_id,
                rows: layout.rows,
                card_density: layout.card_density,
                stored: true,
                catalog: Some(direct_home_catalog()),
                extension_rows: Vec::new(),
            },
            None => default_layout(direct_home_catalog()),
        },
    }
}

/// La mise en page, et les rangées à MONTRER : réconciliées avec les
/// bibliothèques du compte, réduites à ce que le fournisseur sert et offre.
#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct HomeLayoutView {
    pub layout: HomeLayout,
    pub rows: Vec<HomeRowDescriptor>,
}

pub async fn home_layout(context: &CoreContext) -> Result<HomeLayoutView, Refusal> {
    let mode = context.session.mode().ok_or(Refusal("no_session"))?;
    let remote = crate::library::remote::fetch::Remote::open(context)?;
    // La préférence et les bibliothèques DE FRONT (D-32) : aucune n'attend l'autre. En série, chaque
    // accueil payait un aller-retour de plus. Les bibliothèques sont celles que la barre du haut a
    // déjà lues (`libraries_memo`, le `useLibraries` partagé du web) : lues en direct, `Views`
    // retenait toutes les rangées de l'accueil ~90 ms au banc pour une liste déjà connue.
    let (document, views) = crate::library::remote::libraries::futures_pair(
        Box::pin(read_pref_document(context, &HOME_LAYOUT_DOCUMENT)),
        Box::pin(crate::library::remote::libraries::library_views(&remote)),
    )
    .await;
    let document = document?;
    let answer = document.as_ref().filter(|_| mode == SessionMode::Server);
    let placed_rows = extension_rows_kept::kept(context, answer.unwrap_or(&Value::Null)).await;
    if let Some(answer) = answer {
        extension_rows_kept::move_to_account(context, answer);
    }
    let layout = HomeLayout {
        extension_rows: placed_rows,
        ..layout_from_document(document, mode)
    };
    // Une bibliothèque que Tentacle ne montre pas (musique…) n'a pas de rangée (D-15) : déjà écartée.
    let libraries: Vec<LibraryRef> = views?
        .into_iter()
        .map(|entry| LibraryRef {
            id: entry.view.id,
            name: entry.view.name,
        })
        .collect();
    let catalog = layout.catalog.as_deref();
    // Une mise en page jamais choisie ANCRE les bibliothèques à leur place d'usage.
    let reconciled = reconcile_home_rows(&layout.rows, &libraries, !layout.stored, catalog);
    let declared: Vec<String> = HOME_ROW_CAPABILITIES
        .iter()
        .filter(|(_, capability)| context.capabilities.server_has(capability))
        .map(|(_, capability)| (*capability).to_owned())
        .collect();
    let placed = extension_rows::arranged(&reconciled, &layout.extension_rows);
    let rows = extension_rows::visible(&placed, catalog, &declared);
    Ok(HomeLayoutView { layout, rows })
}

/// Écrit la mise en page du compte, après l'avoir vérifiée comme le fait le
/// serveur (en direct personne d'autre ne le fait).
pub async fn save_home_layout(context: &CoreContext, layout: &HomeLayoutInput) -> Result<(), Refusal> {
    let valid = is_hero_mode(&layout.hero_mode)
        && CARD_DENSITIES.contains(&layout.card_density.as_str())
        && layout.hero_fixed_item_id.as_ref().is_none_or(|id| id.len() <= 64)
        && layout.rows.len() <= 60
        && layout
            .rows
            .iter()
            .all(|row| row.key.len() <= 80 && is_known_home_row_key(&row.key));
    if !valid {
        return Err(Refusal(REFUSAL_HOME_LAYOUT_INVALID));
    }
    let body = json!({
        "heroMode": layout.hero_mode,
        "heroFixedItemId": layout.hero_fixed_item_id,
        "rows": layout.rows,
        "cardDensity": layout.card_density,
    });
    write_pref_document(context, &HOME_LAYOUT_DOCUMENT, &body).await?;
    Ok(())
}
