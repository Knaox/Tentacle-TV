import { cardActionEntries, type CardOverlay, type CardStatusKind, type CardToggleStates } from "@tentacle-tv/shared";

/**
 * Les GESTES du volet d'une carte (« Maintenir OK »), en lignes de haut en bas,
 * dans l'ordre de l'artefact « Mue TV » (`panneau`) : ce que le modèle partagé
 * offre (`cardActionEntries` — la lecture toujours en tête : le volet remplace
 * la carte —, Ma liste → favori → vu, puis les extras), plus ce que le SALON
 * ajoute, et seulement lui :
 * - « Plus d'infos » sur TOUTE carte de la bibliothèque, affiche comprise (au
 *   bureau, le clic d'une affiche ouvre la fiche ; à la télécommande, le
 *   volet la propose aussi) ;
 * - « Ne plus me proposer » sur tout titre que les recommandations savent
 *   nommer (`dismissable`), pas seulement sur une recommandation : c'est la
 *   dernière ligne ;
 * - « Toutes les plateformes » au bout, sur une recommandation, sous un filtre
 *   de plateformes actif.
 * La note n'en est pas : elle a son échelle, au-dessus.
 *
 * Une ligne porte un NOM qui ne change pas (« Ma liste ») et un pictogramme qui
 * se remplit quand l'état est posé ; le lecteur d'écran, lui, dit le GESTE
 * (« Retirer de ma liste »). HAUT / BAS passent d'une ligne à sa voisine, sans
 * boucler ; on entre toujours par la première (`sheetEntry`).
 */

/** Ce que fait une ligne : les actions du modèle partagé, plus celles du salon. */
export type SheetActionKind = "play" | "request" | CardStatusKind | "details" | "dismiss" | "offline" | "providersAll";

export interface SheetActionEntry {
  kind: SheetActionKind;
  /** La clé i18n du nom écrit sur la ligne (`cards:sheet.watchlist`). */
  nameKey: string;
  /** La clé i18n de ce que fera le geste (`cards:addToWatchlist`), pour le lecteur d'écran. */
  labelKey: string;
  /** Une bascule posée : son pictogramme se remplit. */
  active?: boolean;
  /** D'où vient la ligne : le modèle partagé du survol, ou le salon. */
  origin: "model" | "salon";
}

export interface SheetActionsInput {
  overlay: CardOverlay;
  states: CardToggleStates;
  /** La carte vient de la bibliothèque : sa fiche existe, « Plus d'infos » y mène. */
  inLibrary: boolean;
  /** Les recommandations savent nommer ce titre (`recoKeyOf`) : « Ne plus me proposer » s'offre. */
  dismissable?: boolean;
  /** Un filtre de plateformes est actif (recommandation) : « Toutes les plateformes » suit. */
  providerFilterActive?: boolean;
}

/** Les lignes dont le nom n'est pas celui du geste. */
const NAMES: Partial<Record<SheetActionKind, string>> = {
  watchlist: "cards:sheet.watchlist",
  favorite: "cards:sheet.favorite",
  watched: "cards:sheet.watched",
  details: "cards:sheet.details",
};

const named = (entry: Omit<SheetActionEntry, "nameKey">): SheetActionEntry => ({ ...entry, nameKey: NAMES[entry.kind] ?? entry.labelKey });

/**
 * La clé d'un titre pour les recommandations (`movie:603`, `tv:1396`), tirée de
 * l'identité de sa note ; un épisode y est sa série. `null` : titre inconnu de TMDB.
 */
export function recoKeyOf(identity: { mediaType: string; tmdbId: number } | null | undefined): string | null {
  if (!identity || identity.tmdbId <= 0) return null;
  return `${identity.mediaType === "movie" ? "movie" : "tv"}:${identity.tmdbId}`;
}

export function sheetActionEntries(input: SheetActionsInput): SheetActionEntry[] {
  const rows: SheetActionEntry[] = cardActionEntries(input.overlay, input.states).map((entry) =>
    named({ kind: entry.kind, labelKey: `cards:${entry.labelKey}`, active: entry.active, origin: "model" }),
  );
  if (input.inLibrary && !rows.some((row) => row.kind === "details")) {
    const dismiss = rows.findIndex((row) => row.kind === "dismiss");
    rows.splice(dismiss === -1 ? rows.length : dismiss, 0, named({ kind: "details", labelKey: "cards:moreInfo", origin: "salon" }));
  }
  if (input.dismissable && !rows.some((row) => row.kind === "dismiss")) {
    rows.push(named({ kind: "dismiss", labelKey: "cards:dismiss", origin: "salon" }));
  }
  if (input.overlay.variant === "reco" && input.providerFilterActive) {
    rows.push(named({ kind: "providersAll", labelKey: "reco:providersAll", origin: "salon" }));
  }
  return rows;
}
