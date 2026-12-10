/**
 * Les vignettes de la barre de progression, lues et MESURÉES.
 *
 * Ce service ne décide rien : il rapporte, pour chaque vignette de la seconde
 * moitié du média, ce que mesure `tailAnalysis/tailCells.ts` (noir, saturation,
 * rangées de texte, fond uni). C'est l'analyse de fin de média qui en tire le
 * générique et ses scènes.
 *
 * # Pourquoi les vignettes, et pas la vidéo
 *
 * Le travail coûteux — décoder le film — a DÉJÀ été payé une fois pour toutes
 * par la tâche « Générer des images Trickplay » de Jellyfin. On relit des JPEG
 * qui sont sur son disque : aucun transcodage, aucun accès aux fichiers médias.
 * Mesuré sur « Spider-Man : No Way Home » (148 min) : trois planches, 2,45 Mo,
 * 31 ms de réseau et 430 ms de décodage — une fois par média.
 *
 * # La seconde moitié, et pourquoi 50 %
 *
 * Un générique de fin ne commence jamais avant la moitié d'un média — c'est la
 * même borne que les marqueurs de fournisseur. Les crédits illustrés et les
 * scènes mi-génériques qui précèdent le défilement se lisent jusqu'à six minutes
 * avant lui : 60 % ne les couvrait pas toujours sur un épisode. Ce qui précède
 * n'est pas lu : l'intro et le résumé sont déjà bien vus par les greffons.
 *
 * ⚠️ Le backend NE DÉPEND PAS de `@tentacle-tv/shared` (tsc CommonJS, image
 * Docker sans packages/) : les quelques lignes de calcul tuile ↔ temps sont
 * recopiées ici plutôt qu'importées de `utils/trickplay.ts`.
 */

import { decode } from "jpeg-js";
import { measureCell, type ThumbnailMeasure } from "./tailAnalysis/tailCells";
import { jellyfinAuthHeaders } from "./jellyfinAuth";
import { forLog } from "../utils/logSafe";

/** Ce que Jellyfin publie par (source, largeur) dans le champ `Trickplay`. */
export interface TrickplayInfo {
  Width: number;
  Height: number;
  TileWidth: number;
  TileHeight: number;
  ThumbnailCount: number;
  /** Millisecondes entre deux vignettes. */
  Interval: number;
}

/** `{ [mediaSourceId]: { [largeur]: TrickplayInfo } }` */
export type TrickplayManifest = Record<string, Record<string, TrickplayInfo> | undefined>;

/** La part du média à partir de laquelle on regarde. */
const FROM_RATIO = 0.5;
/** Au-delà, on s'arrête et on le DIT — jamais une troncature silencieuse. */
const MAX_TILES = 12;
const FETCH_TIMEOUT_MS = 20_000;

/** La largeur la plus proche de 320, sur la source demandée à défaut la première. */
export function pickTrickplay(
  manifest: TrickplayManifest | null | undefined,
  mediaSourceId?: string,
): { width: number; info: TrickplayInfo } | null {
  if (!manifest) return null;
  const sourceIds = Object.keys(manifest);
  if (sourceIds.length === 0) return null;
  const sourceId = mediaSourceId && manifest[mediaSourceId] ? mediaSourceId : sourceIds[0];
  const widths = manifest[sourceId];
  if (!widths) return null;

  let best: { width: number; info: TrickplayInfo } | null = null;
  for (const [key, info] of Object.entries(widths)) {
    const width = Number(key);
    if (!Number.isFinite(width) || width <= 0) continue;
    if (!info || info.TileWidth <= 0 || info.TileHeight <= 0 || info.Interval <= 0) continue;
    if (best === null || Math.abs(width - 320) < Math.abs(best.width - 320)) {
      best = { width, info };
    }
  }
  return best;
}

/**
 * Les planches à lire pour couvrir la fin du média.
 *
 * `last` est INCLUSIF. `null` quand il n'y a rien à lire — média trop court,
 * manifeste incohérent.
 */
export function tileRange(
  info: TrickplayInfo,
  runtimeMs: number,
): { first: number; last: number; truncated: boolean } | null {
  const perTile = info.TileWidth * info.TileHeight;
  if (perTile <= 0 || info.ThumbnailCount <= 0 || runtimeMs <= 0) return null;

  const firstFrame = Math.floor((runtimeMs * FROM_RATIO) / info.Interval);
  // La dernière vignette qui existe VRAIMENT : le manifeste fait foi, et les
  // cellules au-delà sont du noir de remplissage (mesuré).
  const lastFrame = Math.min(
    info.ThumbnailCount - 1,
    Math.floor((runtimeMs - 1) / info.Interval),
  );
  if (lastFrame < firstFrame) return null;

  const first = Math.floor(firstFrame / perTile);
  const wanted = Math.floor(lastFrame / perTile);
  const last = Math.min(wanted, first + MAX_TILES - 1);
  return { first, last, truncated: last < wanted };
}

