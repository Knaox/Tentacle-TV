/**
 * Le focus de la FICHE d'un titre (film, série, épisode) — ses clés, son
 * entrée, l'ordre de ses sections, et les deux entrées de section qui lui sont
 * propres. Module pur : la plateforme pose le focus et déclare les entrées.
 *
 * La fiche est une page poussée AVEC la barre (« Mue TV », 30/12) : GAUCHE au
 * bout d'une rangée ou de l'en-tête y mène, aucune de ses entrées n'est allumée
 * (`DETAIL_RAIL_KEY`), et la touche Retour recule — il n'y a plus de croix.
 * HAUT / BAS d'une section à l'autre suivent la règle commune (`sections.ts`),
 * avec deux exceptions déclarées par la fiche :
 * - les ONGLETS des saisons entrent toujours par la saison AFFICHÉE (un
 *   sélecteur entre par sa sélection ; le focus d'un onglet ne change pas la
 *   saison, seul OK le fait) ;
 * - les ÉPISODES entrent par l'épisode à reprendre, à la première entrée de la
 *   visite seulement (la primitive « première visite » de `sectionEntry`).
 */

/** L'entrée de la barre que la fiche dirait active : aucune ne porte ce nom, rien ne s'allume. */
export const DETAIL_RAIL_KEY = "MediaDetail";

/** La pilule de lecture. */
export const DETAIL_PRIMARY_KEY = "detail:primary";

/** La rangée des onglets de saisons, celle des épisodes. */
export const DETAIL_SEASONS_SECTION = "detail:seasons";
export const DETAIL_EPISODES_SECTION = "detail:episodes";

/**
 * Les rangées de la fiche. Leur bout DROIT retient le focus : rien à atteindre
 * de ce côté. Le gauche laisse passer : la barre est là (`railBridge`).
 */
export const DETAIL_ROWS: readonly string[] = [
  DETAIL_SEASONS_SECTION,
  DETAIL_EPISODES_SECTION,
  "detail:extras",
  "detail:saga",
  "detail:similar",
];

export const DETAIL_ROW_EDGES = { trapLeft: false, trapRight: true } as const;

/** Où se pose le haut de la section qui prend le focus. */
export const DETAIL_ANCHOR_TOP = 92;

/** Les sections focalisables de la fiche, dans l'ordre de la page. */
export type DetailSection = "episodes" | "extras" | "saga" | "similar";

export interface DetailBlock {
  section: DetailSection;
  /** Le générique s'écrit au-dessus d'elle, dans le même bloc. */
  credits: boolean;
}

export interface DetailPlan {
  blocks: DetailBlock[];
  /** Le générique n'a aucune section sous lui : il suit la page, sans bloc à lui. */
  creditsLast: boolean;
}

/**
 * L'ordre de la fiche, et la place du GÉNÉRIQUE : du texte, donc sans focus
 * (décision de Damien, 29/12 : « on ne focus pas du texte sur une TV »). Il
 * vient après les épisodes et fait corps avec la section suivante : quand le
 * focus y entre, la page s'ancre sur le générique, et l'on lit les noms en
 * passant. Sans section dessous, il ferme la page : la fiche le garde alors
 * entier à l'écran, puisque rien ne l'y amènerait (`creditsLast`).
 */
export function detailPlan(state: { credits: boolean } & Record<DetailSection, boolean>): DetailPlan {
  const rest = (["extras", "saga", "similar"] as const).filter((section) => state[section]);
  const blocks: DetailBlock[] = state.episodes ? [{ section: "episodes", credits: false }] : [];
  rest.forEach((section, index) => blocks.push({ section, credits: state.credits && index === 0 }));
  return { blocks, creditsLast: state.credits && rest.length === 0 };
}

export interface DetailEntryState {
  /** La fiche n'a rien pu montrer. */
  error: boolean;
  /** L'en-tête et ses actions sont là (sinon : la fiche se charge). */
  ready: boolean;
  /** Une pilule de lecture : film, épisode, série non terminée. */
  play: boolean;
  /** Une bande-annonce. */
  trailer: boolean;
}

/**
 * L'entrée de la fiche (FI-1) : « Réessayer » sur une fiche en erreur ;
 * aucune tant qu'elle se charge ; Lecture, sinon la bande-annonce, sinon Ma
 * liste.
 */
export function detailEntryKey(state: DetailEntryState): string | null {
  if (state.error) return "status:primary";
  if (!state.ready) return null;
  if (state.play) return DETAIL_PRIMARY_KEY;
  return state.trailer ? "detail:trailer" : "detail:list";
}

/**
 * La pilule de lecture qui DISPARAÎT (une série qui se révèle terminée, apprise
 * après l'arrivée) : si elle avait le focus en dernier, la nouvelle entrée le
 * prend — jamais un écran sans focus (FI-4). `null` : rien à réclamer.
 */
export function detailEntryAfterPlayLost(state: {
  hadPlay: boolean;
  hasPlay: boolean;
  lastFocusedKey: string | null;
  entryKey: string | null;
}): string | null {
  const lost = state.hadPlay && !state.hasPlay;
  return lost && state.lastFocusedKey === DETAIL_PRIMARY_KEY ? state.entryKey : null;
}

/** L'onglet de la saison AFFICHÉE : l'entrée des onglets (FI-5) ; `null` si elle n'est pas dans la bande. */
export function detailSeasonEntryKey(seasonIds: readonly string[], selectedSeasonId: string | null | undefined): string | null {
  const index = seasonIds.findIndex((id) => id === selectedSeasonId);
  return index >= 0 ? `season:${index}` : null;
}

/**
 * L'épisode d'ANCRAGE — celui à reprendre — que la rangée des épisodes vise à
 * sa première entrée de la visite (FI-6) ; `null` sans épisode. Armée à
 * l'arrivée, désarmée au premier focus d'un épisode, réarmée à chaque saison
 * choisie (la primitive « première visite », `isDetailEpisodeKey`, la saison
 * comme clé de réarmement).
 */
export function detailEpisodeAnchorKey(episodeCount: number, anchorIndex: number | null | undefined): string | null {
  return episodeCount > 0 ? `episode:${anchorIndex ?? 0}` : null;
}

export const isDetailEpisodeKey = (key: string): boolean => key.startsWith("episode:");

/**
 * L'index de l'épisode d'ancrage dans la saison montrée (FI-8) : l'épisode
 * ouvert (fiche d'un épisode) ou celui à reprendre, s'il est dans la saison ;
 * sinon le premier.
 */
export function detailAnchorIndex(episodeIds: readonly string[] | null, highlightId: string | null | undefined): number {
  const anchor = episodeIds && highlightId ? episodeIds.indexOf(highlightId) : -1;
  return Math.max(0, anchor);
}
