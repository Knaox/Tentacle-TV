//! Les RÈGLES DES PAGES d'Octave que l'interface Dioxus demande au moteur —
//! `shared/octave/pages/`, `shared/octave/actions/`, `shared/octave/engine/crossfade*` :
//! le mot d'accueil, le menu d'actions d'une collection, la transition douce.
//! Pures : elles ne touchent ni au réseau ni au stockage (le réglage de la
//! transition se lit et s'écrit par les réglages de l'appareil).

pub mod album_format;
pub mod collection_actions;
pub mod crossfade;
pub mod energy;
pub mod greeting;
pub mod home_view;
pub mod library_view;
pub mod releases;
mod rows;
pub mod search_layout;
pub mod shelves_now;
pub mod suggestions;
pub mod tint;
pub mod visits;

#[cfg(test)]
mod energy_parity_tests;
#[cfg(test)]
mod search_layout_tests;
#[cfg(test)]
mod view_tests;

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::octave::lists::{pending_liked::merge_liked, pending_playlist::merge_playlist};
use rows::rows;

use collection_actions::{CollectionAction, CollectionActionContext, collection_actions};
use crossfade::{CrossfadeView, crossfade_at_position, crossfade_step, crossfade_view};
use greeting::{Greeting, LocalTime, greeting_name, pick_greeting};

/// Ce qu'une page demande.
#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(tag = "op", rename_all = "camelCase", rename_all_fields = "camelCase")]
#[ts(export, export_to = "octave/", rename = "OctavePageAsk")]
pub enum PageAsk {
    /// Le mot d'accueil : l'heure de l'appareil, le nom du compte, l'artiste écouté en dernier.
    Greeting {
        now_ms: f64,
        /// Le décalage de l'heure locale sur UTC, en minutes (Paris l'été : 120).
        utc_offset_minutes: i32,
        #[serde(default)]
        account_name: Option<String>,
        #[serde(default)]
        artist: Option<String>,
        /// Ce qui distingue deux comptes du même appareil.
        #[serde(default)]
        seed: String,
    },
    /// Le menu d'actions d'un album, d'un artiste ou d'une playlist.
    CollectionActions { context: CollectionActionContext },
    /// La transition douce telle que son contrôle la montre : la durée (`ms`), ou le point touché sur
    /// la réglette (`at`, 0 → 1), ou un cran de plus ou de moins (`step`) ; le dessin tient dans
    /// `width` × `height`.
    Crossfade {
        ms: f64,
        #[serde(default)]
        at: Option<f64>,
        #[serde(default)]
        step: Option<i64>,
        width: f64,
        height: f64,
    },
    /// Les pages consultées (`recentVisits`) : `stored` est la valeur de `tentacle_octave_recent_visits`.
    RecentVisits {
        #[serde(default)]
        stored: Option<String>,
        owner: String,
        /// Les « Pour vous » de l'accueil d'Octave (`forYou`) : avec eux, les étagères de la recherche vide.
        #[serde(default)]
        #[ts(optional, type = "unknown")]
        home: Option<serde_json::Value>,
    },
    /// Une page d'album ou d'artiste ouverte : la nouvelle valeur du stockage (`recordVisitTo`).
    RecordVisit {
        #[serde(default)]
        stored: Option<String>,
        owner: String,
        kind: String,
        #[ts(type = "unknown")]
        item: serde_json::Value,
        at: f64,
    },
    /// Les parutions d'un artiste rangées par type (`groupReleases`).
    ReleaseGroups { releases: Vec<releases::ReleaseFacts> },
    /// La teinte d'une pochette (`artworkTint.ts`) : ses pixels RGBA, une vignette réduite (24 × 24).
    ArtworkTint {
        #[ts(type = "Array<number>")]
        pixels: Vec<u8>,
    },
    /// Les suggestions de la barre de recherche (`buildSuggestions`) : la frappe, les recherches récentes, et
    /// la bibliothèque puis l'extension (`{ kind, title, subtitle, text?, unplayable? }`).
    Suggestions {
        draft: String,
        recents: Vec<String>,
        #[ts(type = "Array<unknown>")]
        library: Vec<serde_json::Value>,
    },
    /// La qualité d'une parution (`bestFormat`) : les formats de ses titres (`null` sans format).
    BestFormat {
        #[ts(type = "Array<unknown>")]
        formats: Vec<serde_json::Value>,
    },
    /// Un pas de la HOULE (`oceanEnergy.ts`) : l'état d'avant (`null` : aucune mesure encore), le niveau RMS du
    /// son (dBFS ; `null` : pas de mesure), le temps écoulé, un nouveau titre, l'allure que l'écran montre.
    SwellEnergy {
        #[serde(default)]
        state: Option<energy::EnergyState>,
        #[serde(default)]
        level_db: Option<f64>,
        dt_ms: f64,
        #[serde(default)]
        track_changed: bool,
        #[serde(default)]
        shown: Option<energy::SwellDrive>,
    },
    /// La MISE EN PAGE d'une recherche validée (`searchLayout.ts`) : la réponse de la bibliothèque (`null` : pas
    /// encore) et les listes MONTRÉES de l'extension de musique (`null` : aucune) → `searchLayout`.
    SearchLayout {
        #[serde(default)]
        #[ts(type = "unknown")]
        library: serde_json::Value,
        #[serde(default)]
        #[ts(type = "unknown")]
        external: serde_json::Value,
    },
    /// « Titres likés » et les attentes de l'extension (`mergeLiked`) : les favoris (`MusicTrack[]`), les attentes
    /// (`PendingMusicItem[]`) → `likedRows` (`ListRow[]`).
    MergeLiked {
        #[serde(default)]
        #[ts(type = "Array<unknown>")]
        liked: Vec<serde_json::Value>,
        #[serde(default)]
        #[ts(type = "Array<unknown>")]
        pending: Vec<serde_json::Value>,
    },
    /// Une playlist et ses attentes (`mergePlaylist`) : ses entrées, les attentes, son identifiant → `likedRows`.
    MergePlaylist {
        #[serde(default)]
        #[ts(type = "Array<unknown>")]
        entries: Vec<serde_json::Value>,
        #[serde(default)]
        #[ts(type = "Array<unknown>")]
        pending: Vec<serde_json::Value>,
        playlist_id: String,
    },
}

