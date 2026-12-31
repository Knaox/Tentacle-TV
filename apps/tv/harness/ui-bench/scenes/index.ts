import { ABSENT_SCENES } from "./absentScenes";
import { ARRIVAL_SCENES } from "./arrivalScenes";
import { ASK_SCENES } from "./askScenes";
import { BENCH_SCENES } from "./benchScenes";
import { BRICK_SCENES } from "./brickScenes";
import { BROWSE_SCENES } from "./browseScenes";
import { CARD_SCENES } from "./cardScenes";
import { CARD_SIZE_SCENES } from "./cardSizeScenes";
import { COLLECTION_SCENES } from "./collectionScenes";
import { COVERED_SCENES } from "./coveredScenes";
import { DETAIL_FLIGHT_SCENES } from "./detailFlightScenes";
import { DETAIL_SCENES } from "./detailScenes";
import { FLIGHT_SCENES } from "./flightScenes";
import { FOCUS_HOLD_SCENES } from "./focusHoldScenes";
import { FOR_YOU_SCENES } from "./forYouScenes";
import { GAP_SCENES } from "./gapScenes";
import { GLASS_SCENES } from "./glassScenes";
import { HOME_SCENES } from "./homeScenes";
import { STRIP_SCENES } from "./stripScenes";
import { INTRO_SCENES } from "./introScenes";
import { LEGIBILITY_SCENES } from "./legibilityScenes";
import { LETTRE_SCENES } from "./lettre";
import { OPENING_SCENES } from "./lettre/ouverture";
import { LIBRARY_SCENES } from "./libraryScenes";
import { LIGHT_MEASURE_SCENES } from "./lightMeasureScenes";
import { MEASURE_SCENES } from "./measureScenes";
import { MOTION_SCENES } from "./motionScenes";
import { MUE_SCENES } from "./mueScenes";
import { NAV_SCENES } from "./navScenes";
import { OVERLAY_SCENES } from "./overlayScenes";
import { PAIRING_SCENES } from "./pairingScenes";
import { PLAYER_LIVE_SCENES } from "./playerLiveScenes";
import { PREVIEW_SCENES } from "./previewScenes";
import { PLAYER_QUALITY_SCENES } from "./playerQualityScenes";
import { PIN_SETUP_SCENES } from "./pinSetupScenes";
import { PLAYER_SCENES } from "./playerScenes";
import { PLAYER_WIRED_SCENES } from "./playerWiredScenes";
import { PLAYER_HARD_SCENES } from "./playerHardScenes";
import { PLAYHEAD_SCENES } from "./playheadScenes";
import { PROFILES_ENTRY_SCENES } from "./profilesEntryScenes";
import { PROFILES_SCENES } from "./profilesScenes";
import { QUALITY_SCENES } from "./qualityScenes";
import { RAIL_HOLD_SCENES } from "./railHoldScenes";
import { RAIL_SCENES } from "./railScenes";
import { RAIL_SETUP_SCENES } from "./railSetupScenes";
import { REQUEST_SCENES } from "./requestScenes";
import { SEARCH_SCENES } from "./searchScenes";
import { SETTINGS_SCENES } from "./settingsScenes";
import { SHEET_SCENES } from "./sheetScenes";
import { SHEET_WIRED_SCENES } from "./sheetWiredScenes";
import { STILL_WATCHING_SCENES } from "./stillWatchingScenes";
import { TRAILER_SCENES } from "./trailerScenes";
import { VITRINE_SCENES } from "./vitrineScenes";
import type { BenchScene } from "./types";

/**
 * Le catalogue, dans l'ordre du menu — l'ordre du parcours dans l'app.
 * Chaque écran a son fichier de scènes (un état par scène) : le menu,
 * `bench.mjs next` et les planches les voient aussitôt.
 */
export const SCENES: BenchScene[] = [
  // Les pages de l'artefact « Mue TV », avec ses données : à poser côte à côte (`cabine.sh --compare`).
  ...LETTRE_SCENES,
  // L'ouverture du démarrage, avant tout (Apple TV) : figée étape par étape.
  ...INTRO_SCENES,
  ...OPENING_SCENES,
  ...PAIRING_SCENES,
  // « Qui regarde ? », le code PIN, la famille, la photo.
  ...PROFILES_SCENES,
  // Le premier passage dans un profil, avant l'accueil : le code PIN conseillé, puis la barre.
  ...PIN_SETUP_SCENES,
  ...RAIL_SETUP_SCENES,
  ...HOME_SCENES,
  ...STRIP_SCENES,
  // Les cartes seules : ouverte, sa bande-annonce, absente, ses états, les vignettes.
  ...CARD_SCENES,
  ...NAV_SCENES,
  ...RAIL_SCENES,
  ...DETAIL_SCENES,
  ...LIBRARY_SCENES,
  ...COLLECTION_SCENES,
  ...SEARCH_SCENES,
  // Les titres absents de la bibliothèque, et leur demande (garde Vigie).
  ...ABSENT_SCENES,
  // Les saisons manquantes d'une série de la bibliothèque (garde Vigie).
  ...GAP_SCENES,
  ...BROWSE_SCENES,
  ...FOR_YOU_SCENES,
  ...ASK_SCENES,
  ...FOCUS_HOLD_SCENES,
  ...RAIL_HOLD_SCENES,
  ...COVERED_SCENES,
  ...PROFILES_ENTRY_SCENES,
  ...SETTINGS_SCENES,
  // La taille des cartes, écran par écran : Petite, Normale, Grande.
  ...CARD_SIZE_SCENES,
  ...PREVIEW_SCENES,
  // La carte en aperçu passe en tête de sa rangée, jusqu'à la butée.
  ...PLAYER_SCENES,
  ...PLAYER_QUALITY_SCENES,
  ...PLAYER_HARD_SCENES, ...PLAYHEAD_SCENES,
  ...SHEET_SCENES,
  ...SHEET_WIRED_SCENES,
  ...REQUEST_SCENES,
  // Les demandes en direct : l'affiche qui arrive, le camembert, ce qui bouge seul.
  ...ARRIVAL_SCENES,
  ...TRAILER_SCENES,
  ...OVERLAY_SCENES,
  ...PLAYER_WIRED_SCENES,
  // « Vous regardez encore ? » : la question, la pause, et le décompte vivant en focus natif.
  ...STILL_WATCHING_SCENES,
  ...PLAYER_LIVE_SCENES,
  // Le socle : peau, lignes, volet, scène, états, pictogrammes.
  ...MUE_SCENES,
  ...BRICK_SCENES,
  // Les badges de qualité au focus des cartes (4K, Dolby Vision, Dolby Atmos).
  ...QUALITY_SCENES,
  ...GLASS_SCENES,
  ...LEGIBILITY_SCENES,
  ...MEASURE_SCENES,
  ...LIGHT_MEASURE_SCENES,
  ...MOTION_SCENES,
  // D'une page à l'autre, en boucle : l'envol d'une affiche, la barre, un volet.
  ...FLIGHT_SCENES,
  ...DETAIL_FLIGHT_SCENES,
  ...BENCH_SCENES,
  // Les écrans de la fiche App Store et du site (instantané vitrine, contenu libre).
  ...VITRINE_SCENES,
];

export const SCENE_BY_ID = new Map(SCENES.map((scene) => [scene.id, scene]));
