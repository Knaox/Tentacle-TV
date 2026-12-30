/**
 * Le FOCUS du lecteur (Apple TV refondu), en règles pures : qui le prend à
 * l'apparition, quelle préférence porte chaque entrée, quelles sorties restent
 * verrouillées, où mènent les ponts, à qui un panneau refermé le rend. Les
 * applicateurs natifs (guides `TVFocusGuideView`, `hasTVPreferredFocus`,
 * `isTVSelectable`, réclamations) sont dans `apps/tv/src/platform/tvos/player`.
 */

/** LA BARRE du lecteur, une cible comme les commandes : ←/→ y avancent et
 *  reculent (`scrubController`), OK y ouvre le défilement sans bouger — le
 *  geste de l'ancien bouton d'avance rapide, dont elle garde la clé. */
export const PLAYER_BAR_KEY = "player:scrub";

/** Les cibles de l'habillage, et leur clé dans la mémoire du dernier bouton
 *  (`overlayFocusCore`) : `settings` est le bouton des PISTES (le nom
 *  d'Android TV), `options` celui de la qualité. */
export const PLAYER_OSD_KEYS = {
  "player:prev": "prev",
  "player:seekback": "skipback",
  "player:playpause": "playpause",
  "player:seekforward": "skipforward",
  "player:scrub": "scrub",
  "player:next": "next",
  "player:episodes": "episodes",
  "player:tracks": "settings",
  "player:settings": "options",
} as const;

export type PlayerOsdKey = keyof typeof PLAYER_OSD_KEYS;
export type PlayerTransportKey = (typeof PLAYER_OSD_KEYS)[PlayerOsdKey];

/** Ce que la pilule de saut regarde de la surimpression de l'arbitre. */
export interface SkipOverlayState {
  kind: string;
  auto?: boolean;
  dismissible?: boolean;
}

/**
 * La pilule de saut et le focus. Refusable : un passage AUTOMATIQUE pas encore
 * en sourdine (« Masquer » est à l'écran). Elle PREND le focus si elle est à
 * l'écran, pas encore en sourdine, et qu'aucune feuille n'est ouverte — ce
 * qui revient par l'habillage a déjà été refusé : il se montre, il ne s'impose
 * pas.
 */
export function skipPillFocus(s: { overlay: SkipOverlayState; pillShown: boolean; showSettings: boolean }): {
  refusable: boolean;
  grabs: boolean;
} {
  const refusable = s.overlay.kind === "skip" && s.overlay.auto === true && s.overlay.dismissible === true;
  const dismissible = (s.overlay.kind === "skip" || s.overlay.kind === "nextButton") && s.overlay.dismissible === true;
  return { refusable, grabs: s.pillShown && dismissible && !s.showSettings };
}

/**
 * La préférence d'origine de chaque entrée (`hasTVPreferredFocus`) ;
 * `undefined` : aucune. La pilule préfère le geste UTILE — « Masquer » quand
 * le passage part tout seul, « Passer » quand il faut le demander.
 */
export function preferredFocusOf(
  key: string,
  s: { grabs: boolean; refusable: boolean; failed: boolean; sheetEntryKey: string | null },
): boolean | undefined {
  switch (key) {
    case "player:skip": return s.grabs && !s.refusable;
    case "player:skip-dismiss": return s.grabs;
    case "loading:back": return !s.failed;
    case "loading:retry": return s.failed;
    case "upnext:play":
    case "end:play":
    case "stillwatching:continue":
    case "stillwatching:resume": return true;
    default: return key === s.sheetEntryKey ? true : undefined;
  }
}

/**
 * Les entrées RÉCLAMÉES à leur apparition (`hasTVPreferredFocus` seul n'est
 * honoré qu'au montage) : l'écran d'ouverture (« Retour », sa seule action ;
 * « Réessayer » s'il a échoué), la carte « À suivre », l'affiche de fin, la
 * feuille (son option retenue), « Vous regardez encore ? » (`stillWatchingTv`
 * : « Continuer », puis « Reprendre »).
 */
export function playerFocusClaims(s: {
  loading: boolean;
  failed: boolean;
  upNextShown: boolean;
  endShown: boolean;
  sheetEntryKey: string | null;
  stillWatchingEntry?: string | null;
}): Array<{ key: string | null; active: boolean }> {
  const stillWatching = s.stillWatchingEntry ?? null;
  return [
    { key: s.failed ? "loading:retry" : "loading:back", active: s.loading },
    { key: "upnext:play", active: s.upNextShown },
    { key: "end:play", active: s.endShown },
    { key: s.sheetEntryKey, active: s.sheetEntryKey !== null },
    { key: stillWatching, active: stillWatching !== null },
  ];
}

/**
 * La sortie d'un écran du lecteur n'est jamais son entrée : tant que l'entrée
 * n'a pas eu le focus depuis l'apparition de l'écran, elle reste
 * infocalisable. La fin d'un épisode : « Retour à la fiche » attend
 * « Lire maintenant ».
 */
