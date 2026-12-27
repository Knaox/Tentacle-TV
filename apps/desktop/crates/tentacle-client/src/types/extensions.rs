//! Domaine `extensions` : les contrats typés des extensions.

// ── D-46 : le nom propre d'une extension (règle pure, appelée telle quelle par les écrans).
pub use tentacle_core::extensions::names;
pub use tentacle_core::extensions::pages::marks::{MarkKind, MarkOutcome, TitleScore};
pub use tentacle_core::extensions::pages::nav::NavEntry;
pub use tentacle_core::extensions::pages::progress::{ProgressQuery, ProgressValues, progress_at};
pub use tentacle_core::extensions::pages::registry::ViewPage;
pub use tentacle_core::extensions::pages::request::ViewClientContext;
pub use tentacle_core::extensions::pages::slots::{NavBadge, SlotEntry};
pub use tentacle_core::extensions::pages::title::TitleTarget;
// Les codes d'une surveillance PERDUE (`viewLost`) : le volet s'y ré-abonne (L-13).
pub use tentacle_core::extensions::pages::watch::{EVICTED as VIEW_EVICTED, NOT_WATCHED as VIEW_NOT_WATCHED};
pub use tentacle_core::extensions::pages::{KeptPages, ViewsAnswer, ViewsIntent, WatchedView, state_text};
// Les jours d'un calendrier, les valeurs d'un champ, le mur : les règles que le volet applique PENDANT le dessin. Une app
// qui n'a que la porte les reçoit appliquées (`ViewClientContext::arranged`).
pub use tentacle_core::extensions::views::days as view_days;
pub use tentacle_core::extensions::views::document::MoreKind;
pub use tentacle_core::extensions::views::values as view_values;
pub use tentacle_core::extensions::views::wall as view_wall;
pub use tentacle_core::extensions::views::{
    ViewAction, ViewActionResult, ViewActionTone, ViewActionsStyle, ViewAfter, ViewAlign, ViewBadge, ViewBand,
    ViewCalendarEvent, ViewCalendarMode, ViewCell, ViewColumn, ViewConfirm, ViewDo, ViewDocument, ViewEmpty, ViewFact,
    ViewField, ViewFieldKind, ViewFilterSection, ViewFiltersLook, ViewGridItem, ViewGridLayout, ViewImage, ViewJourney,
    ViewJourneyStep, ViewListItem, ViewListLook, ViewLogo, ViewMethod, ViewMore, ViewMorePage, ViewNode, ViewOpen,
    ViewOpenTarget, ViewOption, ViewPresentation, ViewProgress, ViewRow, ViewSectionLook, ViewSelect, ViewSlide,
    ViewSlotPlace, ViewStat, ViewStep, ViewStepState, ViewTab, ViewTabsStyle, ViewTextStyle, ViewThumb, ViewTitleAct,
    ViewTone, ViewValue, ViewWidth,
};
pub use tentacle_core::extensions::{ExtensionsAnswer, ExtensionsEvent, ExtensionsIntent};

// ── La partie ACTIVE des contrats `titles` et `search` (une app sans couche HTTP à elle : le bureau).
pub use tentacle_core::extensions::remote::search::{ExternalFilmographyAsk, ExternalSearchAsk, ExternalSearchPass};
pub use tentacle_core::extensions::remote::titles::{SeasonSheet, TitlesGate};
pub use tentacle_core::extensions::remote::{RemoteAnswer, RemoteIntent};
pub use tentacle_core::extensions::search::{ExternalKind, SearchPerson, SearchProvider};
pub use tentacle_core::extensions::search_read::{ExternalSearchItem, ExternalSearchResult, LibraryTwin};
// Le modèle de la feuille des saisons (règle pure, appelée telle quelle par les écrans).
pub use tentacle_core::extensions::season_pick::{
    SeasonPick, SeasonPickLabel, SeasonPickMessage, SeasonPickRow, SeasonPickStatus, SeasonPickTone, season_pick,
};
pub use tentacle_core::extensions::text::{ExtBadge, ExtTone};
pub use tentacle_core::extensions::title_seasons::{TitleSeason, TitleSeasonsAnswer};
pub use tentacle_core::extensions::title_state::{
    TitlePageLink, TitleRequestMode, TitleRequestOffer, TitleRequestOutcome, TitleState,
};
pub use tentacle_core::extensions::titles::{TitleMediaType, title_key, title_media_type};
pub use tentacle_core::extensions::titles_mine::{MyTitle, MyTitleState};