#[derive(Clone, Debug, Default, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, export_to = "octave/", rename = "OctavePageTold")]
pub struct PageTold {
    pub greeting: Option<Greeting>,
    pub actions: Option<Vec<CollectionAction>>,
    pub crossfade: Option<CrossfadeView>,
    /// La teinte en triplet CSS (« r, g, b ») ; rien pour une pochette sans couleur.
    #[serde(default)]
    pub tint: Option<String>,
    #[serde(default)]
    pub release_groups: Option<Vec<releases::ReleaseGroup>>,
    /// Les pages consultées (albums et artistes, tels que la carte les montre).
    #[serde(default)]
    #[ts(type = "Array<unknown> | null")]
    pub visits: Option<Vec<serde_json::Value>>,
    /// Les étagères de la recherche vide (`buildRecentShelves`) : albums, puis artistes.
    #[serde(default)]
    #[ts(type = "Array<unknown> | null")]
    pub shelf_albums: Option<Vec<serde_json::Value>>,
    #[serde(default)]
    #[ts(type = "Array<unknown> | null")]
    pub shelf_artists: Option<Vec<serde_json::Value>>,
    /// La nouvelle valeur du stockage des pages consultées (à écrire telle quelle).
    #[serde(default)]
    pub stored: Option<String>,
    // `suggestions` : les suggestions de la barre, dans l'ordre des flèches.
    #[serde(default)]
    #[ts(type = "Array<unknown> | null")]
    pub suggestions: Option<Vec<serde_json::Value>>,
    // `bestFormat` : le meilleur format (`MusicAudioFormat`), ou rien.
    #[serde(default)]
    #[ts(type = "unknown")]
    pub best_format: Option<serde_json::Value>,
    /// `swellEnergy` : l'état d'après, l'allure de la houle, et si elle vaut d'être poussée.
    #[serde(default)]
    pub swell: Option<energy::SwellTold>,
    /// `searchLayout` : la page (`SearchLayout` de `searchLayout.ts`, plus `empty` : `isEmptyLayout`). En boîte : la
    /// réponse de la porte garde sa taille (`clippy::large_enum_variant`), le JSON est le même.
    #[serde(default)]
    #[ts(type = "unknown")]
    pub search_layout: Option<Box<serde_json::Value>>,
    /// `mergeLiked`, `mergePlaylist` : les rangées (`ListRow[]`), en boîte comme la mise en page.
    #[serde(default)]
    #[ts(type = "Array<unknown> | null")]
    pub liked_rows: Option<Box<Vec<serde_json::Value>>>,
}