export const PLAYER_EXIT_LOCKS = [{ exit: "end:leave", entry: "end:play" }] as const;

export function exitLocked(shown: boolean, entryVisited: boolean): boolean {
  return shown && !entryVisited;
}

/** Les écrans qui couvrent la vidéo retiennent le focus (piège) ; un focus qui
 *  y ARRIVE va à la première de leurs entrées montée — jamais par la sortie. */
export const PLAYER_SCREEN_ENTRIES = {
  loading: ["loading:retry", "loading:back"],
  end: ["end:play"],
  trouble: ["trouble:retry"],
} as const;

/** La rangée de commandes, sous la barre. */
const PLAYER_ROW_KEYS: ReadonlySet<string> = new Set(Object.keys(PLAYER_OSD_KEYS).filter((key) => key !== PLAYER_BAR_KEY));

/** La commande à retrouver sous la barre : la dernière visitée de la rangée. */
export function rememberRowKey(previous: string | null, focusedKey: string): string | null {
  return PLAYER_ROW_KEYS.has(focusedKey) ? focusedKey : previous;
}

/**
 * Le pont SOUS LA BARRE : elle court d'un bord à l'autre, et la géométrie
 * choisirait n'importe laquelle des commandes. BAS depuis elle rend la
 * dernière visitée, Lecture/Pause sinon. Il a un SENS, lu sur le focus :
 * d'ailleurs, il n'existe pas (`null`) — HAUT depuis une commande rejoint la
 * barre, juste au-dessus, puis la pilule de saut s'il y en a une.
 */
export function barBridgeTarget(focusedKey: string | null, rowKey: string | null): string | null {
  return focusedKey === PLAYER_BAR_KEY ? rowKey ?? "player:playpause" : null;
}

/**
 * L'îlot de la pilule : il RETIENT le focus à gauche et à droite pendant un
 * passage automatique, habillage caché ; habillage affiché et focus dans
 * l'îlot, sa SORTIE (bas) mène à lecture/pause.
 */
export function skipIslandGuides(s: { refusable: boolean; overlayVisible: boolean; islandFocused: boolean }): {
  trap: boolean;
  exits: boolean;
} {
  return { trap: s.refusable && !s.overlayVisible, exits: s.overlayVisible && s.islandFocused };
}

/** Le bouton qui ouvre le panneau des épisodes ; la feuille, elle, dit sa pilule. */
export const EPISODES_OPENER = "player:episodes";

/** Le bouton à qui rendre le focus : celui du DERNIER panneau ouvert. */
export function panelOpener(s: { showSettings: boolean; showEpisodes: boolean; sheetOpener: string; previous: string | null }): string | null {
  if (s.showSettings) return s.sheetOpener;
  if (s.showEpisodes) return EPISODES_OPENER;
  return s.previous;
}

/** À la fin du fondu d'un panneau refermé : son bouton, si l'habillage est là
 *  (masqué entre-temps par un second Retour : le fond reprend le focus). */
export function panelReturnTarget(opener: string | null, overlayVisible: boolean): string | null {
  return opener && overlayVisible ? opener : null;
}

/** Une liste de la feuille : le nom de sa colonne (dans les clés), ses options. */
export interface SheetColumnOptions {
  column: string;
  options: ReadonlyArray<{ key: string; selected?: boolean }>;
}

/** L'entrée de la feuille : l'option retenue de sa première liste qui en a —
 *  une vidéo sans son n'a pas de piste audio —, sinon la première option ;
 *  `null` si rien ne s'y choisit. Figée tant que la feuille reste ouverte. */
export function sheetEntryKey(prefix: string, columns: readonly SheetColumnOptions[]): string | null {
  const list = columns.find((c) => c.options.length > 0);
  const option = list?.options.find((o) => o.selected) ?? list?.options[0];
  return list && option ? `${prefix}:${list.column}:${option.key}` : null;
}

/** L'entrée du panneau des épisodes : l'épisode EN COURS s'il est dans la
 *  saison affichée, sinon la première ligne ; rien tant que la liste manque. */
export function episodesEntryKey(open: boolean, episodeIds: readonly string[] | undefined, currentId: string | undefined): string | null {
  if (!open || !episodeIds) return null;
  return `episodes:episode:${Math.max(0, episodeIds.indexOf(currentId ?? ""))}`;
}

/** Focus maintenu sur une saison avant de la précharger : balayer la bande ne charge rien. */
export const SEASON_PREFETCH_INTENT_MS = 200;

/**
 * Le cycle de la préférence de focus NATIVE sur tvOS (react-native-tvos
 * #849) : reposer `vrai` sur une préférence déjà vraie ne déplace rien — on la
 * repasse à faux, puis à vrai `armMs` plus tard, et on la RELÂCHE `releaseMs`
 * après : laissée vraie, elle retient le focus, et l'utilisateur ne peut plus
 * s'en éloigner durablement.
 */
export const FOCUS_PREFERENCE_CYCLE = { armMs: 50, releaseMs: 120 } as const;
