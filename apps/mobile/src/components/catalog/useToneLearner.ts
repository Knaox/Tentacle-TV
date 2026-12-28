/**
 * LES COULEURS QUI MANQUENT : le moteur dit quelles affiches il n'a jamais lues (`wants`), l'app lui en prête les pixels,
 * quelques-unes à la fois, derrière l'écran, celles qu'on regarde d'abord. De temps en temps, l'ordre se redemande : le mur
 * se range par vagues. Tout s'arrête quand la page n'est plus devant, et reprend où il en était.
 */
import { useEffect, useRef } from "react";
import { AppState } from "react-native";
import { PIXELS_SIDE } from "@tentacle-tv/core-native";
import { askOrRefuse, useCoreScreenActive } from "@tentacle-tv/api-client";
import { picturePixels } from "@/core/picturePixels";

/** Les images lues ensemble : l'écran garde ses connexions. */
const TOGETHER = 4;
/** Au moins ce temps entre deux vagues : le mur ne frémit pas à chaque affiche. */
const PACE_MS = 1600;
const SIDE = 96;

async function learn(url: string): Promise<void> {
  let pixels = "";
  try {
    pixels = await picturePixels(url, SIDE);
  } catch {
    // Illisible : des pixels vides le disent au moteur, qui n'y revient qu'au prochain lancement.
  }
  await askOrRefuse({ domain: "appearance", type: "learn", url, pixels, width: PIXELS_SIDE, height: PIXELS_SIDE }).catch(() => undefined);
}

/** L'app est derrière : on ne lit plus rien, et on reprend à son retour. */
function whenInFront(): Promise<void> {
  if (AppState.currentState === "active") return Promise.resolve();
  return new Promise((resolve) => {
    const watch = AppState.addEventListener("change", (state) => {
      if (state !== "active") return;
      watch.remove();
      resolve();
    });
  });
}

/**
 * `run` : le mur dont ce sont les affiches ; en changer relance la lecture sur `wants`. `null` : rien à lire. `missing` : ce qui
 * manque ENCORE, redemandé juste avant de lire (une réponse gardée dit ce qui manquait quand elle est arrivée).
 */
export function useToneLearner(
  run: string | null, wants: readonly string[], onWave: () => unknown, missing?: () => Promise<readonly string[]>,
): void {
  const active = useCoreScreenActive();
  const latest = useRef({ wants, onWave, missing });
  useEffect(() => { latest.current = { wants, onWave, missing }; }, [wants, onWave, missing]);
  useEffect(() => {
    if (!active || run === null) return undefined;
    let stopped = false;
    let told = Date.now();
    void (async () => {
      const { wants: said, missing: ask } = latest.current;
      if (said.length === 0) return;
      const unread = ask ? await ask().catch(() => said) : said;
      if (stopped) return;
      for (let at = 0; at < unread.length; at += TOGETHER) {
        await whenInFront();
        if (stopped) return;
        await Promise.all(unread.slice(at, at + TOGETHER).map(learn));
        if (stopped) return;
        if (Date.now() - told >= PACE_MS) {
          told = Date.now();
          latest.current.onWave();
        }
      }
      latest.current.onWave();
    })();
    return () => { stopped = true; };
  }, [active, run]);
}
