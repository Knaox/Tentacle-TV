//! La face d'Octave à la PORTE : ses intentions, ses réponses, ses évènements.
//! Aucune règle ici — chaque intention appelle la règle portée de son module.
//!
//! ⚠️ Pour l'instant SANS ÉTAT : la file entre avec le geste et ressort, avec
//! les compteurs d'`uid` et les états de lisibilité appris (`QueueEnv`). Le
//! jour où le contexte du cœur garde l'état d'Octave, les mêmes règles
//! serviront des intentions sans file en entrée. Les réglages de l'appareil,
//! eux, se lisent déjà par le stockage de l'hôte.

mod account;
mod device_settings;
mod events;
mod extension;
mod kept;
mod library;
mod lists;
mod live;
mod mode;
mod offline;
mod offline_collection;
mod offline_keep;
mod offline_live;
pub(in crate::octave) mod offline_pages;
pub(crate) mod offline_removal;
mod offline_sync;
mod offline_sync_auto;
mod offline_sync_read;
mod player;
mod queue;
pub mod screen;
mod sharing;

use serde::{Deserialize, Serialize};
use serde_json::Value;
use ts_rs::TS;

use crate::context::CoreContext;
use crate::door::Refusal;

pub use account::{DeclaredAsk, DeclaredTold, MusicRightsTold, TrackKeyTold};
pub use device_settings::{DeviceSettingsAsk, DeviceSettingsKeys, DeviceSettingsTold};
pub use events::{FavoriteChange, OctaveEvent};
pub(in crate::octave) use extension::extension as extension_answer;
pub(crate) use extension::music_event;
pub use extension::{ExtensionCall, MusicEventTold};
pub use kept::{KeptAsk, KeptTold};
pub use library::{SearchHistoryAsk, SearchHistoryTold, ShelvesAsk, ShelvesTold};
pub use lists::{
    ListCustomOrderAsk, ListCustomOrderTold, ListPrefsAsk, ListPrefsTold, ListSortAsk, ListSortTold, OrderMergeAsk,
    OrderQueueAsk, OrderQueueOp, OrderQueueTold, OrderReplayAsk, OrderReplayTold,
};
pub use live::{LivePlayabilityAsk, LivePlayabilityTold, LiveQueue, LiveRestored, LiveSaveAsk, LiveStep};
pub(crate) use live::{live_restore, live_save};
pub use mode::{ModeLaunchAsk, ModeLaunchTold, ModePageAsk, ModePageTold, ModePathAsk, ModePathTold, ModeStayTold};
pub use offline::{
    OfflineKeptAsk, OfflineKeptCollection, OfflineKeptTold, OfflineOrderAsk, OfflinePlayableAsk, OfflinePlayableTold,
    OfflineReady, OfflineSourceAsk, OfflineSourceTold, OfflineSurfaceAsk, OfflineSurfaceTold, OfflineSwitchTold,
    OfflineSyncAsk,
};
pub use offline_collection::{OfflineCollectionAsk, OfflineCollectionTold};
pub use offline_keep::{
    KeepCollection, KeepExternalRoute, OfflineDeviceAsk, OfflineDeviceTold, OfflineKeepAsk, OfflineKeepItemsAsk,
    OfflineKeepItemsTold, OfflineKeepTold,
};
pub use offline_live::{OfflineLiveAsk, OfflineLiveTold};
pub use offline_sync::{OfflineSyncRunAsk, OfflineSyncRunTold};
pub use offline_sync_auto::OfflineSyncAutoAsk;
pub(crate) use offline_sync_auto::signal_playlist;
pub use player::{PlayerAction, PlayerTold};
#[cfg(test)]
pub(crate) use queue::queue_view;
pub use queue::{
    PlayabilityAsked, PlayabilityTold, QueueApplied, QueueAsk, QueueCounters, QueueCreate, QueueEnv, QueueLearned,
    QueueView, ResumeRevive, ResumeRevived, ResumeSave,
};
pub use sharing::PlaylistSharingTold;
pub(in crate::octave) use sharing::{feature, playlist_sharing, sharing_known};

pub use super::continuation::page_run::{PageSuggestionsAsk, PageSuggestionsTold};

use super::arrival::{Arrival, ArrivalAsk, arrival};
use super::continuation::page_run::page_suggestions;
use super::entity::{self, EntityAsk, EntityKind, EntityView};
use super::gestures::add::{PlaylistAddAsk, PlaylistAddTold, PlaylistCreateTold};
use super::gestures::chooser::PlaylistChooser;
use super::gestures::manage::PlaylistCopyTold;
use super::gestures::shelf::{CollectionMenu, ShelfPlace, ShelfSubject};
use super::gestures::{self, GestureTold, TrackGestures};
use super::listening::MusicMoment;
use super::lists::list_move::{ListMoveAsk, ListMoveTold, list_move};
use super::lists::list_sort::list_alias;
use super::lists::list_view::{ListViewAsk, ListViewTold, list_view};
use super::lists::page::{self as list, ListPage, ListShown};
use super::lists::{outbox_driver, playlist_removal};
use super::mode::now::ModeNow;
use super::mode::stay::OctaveModeFacts;
use super::net::{self, MusicCall};
use super::offline::rules::OfflineSwitchInputs;
use super::offline::sync_plan::SyncActions;
use super::pages::views::home::{HomeView, home_view};
use super::pages::views::library::{LibraryAsk, LibraryView, library_view};
use super::pages::views::shelves::shelf_move;
use super::pages::{PageAsk, PageTold};
use super::player::EngineEvent;
use super::queue::QueueGesture;
use super::releases::library::{ImportAlbums, import_albums};
use super::releases::{self, ReleaseAct, ReleaseRule, ReleaseRuled, ReleasesTold};
use super::resume::SavedPlayback;
use super::rows;
use super::search::{self, SearchAsk, SearchHomeView, SearchView, SuggestTold};
use super::search_history::MusicSearchHistoryForget;
use super::selection::RemovalPlan;
use super::track::TrackRef;

