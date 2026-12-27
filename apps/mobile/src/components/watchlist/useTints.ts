/** Les couleurs des affiches montrées, pour leur ruban : ce que le moteur en sait, puis ce qu'il en apprend. */
import { useCallback, useEffect, useMemo, useRef, useState } from "react";
import { askOrRefuse } from "@tentacle-tv/api-client";
import type { TitleTile } from "@tentacle-tv/core/generated/TitleTile";
import { useToneLearner } from "@/components/catalog/useToneLearner";

export function useTints(tiles: readonly TitleTile[]): ReadonlyMap<string, readonly string[]> {
  const [known, setKnown] = useState<ReadonlyMap<string, readonly string[]>>(new Map());
  const [wants, setWants] = useState<string[]>([]);
  const has = useRef(known);
  useEffect(() => { has.current = known; }, [known]);
  const urls = useMemo(() => tiles.flatMap((tile) => (tile.poster ? [tile.poster] : [])), [tiles]);
  const read = useCallback(() => {
    const missing = urls.filter((url) => !has.current.has(url));
    if (missing.length === 0) return;
    askOrRefuse({ domain: "appearance", type: "pictures", urls: missing }).then((pictures) => {
      const found = pictures.filter((one) => one.tone);
      if (found.length > 0) setKnown((was) => new Map([...was, ...found.map((one) => [one.url, one.tone!.tints] as const)]));
      setWants(pictures.filter((one) => one.wanted).map((one) => one.url));
    }).catch(() => undefined);
  }, [urls]);
  useEffect(() => { read(); }, [read]);
  useToneLearner(wants.length > 0 ? wants.join() : null, wants, read);
  return known;
}
