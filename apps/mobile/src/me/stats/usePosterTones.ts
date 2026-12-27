/** La couleur de l'affiche de chaque titre, dite par le moteur : il la connaît déjà, ou l'apprend de quelques pixels, deux affiches à la fois. */
import { useEffect, useState } from "react";
import { askCore, useJellyfinClient, whenCoreDoorSettled } from "@tentacle-tv/api-client";
import { picturePixels } from "@/core/picturePixels";

const SIDE = 64;
const AT_ONCE = 2;

export function usePosterTones(ids: readonly string[]): ReadonlyMap<string, string> {
  const client = useJellyfinClient();
  const [tones, setTones] = useState<ReadonlyMap<string, string>>(new Map());
  const asked = ids.join(",");
  useEffect(() => {
    let gone = false;
    const all = asked === "" ? [] : asked.split(",");
    const urlOf = (id: string) => client.getImageUrl(id, "Primary", { width: 96, quality: 60 });
    const found = new Map<string, string>();
    const learn = async () => {
      const door = await whenCoreDoorSettled();
      if (!door || all.length === 0) return;
      const known = await askCore(door, { domain: "appearance", type: "pictures", urls: all.map(urlOf) });
      if (!known.ok || gone) return;
      const missing: string[] = [];
      known.data.forEach((picture, i) => {
        const tint = picture.tone?.tints[0];
        if (tint) found.set(all[i], tint);
        else if (picture.wanted) missing.push(all[i]);
      });
      setTones(new Map(found));
      const next = async (): Promise<void> => {
        const id = missing.shift();
        if (!id || gone) return;
        const url = urlOf(id);
        const pixels = await picturePixels(url, SIDE).catch(() => "");
        const learnt = await askCore(door, { domain: "appearance", type: "learn", url, pixels, width: 64, height: 64 });
        const tint = learnt.ok ? learnt.data.tone?.tints[0] : undefined;
        if (tint) found.set(id, tint);
        await next();
      };
      await Promise.all(Array.from({ length: AT_ONCE }, next));
      if (!gone) setTones(new Map(found));
    };
    void learn();
    return () => { gone = true; };
  }, [asked, client]);
  return tones;
}