/// Ce qu'un client demande à ce domaine. Les charges sont en boîte : une
/// intention d'Octave porte une file, les autres domaines quelques mots.
#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(tag = "type", rename_all = "camelCase")]
#[ts(export)]
pub enum OctaveIntent {
    /// Une file née d'une liste (`createQueue`).
    QueueCreate(Box<QueueCreate>),
    /// Un geste sur la file : la file d'après, ou `null` si elle ne change pas.
    QueueApply(Box<QueueAsk>),
    /// Ce que l'écran lit d'une file : le courant, le suivant, les deux files.
    QueueView(Box<QueueAsk>),
    /// La lisibilité d'un titre, et ce que l'avis d'un titre illisible propose.
    TrackPlayability(Box<PlayabilityAsked>),
    /// Ce que l'appareil garde du lecteur en fermant.
    ResumeSave(Box<ResumeSave>),
    /// La session refaite d'après ce qui a été gardé.
    ResumeRevive(Box<ResumeRevive>),
    /// Un ordre changé sans réseau, fusionné avec celui du serveur.
    OrderMerge(Box<OrderMergeAsk>),
    /// La file d'envoi des ordres : la relire, y poser un geste, le solder.
    OrderQueue(Box<OrderQueueAsk>),
    /// Ce qu'une écriture en attente doit envoyer, d'après le serveur maintenant.
    OrderReplay(Box<OrderReplayAsk>),
    /// Un ordre changé ici (`{ kind: "listPrefs" | "playlistOrder" | "shelfOrder", … }`) : gardé sur l'appareil, puis envoyé ;
    /// sans réseau, il attend. `octave.orderSent` dit quand il est parti.
    OrderSend {
        #[ts(type = "Record<string, unknown>")]
        write: Value,
    },
    /// Ce qui attend part, fusionné : au démarrage, et au changement de séance. Le retour du réseau, le moteur le voit seul.
    OrderFlush,
    /// Les écritures en attente de la séance : l'écran les montre par-dessus ce que dit le serveur.
    OrderPending,
    /// Retirer des titres d'une playlist → ce qui est VRAIMENT parti, à rendre tel quel à `playlistRestore`. `keys` : les
    /// rangées (`rowKey`) ; `by_track` : des titres, avec toutes leurs occurrences.
    #[serde(rename_all = "camelCase")]
    PlaylistRemove {
        playlist_id: String,
        keys: Vec<String>,
        #[serde(default)]
        by_track: bool,
    },
    /// « Annuler » : chaque titre retiré revient à sa place. `false` : tout n'est pas revenu.
    #[serde(rename_all = "camelCase")]
    PlaylistRestore { playlist_id: String, removed: RemovalPlan },
    /// Une liste de titres telle que sa page la montre (`lists/page`) : « liked », ou `playlist:<id>`.
    ListPage { key: String },
    /// La même, cherchée ou filtrée : les clés des rangées à montrer.
    ListShown {
        key: String,
        #[serde(default)]
        query: String,
        #[serde(default)]
        #[ts(optional)]
        filter: Option<String>,
    },
    /// Un tri choisi ; sans `direction`, son sens d'office. Rend la page rangée, avant que le serveur l'ait su.
    ListSortBy {
        key: String,
        sort: String,
        #[serde(default)]
        #[ts(optional)]
        direction: Option<String>,
    },
    /// Un glisser : la rangée à cette place, parmi les titres de la liste (jamais les suggestions). Rend la page rangée.
    #[serde(rename_all = "camelCase")]
    ListMoveRow { key: String, row_key: String, to: usize },
    /// Ce que ce compte peut faire d'un titre hors bibliothèque (`gestures`).
    TrackGestures,
    /// Le cœur d'un titre, d'où qu'il vienne : vu partout aussitôt, défait par un refus.
    TrackLike {
        #[ts(type = "Record<string, unknown>")]
        track: TrackRef,
        liked: bool,
    },
    /// Ajouter des titres à une playlist ; des doublons : la réponse les compte, et le geste repart avec le choix.
    PlaylistAdd(Box<PlaylistAddAsk>),
    /// Une playlist neuve, ces titres dedans (aucun : vide).
    PlaylistCreate {
        name: String,
        #[serde(default)]
        #[ts(type = "Array<Record<string, unknown>>")]
        tracks: Vec<TrackRef>,
    },
    /// Où ajouter : les playlists favorites, puis les autres.
    PlaylistChooser,
    /// La supprimer, et abandonner ce qu'elle attend ; rend combien d'ajouts s'abandonnent.
    #[serde(rename_all = "camelCase")]
    PlaylistDelete { playlist_id: String },
    /// Une copie de cette playlist, sous ce nom.
    #[serde(rename_all = "camelCase")]
    PlaylistCopy { playlist_id: String, name: String },
    /// Le favori d'un album, d'un artiste, d'une playlist, d'où qu'il vienne.
    ShelfToggle { subject: Box<ShelfSubject>, favorite: bool },
    /// Le menu d'un album, d'un artiste, d'une playlist, et l'état de son favori.
    CollectionMenu {
        subject: Box<ShelfSubject>,
        #[serde(default)]
        place: ShelfPlace,
    },
    /// La préférence d'ordre d'une liste : sa clé, son défaut, sa validation.
    ListPrefs(Box<ListPrefsAsk>),
    /// L'ordre personnalisé d'une liste, appliqué à son ordre naturel.
    ListCustomOrder(Box<ListCustomOrderAsk>),
    /// Le tri d'une liste selon sa préférence (titre, artiste, album, année, durée, ajout, écoutes…).
    ListSort(Box<ListSortAsk>),
    /// Ce que MONTRE une liste : triée, filtrée, cherchée ; ses filtres, ses tris, le glisser permis ou non.
    ListView(Box<ListViewAsk>),
    /// Un glisser dans une liste : la préférence à garder, sa base, le nouvel ordre de la playlist Jellyfin.
    ListMove(Box<ListMoveAsk>),
    /// L'identité d'un titre pour l'ordre personnalisé : son MBID d'enregistrement, sinon « titre | artiste » replié.
    ListAlias {
        #[serde(default)]
        recording: Option<String>,
        title: String,
        artist: String,
    },
    /// Les droits du compte face à l'extension de musique (réponse de `rights`).
    MusicRights {
        #[ts(type = "unknown")]
        raw: Value,
    },
    /// Une clé de titre (`jf:…`, `ext:…`) ou un MBID, lus.
    TrackKey {
        #[ts(type = "unknown")]
        value: Value,
    },
    /// L'écoute à déclarer aux sessions en cours, et s'il faut la redire.
    DeclaredPlayback(Box<DeclaredAsk>),
    /// Dans quel mode l'application s'ouvre, et où elle arrive.
    ModeLaunch(Box<ModeLaunchAsk>),
    /// Un écran d'Octave ouvert : y rester, attendre, ou rendre la main — une panne n'est jamais une absence.
    ModeStay(OctaveModeFacts),
    /// La page gardée en quittant.
    ModePage(Box<ModePageAsk>),
    /// Des pochettes à afficher par un hôte qui ne joint aucun en-tête (le bureau) : leurs adresses
    /// absolues, le jeton seulement vers la session (`player/artwork_sources.rs`).
    ArtworkSources { urls: Vec<String> },
    /// Les adresses d'Octave et ses onglets.
    ModePath(Box<ModePathAsk>),
    /// Octave est-il là pour ce compte, maintenant ? `octave.modeChanged` dit la suite. `entered` : une page d'Octave le
    /// demande, la photographie du prochain lancement se tient à jour.
    ModeNow {
        #[serde(default)]
        entered: bool,
    },
    /// Ce qu'Octave offre à cet instant : en ligne tout, hors ligne la copie de ce qui est gardé.
    ModeScope,
    /// La sélection multiple de titres (Cmd-clic, Maj-clic, « Sélectionner », barre de gestes).
    Selection(Box<crate::octave::selection::SelectionAsk>),
    /// Les réglages de l'appareil et leurs clés.
    DeviceSettings(Box<DeviceSettingsAsk>),
    /// Ce que l'interface montre de la musique gardée ; un titre peut-il l'être, et sa marque.
    OfflineSurface(Box<OfflineSurfaceAsk>),
    /// Passer hors ligne, en revenir, ou réessayer.
    OfflineSwitch(Box<OfflineSwitchInputs>),
    /// Où en est la musique gardée : place, transferts, attente du serveur, une collection.
    OfflineKept(Box<OfflineKeptAsk>),
    /// Ce qui s'écoute sans réseau : la file à lancer.
    OfflinePlayable(Box<OfflinePlayableAsk>),
    /// L'ordre des collections de « Sur cet appareil ».
    OfflineOrder(Box<OfflineOrderAsk>),
    /// La tenue à jour des playlists gardées : les gestes à faire.
    OfflineSync(Box<OfflineSyncAsk>),
    /// D'où tirer un titre gardé.
    OfflineSource(Box<OfflineSourceAsk>),
    /// L'historique de la recherche : du compte, et de l'appareil.
    SearchHistory(Box<SearchHistoryAsk>),
    /// Les rubriques de la bibliothèque : favoris en tête, ordre personnel, place d'un ajout.
    Shelves(Box<ShelvesAsk>),
    /// La file EN COURS, gardée par le cœur : son instantané entier.
    LiveQueue,
    /// Un geste sur la file en cours ; la réponse dit ce qui a changé, sans renvoyer la file.
    LiveGesture { gesture: Box<QueueGesture> },
    /// « Arrêter » : la file se vide, aléatoire et répétition restent.
    LiveClear,
    /// Au lancement : la répétition et l'aléatoire retenus par l'appareil, posés sur la file vide (M-17).
    PlayModesRestore,
    /// La rubrique « Suggestions pour la suite » de la page d'une playlist (S1205) : ses titres, celui qui joue.
    PageSuggestions(Box<PageSuggestionsAsk>),
    /// Des états de lisibilité appris, et les titres gardés sur l'appareil.
    LivePlayability(Box<LivePlayabilityAsk>),
    /// Ce que l'appareil garde de la file en cours, pour la reprendre.
    LiveSave(Box<LiveSaveAsk>),
    /// La session gardée redevient la file en cours, en pause.
    LiveRestore {
        #[ts(type = "unknown")]
        saved: Value,
    },
    /// Un geste du LECTEUR : lancer une liste, lecture, pause, suivant, position, volume, file…
    /// Les ordres au moteur partent en évènements `octave.engine`.
    Player(Box<PlayerAction>),
    /// Ce que le moteur audio de l'hôte rapporte au lecteur.
    PlayerEngine { event: Box<EngineEvent> },
    /// Le même rapport, sans rien en retour : pour un moteur audio qui le dit plusieurs fois par seconde.
    PlayerNews { event: Box<EngineEvent> },
    /// L'état du lecteur : instantané, position, vue de la file.
    PlayerState,
    /// Le mini-lecteur et « À l'écoute », en une vue courte.
    ListeningView,
    /// La file à venir, en rangées prêtes à dessiner : sa file d'attente, la suite, les suggestions.
    QueueRows,
    /// Quelque chose arrive dans l'app (une vidéo part, on quitte Octave, un code est passé) : la musique fait ce que
    /// dit la règle (`octave/listening`). Rend l'état du lecteur après.
    MusicMoment { moment: MusicMoment },
    /// « Reprendre » du widget : l'écoute en pause repart, sinon la dernière de ce compte revient. Faux : plus rien à reprendre.
    ResumeLast,
    /// Les playlists du compte vont au widget (`octave.widget`) : Octave est ouvert, ou leur liste a changé.
    WidgetPlaylists,
    /// La musique elle-même : bibliothèque, playlists, favoris, source d'un titre, rapport
    /// d'écoute — par le serveur Tentacle, ou par Jellyfin en direct (`call` dit quoi).
    Music(Box<MusicCall>),
    /// Une liste de la bibliothèque, ses RANGÉES PRÊTES à dessiner (`octave/rows`) : la forme du contrat, et sur chacune sa
    /// lisibilité, sa pochette. Ce qu'une page demande ; hors ligne, un refus.
    MusicRows(Box<MusicCall>),
    /// Une liste de l'extension de musique, ses rangées prêtes : en plus, ce que la bibliothèque a déjà y est reconnu.
    ExtensionRows(Box<ExtensionCall>),
    /// Ce qui se joint à l'adresse d'une pochette du serveur de la session (`artwork.ours`).
    ArtworkAccess,
    /// Une liste s'affiche : les clés de ses rangées dont on ne sait pas encore si elles se lisent (vingt au plus servent).
    /// L'extension est sondée ; ce qui s'apprend arrive par `octave.playabilityLearned`, et la file le sait.
    ProbePlayability { keys: Vec<String> },
    /// Les attentes de cette liste (« liked », ou une playlist) que la bibliothèque a déjà.
    WaitingOwned { list: String },
    /// L'extension qui rend la musique hors bibliothèque : qui elle est, ses gestes (cœur,
    /// playlist), sa liste d'attente, ses vues, sa radio (`call` dit quoi).
    Extension(Box<ExtensionCall>),
    /// Un évènement `music:*` du canal des comptes : un titre résolu bascule dans la file et
    /// dans le moteur, une extension qui change se relit.
    MusicEvent {
        #[ts(type = "Record<string, unknown>")]
        event: Value,
    },
    /// Une règle d'une PAGE d'Octave (mot d'accueil, menu d'une collection, transition douce).
    Page(Box<PageAsk>),
    /// Le lot qu'un « Garder hors ligne » mettrait en file, d'après les réponses du plan (règle pure).
    OfflineKeepItems(Box<OfflineKeepItemsAsk>),
    /// « Garder hors ligne » : le plan du serveur, le lot, la mise en file au nom du compte de l'appareil.
    OfflineKeep(Box<OfflineKeepAsk>),
    /// « Sur cet appareil » : les titres et collections gardés, et la place qu'ils prennent.
    OfflineDevice(Box<OfflineDeviceAsk>),
    /// La portée de la musique gardée, lue par le cœur, et ce que le compte de l'appareil garde.
    OfflineLive(Box<OfflineLiveAsk>),
    /// Le bouton « Garder » d'un album ou d'une playlist : où il en est, ce qui manque, la place.
    OfflineCollection(Box<OfflineCollectionAsk>),
    /// Le partage d'une playlist se propose-t-il : son lien public, ses membres.
    PlaylistSharing,
    /// Un passage de la tenue à jour de la musique gardée : relire, décider, appliquer.
    OfflineSyncRun(Box<OfflineSyncRunAsk>),
    /// La tenue à jour tenue par le moteur : allumée (relevé complet), coupée, sa portée.
    OfflineSyncAuto(Box<OfflineSyncAutoAsk>),
    /// Un geste de l'appareil a changé cette playlist : elle se relit après la rafale. `removed` : les titres qu'il en a fait
    /// partir (leurs clés), quand ce n'est pas `playlistRemove` qui l'a fait.
    #[serde(rename_all = "camelCase")]
    OfflineSyncSignal {
        playlist_id: String,
        #[serde(default)]
        #[ts(optional)]
        removed: Option<Vec<String>>,
    },
    /// La musique gardée d'un téléphone, par petits morceaux : ses marques, sa page, sa file, ses gestes (`what` dit quoi).
    Kept(Box<KeptAsk>),
    /// L'import d'une playlist d'un autre service : ce qui est collé, le départ, le suivi.
    Import(Box<super::import::door::ImportAsk>),
    /// Un partage du système, ou le lien d'une page de partage : ce qu'il faut en ouvrir.
    Arrival(ArrivalAsk),
    /// L'accueil d'Octave, prêt à poser.
    HomeView,
    /// Un rayon de la bibliothèque (playlists, albums, artistes), page après page : les favoris en tête, puis le reste.
    LibraryView(Box<LibraryAsk>),
    /// Ranger un élément dans sa section (« albums », « artists », « playlists ») ; `to: 0` : « Mettre en haut ».
    ShelfMove {
        section: String,
        key: String,
        #[ts(type = "number")]
        to: i64,
    },
    /// Importer une sortie : ce qui s'offre, et où en est l'import en cours. `octave.releasesChanged` dit ses pas.
    Releases,
    /// Un geste sur cet import : un lien, des fichiers, un album dans une playlist, reprendre, annuler, vider.
    ReleaseAct(Box<ReleaseAct>),
    /// Une règle sans réseau : trier un choix de fichiers, reconnaître un lien.
    ReleaseRule(Box<ReleaseRule>),
    /// « Vos imports » : les albums importés par ce compte.
    ReleaseShelf,
    /// Les albums à verser dans une playlist : les derniers arrivés, ou ceux que nomme `q`.
    ImportAlbums { q: String },
    /// Les bornes de la transition douce, son défaut et sa clé de stockage.
    CrossfadeLimits,
    /// Des suggestions posées à leur place dans une playlist affichée.
    PlaceSuggestions(Box<screen::PlaceSuggestionsAsk>),
    /// La page d'un album, d'un artiste, d'une playlist ou d'une ambiance d'ailleurs, d'un mix de l'accueil : composée ici,
    /// prête à dessiner. `null` : introuvable.
    EntityView(Box<EntityAsk>),
    /// Cette page est à l'écran : elle rejoint les pages consultées de l'appareil. `item` : celui de la vue.
    EntityVisited {
        kind: EntityKind,
        #[ts(type = "Record<string, unknown>")]
        item: Value,
    },
    /// Le défilement s'est arrêté sur ces albums : l'extension les prépare. Rend les pages à demander d'avance, s'il y en a.
    AlbumsShown {
        #[ts(type = "Array<Record<string, unknown>>")]
        albums: Vec<Value>,
    },
    /// Une recherche validée, telle qu'elle se montre maintenant ; ses suites arrivent par `octave.searchChanged`.
    SearchView(Box<SearchAsk>),
    /// Les pochettes d'une section (`octave.searchArtwork`) sont prêtes.
    SearchArtReady { run: u32, section: String },
    /// Ce que propose la frappe ; la suite arrive par `octave.searchSuggested`.
    SearchSuggest { draft: String },
    /// La recherche avant d'avoir cherché. `arrival` : un nombre par ouverture, ce qu'elle montre ne bouge pas sous les yeux.
    SearchHome { arrival: u32 },
    /// Une recherche validée passe en tête de l'historique.
    SearchRemember { text: String },
    /// Oublier une recherche, un titre, ou tout.
    SearchForget { what: MusicSearchHistoryForget },
}

