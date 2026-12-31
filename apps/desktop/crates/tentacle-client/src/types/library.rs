//! Domaine `library` : accueil, bibliothèques, cartes, fiche, recherche.

// ── parcourir : le surlignage des mots tapés (règle pure, appelée telle quelle par l'écran).
// ── à la demande : les titres gardés qui ne sont pas encore sur le serveur.
pub use tentacle_core::library::absent::door::{AbsentAnswer, AbsentIntent, AbsentMarks};
pub use tentacle_core::library::absent::face::AbsentFace;
pub use tentacle_core::library::absent::merge::{ListPresence, PresenceCounts};
pub use tentacle_core::library::account::door::{AccountAnswer, AccountIntent};
pub use tentacle_core::library::cards::door::{CardsAnswer, CardsIntent};
pub use tentacle_core::library::cards::meta::CardMeta;
pub use tentacle_core::library::catalog::door::{CatalogAnswer, CatalogIntent};
pub use tentacle_core::library::collection::door::{CollectionAnswer, CollectionIntent};
pub use tentacle_core::library::detail::door::{DetailAnswer, DetailIntent};
pub use tentacle_core::library::groups::door::{GroupsAnswer, GroupsIntent};
pub use tentacle_core::library::health::door::{HealthAnswer, HealthIntent};
pub use tentacle_core::library::health::outage::{JellyfinHealth, JellyfinHealthState, OutagePhase, OutageView};
pub use tentacle_core::library::home::door::{HomeAnswer, HomeIntent};
pub use tentacle_core::library::home::hero_door::{HeroAnswer, HeroIntent};
pub use tentacle_core::library::live::door::{LiveAnswer, LiveIntent};
pub use tentacle_core::library::live::session_door::{LiveSessionAnswer, LiveSessionIntent, LiveStatus};
pub use tentacle_core::library::search::door::{SearchAnswer, SearchIntent};
pub use tentacle_core::library::search::highlight as search_highlight;
pub use tentacle_core::library::search::search_labels;
/// Le repli d'une saisie (accents, casse, ponctuation) : `normalizeSearch`.
pub use tentacle_core::library::search::text as search_text;
pub use tentacle_core::library::{LibraryAnswer, LibraryEvent, LibraryIntent};
// ── fiche (session `fiche`) : le modèle de la fiche, ses rangées, la note personnelle, la recherche.
pub use tentacle_core::library::detail::bill::{BillMention, BillName, BillShape, bill};
pub use tentacle_core::library::detail::cast_credits::{CastCredit, CastCredits};
pub use tentacle_core::library::detail::door::SeriesWatchState;
pub use tentacle_core::library::detail::extra_labels::{ExtraKind, ExtraTitle, FicheExtra};
pub use tentacle_core::library::detail::fiche_door::{FicheAnswer, FicheIntent};
pub use tentacle_core::library::detail::license::{LicenseAttribution, LicenseCreator, LicenseInfo, ResolvedLicense};
pub use tentacle_core::library::detail::person::{Filmography, PersonTitle, PersonView};
pub use tentacle_core::library::detail::person_page::{
    CalendarDate, FilmographyFacets, PersonLife, PersonProfile, RoleCount,
};
pub use tentacle_core::library::detail::personal::{PersonalIdentity, RatingEntry, RatingMediaType};
pub use tentacle_core::library::detail::personal_door::{PersonalAnswer, PersonalIntent};
pub use tentacle_core::library::detail::saga::{SagaCue, SagaEntry as FicheSagaEntry, SagaView as FicheSagaView};
pub use tentacle_core::library::detail::view::{FichePerson, FicheUserData, FicheView};
pub use tentacle_core::library::detail::view_facts::FicheFacts;
pub use tentacle_core::library::detail::view_gallery::FicheImage;
pub use tentacle_core::library::detail::view_images::FicheCard;
pub use tentacle_core::library::detail::view_meta::{FicheChip, FicheLanguages, FicheMeta};
pub use tentacle_core::library::detail::view_rows::FicheRow;
pub use tentacle_core::library::detail::view_tech::{FicheTech, FicheTechAudio};
pub use tentacle_core::library::detail::watch_state::{SeriesPlayPill, SeriesPlayTarget};
pub use tentacle_core::library::search::direct::BrowseTarget;
pub use tentacle_core::library::search::omnibox::{OmniboxOption, OmniboxSection, OmniboxTarget, OmniboxView};
pub use tentacle_core::library::search::omnibox_lines::{OmniboxImage, OmniboxLine, OmniboxPalette, SearchPageLines};
pub use tentacle_core::library::search::query_door::{SearchQueryAnswer, SearchQueryIntent};
pub use tentacle_core::library::search::remote_titles::RemoteTitle;
pub use tentacle_core::library::search::search_labels::{SearchText, SearchTextParam};
// ── parcourir : les modèles de l'accueil, des grilles, des cartes, des listes, de la suppression, des nouveautés.
pub use tentacle_core::jellyfin::models::{LibraryView, MediaItem};
pub use tentacle_core::library::account::watchlist::{RemainingInfo, WatchStage, WatchlistRowFacts, WatchlistSummary};
pub use tentacle_core::library::cards::image_url::CardImageSizes;
pub use tentacle_core::library::cards::markers::{CARD_STATUS_ORDER, CardDeviceState, CardMarkers, CardStatusKind};
pub use tentacle_core::library::catalog::browse::{
    BrowseGesture as LibraryBrowseGesture, BrowseState as LibraryBrowseState,
};
pub use tentacle_core::library::catalog::browse_door::{
    BrowseAnswer as LibraryBrowseAnswer, BrowseIntent as LibraryBrowseIntent,
};
pub use tentacle_core::library::catalog::query::CatalogFilters;
pub use tentacle_core::library::collection::favorites::{FavoritesGroupLabel, FavoritesGroupMode};
pub use tentacle_core::library::collection::filter::CollectionGenre;
pub use tentacle_core::library::collection::tiles::FavoritesTiles;
pub use tentacle_core::library::deletion::door::{
    DeletionAnswer, DeletionIntent, DeletionRightsView, Scope as DeletionScope,
};
pub use tentacle_core::library::deletion::index::{DeletableEntry, DeletableIndex};
pub use tentacle_core::library::deletion::run::Summary as DeletionSummary;
pub use tentacle_core::library::deletion::selection::{
    Gesture as DeletionGesture, Preview as DeletionPreview, Selection as DeletionSelection,
};
pub use tentacle_core::library::home::prefs::{HomeLayout, HomeLayoutInput, HomeLayoutView};
pub use tentacle_core::library::home::scene as home_scene;
pub use tentacle_core::library::nav_bar::{NavBarAnswer, NavBarIntent, NavBarLibrary, NavBarList, NavBarView};
pub use tentacle_core::library::remote::account::{UserDataToggle, UserList};
pub use tentacle_core::library::remote::browse_cards::CardPage;
pub use tentacle_core::library::remote::card_model::{CardModel, CardResumeFrame};
pub use tentacle_core::library::remote::cards_door::{CardsAnswerRemote, CardsIntentRemote, HomeRowKind};
pub use tentacle_core::library::remote::data_door::{RemoteDataAnswer, RemoteDataIntent, UserDataWritten};
pub use tentacle_core::library::remote::door::{RemoteHomeAnswer, RemoteHomeIntent};
pub use tentacle_core::library::remote::hero_slides::HeroSlide;
pub use tentacle_core::library::remote::hero_text::{HeroLabel, HeroPlay, HeroText};
pub use tentacle_core::library::remote::home_page::{
    HomePageModel, HomePageState, HomeRowModel, HomeRowShape, HomeRowSource,
};
pub use tentacle_core::library::remote::home_parts::HomeRowsModel;
pub use tentacle_core::library::remote::libraries::{LibraryEntry, LibraryFacet};
pub use tentacle_core::library::remote::platform_filter::PlatformOption;
pub use tentacle_core::library::remote::user_list_groups::UserListGroup;
pub use tentacle_core::library::remote::user_list_view::UserListPage;
pub use tentacle_core::library::whats_new::door::{WhatsNewAnswer, WhatsNewDecision, WhatsNewIntent};
pub use tentacle_core::library::whats_new::media::{
    SceneMedia as WhatsNewSceneMedia, ScenePoster as WhatsNewScenePoster,
};
pub use tentacle_core::library::whats_new::model::{
    Kind as WhatsNewKind, SelectedFeature as WhatsNewFeature, Selection as WhatsNewSelection,
};
// ── parcourir : le survol des cartes (plateau), tel que le moteur le rend.
pub use tentacle_core::library::cards::overlay::{
    CardOpen, CardOverlay, CardOverlayInput, CardOverlaySurface, CardOverlayVariant, CardTrayExtra,
};
pub use tentacle_core::library::cards::{CardOverlayAsk, CardOverlayView};
// Le survol d'une carte HORS bibliothèque (`externalCardOverlay`), tel que le moteur le rend.
pub use tentacle_core::library::cards::external::{
    CardRequestOffer, ExternalCardOverlay, ExternalCardOverlayInput, ExternalCardVariant,
};
pub use tentacle_core::library::cards::{ExternalCardAsk, ExternalCardView};
// La rangée TENUE : rien ne bouge sous le curseur (`heldRowView`).
pub use tentacle_core::library::cards::held_row::{
    HeldEntry as HeldRowEntry, HeldSource as HeldRowSource, held_row_view,
};
pub use tentacle_core::library::detail::watch_state::WatchStatus;
// La bannière qui tourne : sa règle et ses temps sont ceux du moteur (H-10).
pub use tentacle_core::library::home::billboard::{
    BILLBOARD_CROSSFADE_MS, BILLBOARD_ENTRY_FADE_MS, BILLBOARD_IDLE_MS, BILLBOARD_ROTATE_MS, BillboardActivity,
    BillboardPlacement, billboard_activity, billboard_idle,
};
// ── LE MUR (tri par couleur, « Au hasard », la série en cours, la soirée) : le module entier. Ses règles PURES se lisent
// pendant le dessin (l'ordre d'une grille, la couleur d'un trait), comme celles de l'apparence.
pub use tentacle_core::library::search::found::{PersonFound, SearchFound as EngineSearchFound};
pub use tentacle_core::library::wall;
pub use tentacle_core::library::wall::door::{WallAnswer, WallIntent};