pub fn page(ask: PageAsk) -> PageTold {
    match ask {
        PageAsk::Greeting {
            now_ms,
            utc_offset_minutes,
            account_name,
            artist,
            seed,
        } => PageTold {
            greeting: Some(pick_greeting(
                LocalTime::from_utc(now_ms, utc_offset_minutes),
                greeting_name(account_name.as_deref()).as_deref(),
                artist.as_deref().filter(|artist| !artist.is_empty()),
                &seed,
            )),
            ..PageTold::default()
        },
        PageAsk::CollectionActions { context } => PageTold {
            actions: Some(collection_actions(&context)),
            ..PageTold::default()
        },
        PageAsk::Crossfade {
            ms,
            at,
            step,
            width,
            height,
        } => {
            let ms = match (at, step) {
                (Some(at), _) => crossfade_at_position(at),
                (None, Some(step)) => crossfade_step(ms, step),
                (None, None) => ms,
            };
            PageTold {
                crossfade: Some(crossfade_view(ms, width, height)),
                ..PageTold::default()
            }
        }
        PageAsk::RecentVisits { stored, owner, home } => {
            let visits = visits::recent_visits(stored.as_deref(), &owner);
            let (albums, artists) = visits::recent_shelves(&visits, home.as_ref());
            PageTold {
                visits: Some(visits),
                shelf_albums: Some(albums),
                shelf_artists: Some(artists),
                ..PageTold::default()
            }
        }
        PageAsk::RecordVisit {
            stored,
            owner,
            kind,
            item,
            at,
        } => PageTold {
            stored: visits::record_visit(stored.as_deref(), &owner, &kind, &item, at),
            ..PageTold::default()
        },
        PageAsk::ReleaseGroups { releases } => PageTold {
            release_groups: Some(releases::group_releases(&releases)),
            ..PageTold::default()
        },
        PageAsk::ArtworkTint { pixels } => PageTold {
            tint: tint::tint_from_pixels(&pixels).map(tint::rgb_triplet),
            ..PageTold::default()
        },
        PageAsk::Suggestions {
            draft,
            recents,
            library,
        } => PageTold {
            suggestions: Some(suggestions::build_suggestions(&draft, &recents, &library)),
            ..PageTold::default()
        },
        PageAsk::BestFormat { formats } => PageTold {
            best_format: album_format::best_format(&formats),
            ..PageTold::default()
        },
        PageAsk::SwellEnergy {
            state,
            level_db,
            dt_ms,
            track_changed,
            shown,
        } => PageTold {
            swell: Some(energy::swell_step(state, level_db, dt_ms, track_changed, shown)),
            ..PageTold::default()
        },
        PageAsk::SearchLayout { library, external } => PageTold {
            search_layout: Some(Box::new(search_layout::layout_search(&library, &external))),
            ..PageTold::default()
        },
        PageAsk::MergeLiked { liked, pending } => rows(merge_liked(&liked, &pending)),
        PageAsk::MergePlaylist {
            entries,
            pending,
            playlist_id: id,
        } => rows(merge_playlist(&entries, &pending, &id)),
    }
}