/// Ce que ce domaine répond — une variante par intention, du MÊME `type`.
#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(tag = "type", content = "data", rename_all = "camelCase")]
#[ts(export)]
pub enum OctaveAnswer {
    QueueCreate(QueueApplied),
    QueueApply(QueueApplied),
    QueueView(QueueView),
    TrackPlayability(PlayabilityTold),
    ResumeSave(Option<SavedPlayback>),
    ResumeRevive(ResumeRevived),
    OrderMerge(Vec<String>),
    OrderQueue(OrderQueueTold),
    OrderReplay(OrderReplayTold),
    OrderSend,
    OrderFlush,
    OrderPending(#[ts(type = "Array<Record<string, unknown>>")] Vec<Value>),
    PlaylistRemove(RemovalPlan),
    PlaylistRestore(bool),
    ListPage(Box<ListPage>),
    ListShown(ListShown),
    ListSortBy(Box<ListPage>),
    ListMoveRow(Box<ListPage>),
    TrackGestures(TrackGestures),
    TrackLike(GestureTold),
    PlaylistAdd(PlaylistAddTold),
    PlaylistCreate(PlaylistCreateTold),
    PlaylistChooser(PlaylistChooser),
    PlaylistDelete(usize),
    PlaylistCopy(PlaylistCopyTold),
    ShelfToggle(bool),
    CollectionMenu(CollectionMenu),
    ListPrefs(ListPrefsTold),
    ListCustomOrder(ListCustomOrderTold),
    ListSort(ListSortTold),
    ListView(ListViewTold),
    ListMove(ListMoveTold),
    ListAlias(Option<String>),
    MusicRights(MusicRightsTold),
    TrackKey(TrackKeyTold),
    Selection(crate::octave::selection::SelectionTold),
    DeclaredPlayback(DeclaredTold),
    ModeLaunch(ModeLaunchTold),
    ModeStay(ModeStayTold),
    ModePage(ModePageTold),
    ModePath(ModePathTold),
    ModeNow(ModeNow),
    ModeScope(super::mode::scope::ModeScopeTold),
    DeviceSettings(DeviceSettingsTold),
    OfflineSurface(OfflineSurfaceTold),
    OfflineSwitch(OfflineSwitchTold),
    OfflineKept(OfflineKeptTold),
    OfflinePlayable(OfflinePlayableTold),
    OfflineOrder(#[ts(type = "Array<number>")] Vec<usize>),
    OfflineSync(SyncActions),
    OfflineSource(OfflineSourceTold),
    SearchHistory(SearchHistoryTold),
    Shelves(ShelvesTold),
    LiveQueue(LiveQueue),
    LiveGesture(LiveStep),
    LiveClear(LiveStep),
    /// Vrai : des modes retenus ont été repris.
    PlayModesRestore(bool),
    PageSuggestions(PageSuggestionsTold),
    LivePlayability(LivePlayabilityTold),
    LiveSave(Option<SavedPlayback>),
    LiveRestore(LiveRestored),
    Player(Box<PlayerTold>),
    PlayerEngine(Box<PlayerTold>),
    PlayerNews,
    PlayerState(Box<PlayerTold>),
    ListeningView(Box<super::listening::ListeningView>),
    QueueRows(super::listening::QueueRows),
    MusicMoment(Box<PlayerTold>),
    ResumeLast(bool),
    WidgetPlaylists,
    /// La réponse a la forme du contrat de musique (`MusicStatus`, `MusicAlbumPage`,
    /// `MusicPlaylistDetail`… de `@tentacle-tv/shared/music`), selon l'appel.
    Music(#[ts(type = "unknown")] Value),
    MusicRows(#[ts(type = "unknown")] Value),
    ExtensionRows(#[ts(type = "unknown")] Value),
    ArtworkAccess(super::rows::cover::ArtworkAccess),
    ProbePlayability,
    WaitingOwned(Vec<super::rows::waiting::WaitingOwned>),
    /// La forme du contrat des extensions (`ExternalActionOutcome`, `PendingMusicResponse`…), selon l'appel.
    Extension(#[ts(type = "unknown")] Value),
    MusicEvent(MusicEventTold),
    Page(PageTold),
    OfflineKeepItems(OfflineKeepItemsTold),
    OfflineKeep(OfflineKeepTold),
    OfflineDevice(Box<OfflineDeviceTold>),
    OfflineLive(Box<OfflineLiveTold>),
    OfflineCollection(OfflineCollectionTold),
    PlaylistSharing(PlaylistSharingTold),
    OfflineSyncRun(OfflineSyncRunTold),
    OfflineSyncAuto(bool),
    OfflineSyncSignal(bool),
    Kept(Box<KeptTold>),
    Import(Box<super::import::door::ImportTold>),
    Arrival(Arrival),
    ArtworkSources(Vec<String>),
    HomeView(Box<HomeView>),
    LibraryView(Box<LibraryView>),
    ShelfMove,
    Releases(Box<ReleasesTold>),
    /// Faux : un import travaille déjà, ou il n'y a rien à reprendre.
    ReleaseAct(bool),
    ReleaseRule(Box<ReleaseRuled>),
    ReleaseShelf(#[ts(type = "Array<Record<string, unknown>>")] Vec<Value>),
    ImportAlbums(ImportAlbums),
    CrossfadeLimits(screen::CrossfadeLimits),
    PlaceSuggestions(screen::PlacedSuggestions),
    EntityView(Option<Box<EntityView>>),
    EntityVisited,
    AlbumsShown(Vec<String>),
    SearchView(Box<SearchView>),
    SearchArtReady,
    SearchSuggest(SuggestTold),
    SearchHome(Box<SearchHomeView>),
    SearchRemember,
    SearchForget,
}

pub async fn handle(context: &CoreContext, intent: OctaveIntent) -> Result<OctaveAnswer, Refusal> {
    Ok(match intent {
        OctaveIntent::QueueCreate(ask) => OctaveAnswer::QueueCreate(queue::create(*ask, &context.random)),
        OctaveIntent::QueueApply(ask) => OctaveAnswer::QueueApply(queue::apply(*ask, &context.random)?),
        OctaveIntent::QueueView(ask) => OctaveAnswer::QueueView(queue::view(*ask)),
        OctaveIntent::TrackPlayability(ask) => OctaveAnswer::TrackPlayability(queue::playability(*ask)),
        OctaveIntent::ResumeSave(ask) => OctaveAnswer::ResumeSave(queue::save(&ask)),
        OctaveIntent::ResumeRevive(ask) => OctaveAnswer::ResumeRevive(queue::revive(*ask)),
        OctaveIntent::OrderMerge(ask) => OctaveAnswer::OrderMerge(lists::order_merge(&ask)),
        OctaveIntent::OrderQueue(ask) => OctaveAnswer::OrderQueue(lists::order_queue(*ask)),
        OctaveIntent::OrderReplay(ask) => OctaveAnswer::OrderReplay(lists::order_replay(&ask)),
        OctaveIntent::OrderSend { write } => {
            outbox_driver::send(context, &write).await?;
            OctaveAnswer::OrderSend
        }
        OctaveIntent::OrderFlush => {
            outbox_driver::flush(context).await;
            // Les ordres d'ici partis, ceux du compte : les playlists gardées s'ouvriront dedans, sans réseau.
            offline_pages::refresh(context);
            OctaveAnswer::OrderFlush
        }
        OctaveIntent::OrderPending => OctaveAnswer::OrderPending(outbox_driver::pending(context).await),
        OctaveIntent::PlaylistRemove {
            playlist_id,
            keys,
            by_track,
        } => OctaveAnswer::PlaylistRemove(playlist_removal::remove(context, &playlist_id, &keys, by_track).await?),
        OctaveIntent::PlaylistRestore { playlist_id, removed } => {
            OctaveAnswer::PlaylistRestore(playlist_removal::restore(context, &playlist_id, &removed).await)
        }
        OctaveIntent::ListPage { key } => OctaveAnswer::ListPage(Box::new(list::list_page(context, &key).await?)),
        OctaveIntent::ListShown { key, query, filter } => {
            OctaveAnswer::ListShown(list::list_shown(context, &key, &query, filter.as_deref()).await?)
        }
        OctaveIntent::ListSortBy { key, sort, direction } => OctaveAnswer::ListSortBy(Box::new(
            list::list_sort_by(context, &key, &sort, direction.as_deref()).await?,
        )),
        OctaveIntent::ListMoveRow { key, row_key, to } => {
            OctaveAnswer::ListMoveRow(Box::new(list::list_move_row(context, &key, &row_key, to).await?))
        }
        OctaveIntent::TrackGestures => OctaveAnswer::TrackGestures(gestures::track_gestures(context).await),
        OctaveIntent::TrackLike { track, liked } => {
            OctaveAnswer::TrackLike(gestures::like::track_like(context, &track, liked).await)
        }
        OctaveIntent::PlaylistAdd(ask) => OctaveAnswer::PlaylistAdd(gestures::add::playlist_add(context, *ask).await),
        OctaveIntent::PlaylistCreate { name, tracks } => {
            OctaveAnswer::PlaylistCreate(gestures::add::playlist_create(context, &name, tracks).await?)
        }
        OctaveIntent::PlaylistChooser => {
            OctaveAnswer::PlaylistChooser(gestures::chooser::playlist_chooser(context).await?)
        }
        OctaveIntent::PlaylistDelete { playlist_id } => {
            OctaveAnswer::PlaylistDelete(gestures::manage::playlist_delete(context, &playlist_id).await?)
        }
        OctaveIntent::PlaylistCopy { playlist_id, name } => {
            OctaveAnswer::PlaylistCopy(gestures::manage::playlist_copy(context, &playlist_id, &name).await?)
        }
        OctaveIntent::ShelfToggle { subject, favorite } => {
            OctaveAnswer::ShelfToggle(gestures::shelf::shelf_toggle(context, &subject, favorite).await?)
        }
        OctaveIntent::CollectionMenu { subject, place } => {
            OctaveAnswer::CollectionMenu(gestures::shelf::collection_menu(context, &subject, place).await)
        }
        OctaveIntent::ListPrefs(ask) => OctaveAnswer::ListPrefs(lists::list_prefs(&ask)),
        OctaveIntent::ListCustomOrder(ask) => OctaveAnswer::ListCustomOrder(lists::list_custom_order(&ask)),
        OctaveIntent::ListSort(ask) => OctaveAnswer::ListSort(lists::list_sort(context, &ask).await?),
        OctaveIntent::ListView(ask) => OctaveAnswer::ListView(
            list_view(&context.services, &ask)
                .await
                .map_err(|_| Refusal("octave_unavailable"))?,
        ),
        OctaveIntent::ListMove(ask) => OctaveAnswer::ListMove(list_move(&ask)),
        OctaveIntent::ListAlias {
            recording,
            title,
            artist,
        } => OctaveAnswer::ListAlias(list_alias(recording.as_deref(), &title, &artist)),
        OctaveIntent::MusicRights { raw } => OctaveAnswer::MusicRights(account::music_rights(&raw)),
        OctaveIntent::TrackKey { value } => OctaveAnswer::TrackKey(account::track_key(&value)),
        OctaveIntent::Selection(ask) => OctaveAnswer::Selection(crate::octave::selection::selection(*ask)),
        OctaveIntent::ArtworkSources { urls } => {
            OctaveAnswer::ArtworkSources(super::player::artwork_sources::artwork_sources(context, urls)?)
        }
        OctaveIntent::DeclaredPlayback(ask) => OctaveAnswer::DeclaredPlayback(account::declared(&ask)),
        OctaveIntent::ModeLaunch(ask) => OctaveAnswer::ModeLaunch(mode::mode_launch(context, &ask).await?),
        OctaveIntent::ModeStay(facts) => OctaveAnswer::ModeStay(mode::mode_stay(&facts)),
        OctaveIntent::ModePage(ask) => OctaveAnswer::ModePage(mode::mode_page(context, &ask).await?),
        OctaveIntent::ModePath(ask) => OctaveAnswer::ModePath(mode::mode_path(&ask)),
        OctaveIntent::ModeNow { entered } => OctaveAnswer::ModeNow(super::mode::now::mode_now(context, entered).await),
        OctaveIntent::ModeScope => OctaveAnswer::ModeScope(super::mode::scope::octave_scope(
            crate::connectivity::offline_now(context),
        )),
        OctaveIntent::DeviceSettings(ask) => {
            OctaveAnswer::DeviceSettings(device_settings::device_settings(context, &ask).await?)
        }
        OctaveIntent::OfflineSurface(ask) => OctaveAnswer::OfflineSurface(offline::surface(&ask)),
        OctaveIntent::OfflineSwitch(ask) => OctaveAnswer::OfflineSwitch(offline::switch(&ask)),
        OctaveIntent::OfflineKept(ask) => OctaveAnswer::OfflineKept(offline::kept(&ask)),
        OctaveIntent::OfflinePlayable(ask) => OctaveAnswer::OfflinePlayable(offline::playable(&ask)),
        OctaveIntent::OfflineOrder(ask) => OctaveAnswer::OfflineOrder(offline::order(&ask)),
        OctaveIntent::OfflineSync(ask) => OctaveAnswer::OfflineSync(offline::sync(&ask)),
        OctaveIntent::OfflineSource(ask) => OctaveAnswer::OfflineSource(offline::source(&ask)),
        OctaveIntent::SearchHistory(ask) => OctaveAnswer::SearchHistory(library::search_history(context, *ask).await?),
        OctaveIntent::Shelves(ask) => OctaveAnswer::Shelves(library::shelves(*ask)),
        OctaveIntent::LiveQueue => OctaveAnswer::LiveQueue(live::live_queue(context)),
        OctaveIntent::PlayModesRestore => OctaveAnswer::PlayModesRestore(
            crate::octave::continuation::run::restore_play_modes(context)
                .await
                .is_some(),
        ),
        OctaveIntent::PageSuggestions(ask) => OctaveAnswer::PageSuggestions(page_suggestions(context, *ask).await),
        OctaveIntent::LiveGesture { gesture } => OctaveAnswer::LiveGesture(live::live_gesture(context, &gesture)),
        OctaveIntent::LiveClear => OctaveAnswer::LiveClear(live::live_clear(context)),
        OctaveIntent::LivePlayability(ask) => OctaveAnswer::LivePlayability(live::live_playability(context, *ask)),
        OctaveIntent::LiveSave(ask) => OctaveAnswer::LiveSave(live::live_save(context, &ask)),
        OctaveIntent::LiveRestore { saved } => OctaveAnswer::LiveRestore(live::live_restore(context, &saved)),
        OctaveIntent::Player(action) => OctaveAnswer::Player(Box::new(player::player(context, *action))),
        OctaveIntent::PlayerEngine { event } => {
            OctaveAnswer::PlayerEngine(Box::new(player::player_engine(context, &event)))
        }
        OctaveIntent::PlayerNews { event } => {
            player::player_news(context, &event);
            OctaveAnswer::PlayerNews
        }
        OctaveIntent::PlayerState => OctaveAnswer::PlayerState(Box::new(player::player_state(context))),
        OctaveIntent::ListeningView => OctaveAnswer::ListeningView(Box::new(super::listening::listening_view(context))),
        OctaveIntent::QueueRows => OctaveAnswer::QueueRows(super::listening::queue_rows(context)),
        OctaveIntent::MusicMoment { moment } => {
            super::listening::happens(context, moment);
            OctaveAnswer::MusicMoment(Box::new(player::player_state(context)))
        }
        OctaveIntent::ResumeLast => OctaveAnswer::ResumeLast(super::listening::last::resume_last(context).await),
        OctaveIntent::WidgetPlaylists => {
            super::listening::widget::give_playlists(context).await;
            OctaveAnswer::WidgetPlaylists
        }
        OctaveIntent::Music(call) => OctaveAnswer::Music(net::run(context, *call).await?),
        OctaveIntent::MusicRows(call) => OctaveAnswer::MusicRows(rows::music_rows(context, *call).await?),
        OctaveIntent::ExtensionRows(call) => OctaveAnswer::ExtensionRows(rows::extension_rows(context, *call).await?),
        OctaveIntent::ArtworkAccess => OctaveAnswer::ArtworkAccess(rows::cover::artwork_access(context)?),
        OctaveIntent::ProbePlayability { keys } => {
            super::playability::probe::probe(context, keys);
            OctaveAnswer::ProbePlayability
        }
        OctaveIntent::WaitingOwned { list } => {
            OctaveAnswer::WaitingOwned(rows::waiting::waiting_owned(context, &list).await?)
        }
        OctaveIntent::Extension(call) => OctaveAnswer::Extension(extension::extension(context, *call).await?),
        OctaveIntent::MusicEvent { event } => OctaveAnswer::MusicEvent(extension::music_event(context, &event)),
        OctaveIntent::Page(ask) => OctaveAnswer::Page(super::pages::page(*ask)),
        OctaveIntent::OfflineKeepItems(ask) => OctaveAnswer::OfflineKeepItems(offline_keep::keep_items(&ask)),
        OctaveIntent::OfflineKeep(ask) => OctaveAnswer::OfflineKeep(offline_keep::keep(context, *ask).await),
        OctaveIntent::OfflineDevice(ask) => OctaveAnswer::OfflineDevice(Box::new(offline_keep::device(&ask))),
        OctaveIntent::OfflineCollection(ask) => OctaveAnswer::OfflineCollection(offline_collection::collection(&ask)),
        OctaveIntent::OfflineSyncRun(ask) => OctaveAnswer::OfflineSyncRun(offline_sync::run(context, *ask).await),
        OctaveIntent::OfflineSyncAuto(ask) => {
            offline_sync_auto::configure(context, *ask);
            OctaveAnswer::OfflineSyncAuto(true)
        }
        OctaveIntent::OfflineSyncSignal { playlist_id, removed } => {
            match removed.filter(|keys| !keys.is_empty()) {
                Some(keys) => {
                    offline_removal::note_gone(context, &playlist_id, keys);
                    offline_removal::settle(context, &playlist_id);
                }
                None => offline_sync_auto::signal_playlist(context, &playlist_id),
            }
            OctaveAnswer::OfflineSyncSignal(true)
        }
        OctaveIntent::PlaylistSharing => OctaveAnswer::PlaylistSharing(playlist_sharing(context).await),
        OctaveIntent::OfflineLive(ask) => OctaveAnswer::OfflineLive(Box::new(offline_live::live(context, *ask).await)),
        OctaveIntent::Kept(ask) => OctaveAnswer::Kept(Box::new(kept::kept(context, *ask).await?)),
        OctaveIntent::Import(ask) => OctaveAnswer::Import(Box::new(super::import::door::import(context, *ask).await)),
        OctaveIntent::Arrival(ask) => OctaveAnswer::Arrival(arrival(context, &ask).await),
        OctaveIntent::HomeView => OctaveAnswer::HomeView(Box::new(home_view(context).await?)),
        OctaveIntent::LibraryView(ask) => OctaveAnswer::LibraryView(Box::new(library_view(context, &ask).await?)),
        OctaveIntent::ShelfMove { section, key, to } => {
            shelf_move(context, &section, &key, to).await?;
            OctaveAnswer::ShelfMove
        }
        OctaveIntent::Releases => OctaveAnswer::Releases(Box::new(releases::releases(context).await?)),
        OctaveIntent::ReleaseAct(ask) => OctaveAnswer::ReleaseAct(releases::act(context, *ask).await?),
        OctaveIntent::ReleaseRule(ask) => OctaveAnswer::ReleaseRule(Box::new(releases::rule(context, *ask))),
        OctaveIntent::ReleaseShelf => OctaveAnswer::ReleaseShelf(releases::shelf(context).await?),
        OctaveIntent::ImportAlbums { q } => OctaveAnswer::ImportAlbums(import_albums(context, &q).await?),
        OctaveIntent::CrossfadeLimits => OctaveAnswer::CrossfadeLimits(screen::crossfade_limits()),
        OctaveIntent::PlaceSuggestions(ask) => OctaveAnswer::PlaceSuggestions(screen::place_suggestions(&ask)),
        OctaveIntent::EntityView(ask) => OctaveAnswer::EntityView(entity::entity_view(context, *ask).await?),
        OctaveIntent::EntityVisited { kind, item } => {
            entity::visited(context, kind, &item).await;
            OctaveAnswer::EntityVisited
        }
        OctaveIntent::AlbumsShown { albums } => OctaveAnswer::AlbumsShown(entity::albums_shown(context, &albums).await),
        OctaveIntent::SearchView(ask) => OctaveAnswer::SearchView(Box::new(search::search_view(context, &ask))),
        OctaveIntent::SearchArtReady { run, section } => {
            search::art_ready(context, run, &section);
            OctaveAnswer::SearchArtReady
        }
        OctaveIntent::SearchSuggest { draft } => OctaveAnswer::SearchSuggest(search::suggest(context, &draft).await),
        OctaveIntent::SearchHome { arrival } => {
            OctaveAnswer::SearchHome(Box::new(search::search_home(context, arrival).await))
        }
        OctaveIntent::SearchRemember { text } => {
            search::history::remember_query(context, &text).await;
            OctaveAnswer::SearchRemember
        }
        OctaveIntent::SearchForget { what } => {
            search::history::forget(context, what).await;
            OctaveAnswer::SearchForget
        }
    })
}

/// Une valeur JSON quelconque, pour les types générés.
pub(super) type Unknown = Value;

#[cfg(test)]
mod live_tests;
#[cfg(test)]
pub(crate) mod tests;
