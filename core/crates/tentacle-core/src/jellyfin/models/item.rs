//! Un TITRE de Jellyfin (`BaseItemDto`) — `MediaItem` de
//! `packages/shared/src/types/media.ts`, champ pour champ.
//!
//! Les noms sont ceux de l'API : ils traversent le réseau ET la porte (un
//! client reçoit un titre dans la forme qu'il recevait de Jellyfin), ils ne se
//! renomment pas. Deux champs sont propres à Tentacle (`RecentlyAddedCount`,
//! `LatestAdditions`) : posés par le serveur Tentacle ou par le cœur, jamais
//! par Jellyfin.

use std::collections::BTreeMap;

use super::lenient::jellyfin_model;
use super::media::{MediaSource, MediaStream};
use super::parts::{ChapterInfo, ExternalUrl, LatestAdditions, Person, RemoteTrailer, Studio, TrickplayManifest};
use super::user_data::UserItemData;

jellyfin_model! {
    pub struct MediaItem {
        always {
            "Id" => id: String,
            "Name" => name: String,
            /// « Movie », « Series », « Episode », « Season », « BoxSet »,
            /// « Audio », « MusicAlbum »… — Jellyfin en connaît d'autres.
            "Type" => r#type: String,
        }
        "OriginalTitle" => original_title: String,
        /// Le nom sous lequel Jellyfin le range (`Fields=SortName`) : « third man ».
        "SortName" => sort_name: String,
        /// Langue originale, ISO 639-1 (« ja ») — Jellyfin 12.0+.
        "OriginalLanguage" => original_language: String,
        "Overview" => overview: String,
        "Taglines" => taglines: Vec<String>,
        "Genres" => genres: Vec<String>,
        "ProductionYear" => production_year: i32,
        "PremiereDate" => premiere_date: String,
        /// Série terminée : sa dernière diffusion.
        "EndDate" => end_date: String,
        "DateCreated" => date_created: String,
        "CommunityRating" => community_rating: f64,
        "CriticRating" => critic_rating: f64,
        "OfficialRating" => official_rating: String,
        #[ts(type = "number")]
        "RunTimeTicks" => run_time_ticks: i64,
        "Container" => container: String,
        "MediaType" => media_type: String,

        // Images.
        "ImageTags" => image_tags: BTreeMap<String, String>,
        "BackdropImageTags" => backdrop_image_tags: Vec<String>,
        "ParentBackdropImageTags" => parent_backdrop_image_tags: Vec<String>,
        "ParentBackdropItemId" => parent_backdrop_item_id: String,
        /// Logo HÉRITÉ — celui de la série (ou de la saison) d'un épisode.
        "ParentLogoItemId" => parent_logo_item_id: String,
        "ParentLogoImageTag" => parent_logo_image_tag: String,
        "SeriesPrimaryImageTag" => series_primary_image_tag: String,
        "PrimaryImageAspectRatio" => primary_image_aspect_ratio: f64,

        // Parenté.
        "ParentId" => parent_id: String,
        "SeriesName" => series_name: String,
        "SeriesId" => series_id: String,
        "SeasonId" => season_id: String,
        "SeasonName" => season_name: String,
        "IndexNumber" => index_number: i32,
        "ParentIndexNumber" => parent_index_number: i32,
        "Status" => status: String,

        // Média.
        "MediaSources" => media_sources: Vec<MediaSource>,
        /// Les flux de la source par défaut, seuls (`Fields=MediaStreams`).
        "MediaStreams" => media_streams: Vec<MediaStream>,
        "UserData" => user_data: UserItemData,
        "Chapters" => chapters: Vec<ChapterInfo>,

        "Tags" => tags: Vec<String>,
        "ExternalUrls" => external_urls: Vec<ExternalUrl>,
        /// Bandes-annonces distantes (`Fields=RemoteTrailers`).
        "RemoteTrailers" => remote_trailers: Vec<RemoteTrailer>,
        /// Nombre d'extras locaux (`Fields=SpecialFeatureCount`).
        "SpecialFeatureCount" => special_feature_count: i32,
        /// Nombre de bandes-annonces LOCALES (`Fields=LocalTrailerCount`).
        "LocalTrailerCount" => local_trailer_count: i32,
        /// Le genre d'un extra local ; absent d'un titre ordinaire.
        "ExtraType" => extra_type: String,
        "ProviderIds" => provider_ids: BTreeMap<String, String>,
        "Trickplay" => trickplay: TrickplayManifest,

        // Dossier.
        "IsFolder" => is_folder: bool,
        "ChildCount" => child_count: i32,
        "RecursiveItemCount" => recursive_item_count: i32,
        "CollectionType" => collection_type: String,

        /// Propre à Tentacle : épisodes récemment ajoutés d'une série groupée.
        "RecentlyAddedCount" => recently_added_count: i32,
        /// Propre à Tentacle : ce qu'une carte regroupée apporte de neuf.
        "LatestAdditions" => latest_additions: LatestAdditions,

        "Studios" => studios: Vec<Studio>,
        "People" => people: Vec<Person>,
    }
}

impl MediaItem {
    /// La valeur d'un identifiant externe (`ProviderIds.Tmdb`…), si elle n'est pas vide.
    pub fn provider_id(&self, provider: &str) -> Option<&str> {
        self.provider_ids
            .as_ref()
            .and_then(|ids| ids.get(provider))
            .map(String::as_str)
            .filter(|id| !id.is_empty())
    }
}