/** Mesure les cellules d'une planche décodée (voir `tailAnalysis/tailCells.ts`). */
export function sampleTile(
  pixels: Uint8Array | Uint8ClampedArray,
  imageWidth: number,
  imageHeight: number,
  info: TrickplayInfo,
  tileIndex: number,
  lastFrame: number,
): ThumbnailMeasure[] {
  const perTile = info.TileWidth * info.TileHeight;
  const out: ThumbnailMeasure[] = [];
  for (let cell = 0; cell < perTile; cell++) {
    const frame = tileIndex * perTile + cell;
    if (frame > lastFrame) break;
    const originX = (cell % info.TileWidth) * info.Width;
    const originY = Math.floor(cell / info.TileWidth) * info.Height;
    // Une planche incomplète (dernière du média) : la cellule n'existe pas.
    if (originX + info.Width > imageWidth || originY + info.Height > imageHeight) break;
    out.push(measureCell(pixels, imageWidth, originX, originY, info.Width, info.Height, frame * info.Interval));
  }
  return out;
}

async function fetchTile(url: string, apiKey: string): Promise<Buffer | null> {
  try {
    const res = await fetch(url, {
      headers: jellyfinAuthHeaders(apiKey),
      signal: AbortSignal.timeout(FETCH_TIMEOUT_MS),
    });
    if (!res.ok) return null;
    return Buffer.from(await res.arrayBuffer());
  } catch {
    return null;
  }
}

export interface FrameCollectRequest {
  itemId: string;
  manifest: TrickplayManifest | null | undefined;
  mediaSourceId?: string;
  runtimeMs: number;
  jellyfinUrl: string;
  apiKey: string;
}

export interface FrameCollectResult {
  samples: ThumbnailMeasure[];
  /** Le pas de la grille des vignettes (ms) ; 0 quand rien n'a pu être lu. */
  intervalMs: number;
}

/**
 * Les mesures de la seconde moitié, ou une liste VIDE quand on n'a rien pu lire.
 *
 * Vide et non `null` : l'appelant n'a pas à distinguer « pas de trickplay » de
 * « planche illisible » — dans les deux cas l'image ne dit rien, et l'analyse
 * s'en tient à l'audio et aux fournisseurs.
 *
 * L'intervalle du manifeste voyage avec les mesures : c'est la grille sur
 * laquelle l'analyse recale les bords des scènes.
 */
export async function collectFrameSamples(request: FrameCollectRequest): Promise<FrameCollectResult> {
  const picked = pickTrickplay(request.manifest, request.mediaSourceId);
  if (!picked) return { samples: [], intervalMs: 0 };
  const range = tileRange(picked.info, request.runtimeMs);
  if (!range) return { samples: [], intervalMs: 0 };
  if (range.truncated) {
    console.info(
      `[segments] ${forLog(request.itemId)} : analyse bornée à ${String(MAX_TILES)} planches` +
        ` — la fin du média n'est pas entièrement lue`,
    );
  }

  const lastFrame = Math.min(
    picked.info.ThumbnailCount - 1,
    Math.floor((request.runtimeMs - 1) / picked.info.Interval),
  );
  // L'identifiant encodé ne sort pas de son segment de chemin chez Jellyfin.
  const base = `${request.jellyfinUrl}/Videos/${encodeURIComponent(request.itemId)}/Trickplay/${String(picked.width)}`;
  const samples: ThumbnailMeasure[] = [];

  for (let tile = range.first; tile <= range.last; tile++) {
    // En série, à dessein : trois planches lues d'un coup n'iraient pas plus
    // vite (le décodage est le poste coûteux) et taperaient le serveur en rafale.
    const raw = await fetchTile(`${base}/${String(tile)}.jpg`, request.apiKey);
    if (raw === null) {
      console.warn(`[segments] ${forLog(request.itemId)} : planche ${String(tile)} illisible`);
      continue;
    }
    try {
      const image = decode(raw, { useTArray: true });
      samples.push(
        ...sampleTile(image.data, image.width, image.height, picked.info, tile, lastFrame),
      );
    } catch {
      console.warn(`[segments] ${forLog(request.itemId)} : planche ${String(tile)} indécodable`);
    }
    // Une planche de 3200 × 1800 pixels décodée pèse ~23 Mo. Elle est relâchée
    // à chaque tour : `samples` ne retient que quatre nombres par vignette.
  }
  return { samples, intervalMs: picked.info.Interval };
}
