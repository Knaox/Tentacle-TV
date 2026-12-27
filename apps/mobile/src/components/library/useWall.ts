/**
 * LES TITRES D'UNE BIBLIOTHÈQUE, dans l'ordre de l'écran : la première page se montre, puis tout le reste arrive d'une seule
 * réponse. La couleur range la bibliothèque entière, et ce qu'elle apprend ensuite ne redemande que l'ordre ; un autre tri
 * se parcourt par ses repères (`marks`), qui veulent aussi tout savoir. Le reste refusé : la suite se lit en défilant.
 *
 * Jamais sous la main : page défilée ou doigt sur le ruban (`held`), rien ne bouge ; le rangement attend qu'on remonte.
 */
import { useCallback, useEffect, useMemo, useRef, useState } from "react";
import { askOrRefuse, useCoreEvent, useCorePages, useCoreQuery } from "@tentacle-tv/api-client";
import type { CardImageSizes } from "@tentacle-tv/core/generated/CardImageSizes";
import type { LibraryBrowseState } from "@tentacle-tv/core/generated/LibraryBrowseState";
import type { PlatformOption } from "@tentacle-tv/core/generated/PlatformOption";
import type { TitleTile } from "@tentacle-tv/core/generated/TitleTile";
import type { WallMark } from "@tentacle-tv/core/generated/WallMark";
import type { WallOrder } from "@tentacle-tv/core/generated/WallOrder";
import { useToneLearner } from "@/components/catalog/useToneLearner";
import { withTail } from "@/components/catalog/wallKeys";

const COLOR = "Color";
const NONE: TitleTile[] = [];
const NO_WANTS: string[] = [];
const NO_PLATFORMS: PlatformOption[] = [];
const NO_MARKS: WallMark[] = [];
const nothing = () => undefined;

export interface Wall {
  /** `loading` : rien à montrer encore ; `refused` : rien, et un refus (`code`). */
  status: "loading" | "ready" | "refused";
  code: string | null;
  tiles: readonly TitleTile[];
  total: number;
  /** « 20 h 18 » : la durée de tous ses films, une fois lue en entier. */
  time: string | null;
  platforms: readonly PlatformOption[];
  order: WallOrder | null;
  /** Rangé autrement que par couleur, et lu en entier : où l'ordre change de lettre, de décennie… */
  marks: readonly WallMark[];
  loadingMore: boolean;
  more: () => void;
  reload: () => Promise<unknown>;
  /** La main se pose ou s'en va : `held` vrai, plus rien ne bouge. */
  hold: (held: boolean) => void;
}

/**
 * `state` absent : on ne sait pas encore comment cette bibliothèque s'ouvre. `thrifty`, en économie de données : un autre tri
 * que la couleur se lit page après page, sans repères.
 */
export function useWall(libraryId: string, state: LibraryBrowseState | null, imageSizes: CardImageSizes, thrifty = false): Wall {
  const byColor = state?.sortBy === COLOR;
  const pages = useCorePages(
    (pageStart: number) => (state ? ({ domain: "library", type: "wall", libraryId, state, pageStart, imageSizes } as const) : null),
    { first: 0, next: (page) => (byColor ? null : page.nextStart) },
  );
  const first = pages.pages[0];
  // Filtrée par plateforme, la bibliothèque se lit déjà d'une seule page, large.
  const more = first !== undefined && first.nextStart !== null && (byColor || (!thrifty && state?.platformIds.length === 0));
  const whole = useCoreQuery(more && state ? { domain: "library", type: "wall", libraryId, state, whole: true, imageSizes } : null);
  // Un autre tri que la couleur ne montre le reste que COMPLET : sinon ses pages continuent.
  const rest = byColor || whole.data?.nextStart === null ? whole.data : undefined;
  const entire = more ? rest : first?.nextStart === null || byColor ? first : undefined;
  const wall = byColor ? (entire ?? first) : entire;

  // L'ordre appris depuis la réponse, et celui qu'on tient sous la main.
  const [learnt, setLearnt] = useState<{ of: object; order: WallOrder } | null>(null);
  const [kept, setKept] = useState<readonly string[] | null>(null);
  const held = useRef(false);
  const order = byColor && wall ? (learnt?.of === wall ? learnt.order : wall.order) : null;

  const known = useMemo(() => {
    const all = wall?.tiles ?? (byColor ? NONE : pages.pages.flatMap((page) => page.tiles));
    return new Map(all.map((tile) => [tile.key, tile]));
  }, [byColor, wall, pages.pages]);
  const fixed = useFixes(imageSizes, known);

  const wanted = order?.keys ?? null;
  const keys = useMemo(() => (kept && wanted ? withTail(kept, wanted) : wanted), [kept, wanted]);
  const tiles = useMemo(() => {
    const at = keys ?? [...known.keys()];
    return at.map((key) => fixed.get(key) ?? known.get(key)).filter((tile): tile is TitleTile => tile !== undefined);
  }, [keys, known, fixed]);

  const shown = useRef<readonly string[] | null>(null);
  useEffect(() => { shown.current = keys; }, [keys]);
  const hold = useCallback((now: boolean) => {
    if (held.current === now) return;
    held.current = now;
    setKept(now ? shown.current : null);
  }, []);
  // Une autre question : ce qu'on tenait ne la concerne plus.
  const asked = JSON.stringify([libraryId, state]);
  useEffect(() => { held.current = false; setKept(null); }, [asked]);

  const reorder = useCallback(() => {
    if (!state || !wall) return;
    askOrRefuse({ domain: "library", type: "wallOrder", libraryId, state })
      .then((next) => { if (next && next.keys.length === wall.tiles.length) setLearnt({ of: wall, order: next }); })
      .catch(() => undefined);
  }, [libraryId, state, wall]);
  // Les affiches de la première page se lisent sans attendre la dernière ; la bibliothèque arrivée, la suite se lit.
  useToneLearner(byColor && wall ? `${asked}:${entire ? "whole" : "first"}` : null, order?.wants ?? NO_WANTS, reorder);

  const base = more && whole.status !== "loading" ? whole : pages;
  return {
    status: tiles.length > 0 ? "ready" : pages.status,
    code: tiles.length > 0 ? null : base.code,
    tiles, order,
    marks: entire?.marks ?? NO_MARKS,
    total: (wall ?? first)?.total ?? 0,
    time: (entire ?? first)?.time ?? null,
    platforms: first?.platforms ?? NO_PLATFORMS,
    loadingMore: pages.loadingMore,
    more: more && whole.status !== "refused" && !whole.data ? nothing : pages.more,
    reload: base.reload,
    hold,
  };
}

/** Un geste change un titre du mur : sa tuile se relit, elle seule. */
function useFixes(imageSizes: CardImageSizes, known: ReadonlyMap<string, TitleTile>): ReadonlyMap<string, TitleTile> {
  const [fixes, setFixes] = useState<{ of: object; tiles: ReadonlyMap<string, TitleTile> }>({ of: known, tiles: known });
  useCoreEvent("library", "userData", (event) => {
    if (event.pending) return;
    const { itemId } = event;
    if (![...known.values()].some((tile) => tile.id === itemId)) return;
    askOrRefuse({ domain: "library", type: "wallTiles", ids: [itemId], imageSizes }).then(([fresh]) => {
      if (!fresh) return;
      setFixes((was) => {
        const next = new Map(was.of === known ? was.tiles : []);
        for (const [key, tile] of known) if (tile.id === itemId) next.set(key, { ...fresh, key });
        return { of: known, tiles: next };
      });
    }).catch(() => undefined);
  });
  return fixes.of === known ? fixes.tiles : known;
}
