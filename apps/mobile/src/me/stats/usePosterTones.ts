/** La couleur de chaque affiche (par son adresse), dite par le moteur : il la connaît déjà, ou l'apprend de quelques pixels, deux affiches à la fois. */
import { useEffect, useState } from "react";
import { askCore, whenCoreDoorSettled } from "@tentacle-tv/api-client";
import { picturePixels } from "@/core/picturePixels";

const SIDE = 64;
const AT_ONCE = 2;

export function usePosterTones(urls: readonly string[]): ReadonlyMap<string, string> {
  const [tones, setTones] = useState<ReadonlyMap<string, string>>(new Map());
  const asked = urls.join("\n");
  useEffect(() => {
    let gone = false;
    const all = asked === "" ? [] : asked.split("\n");
    const found = new Map<string, string>();
    const learn = async () => {
      const door = await whenCoreDoorSettled();
      if (!door || all.length === 0) return;
      const known = await askCore(door, { domain: "appearance", type: "pictures", urls: all });
      if (!known.ok || gone) return;
      const missing: string[] = [];
      known.data.forEach((picture, i) => {
        const tint = picture.tone?.tints[0];
        if (tint) found.set(all[i], tint);
        else if (picture.wanted) missing.push(all[i]);
      });
      setTones(new Map(found));
      const next = async (): Promise<void> => {
        const url = missing.shift();
        if (!url || gone) return;
        const pixels = await picturePixels(url, SIDE).catch(() => "");
        const learnt = await askCore(door, { domain: "appearance", type: "learn", url, pixels, width: 64, height: 64 });
        const tint = learnt.ok ? learnt.data.tone?.tints[0] : undefined;
        if (tint) found.set(url, tint);
        await next();
      };
      await Promise.all(Array.from({ length: AT_ONCE }, next));
      if (!gone) setTones(new Map(found));
    };
    void learn();
    return () => { gone = true; };
  }, [asked]);
  return tones;
}
