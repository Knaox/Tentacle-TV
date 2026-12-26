/**
 * LES COULEURS QUI MANQUENT : le moteur dit quelles affiches il n'a jamais lues (`wants`), l'app lui en prête les pixels,
 * quelques-unes à la fois, derrière l'écran, celles qu'on regarde d'abord. De temps en temps, l'ordre se redemande : le mur
 * se range par vagues. Tout s'arrête quand la page n'est plus devant, et reprend où il en était.
 */
import { useEffect, useRef } from "react";
import { AppState } from "react-native";
import { Image } from "expo-image";
import { readPixels, PIXELS_SIDE } from "@tentacle-tv/core-native";
import { askOrRefuse, useCoreScreenActive } from "@tentacle-tv/api-client";

/** Les images lues ensemble : l'écran garde ses connexions. */
const TOGETHER = 4;
/** Au moins ce temps entre deux vagues : le mur ne frémit pas à chaque affiche. */
const PACE_MS = 1600;
const LOADED = { maxWidth: 96, maxHeight: 96 };

async function learn(url: string): Promise<void> {
  let pixels = "";
  try {
    pixels = await readPixels(await Image.loadAsync({ uri: url }, LOADED));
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

/** `run` : le mur dont ce sont les affiches ; en changer relance la lecture sur `wants`. `null` : rien à lire. */
export function useToneLearner(run: string | null, wants: readonly string[], onWave: () => void): void {
  const active = useCoreScreenActive();
  const latest = useRef({ wants, onWave });
  useEffect(() => { latest.current = { wants, onWave }; }, [wants, onWave]);
  useEffect(() => {
    if (!active || run === null) return undefined;
    let stopped = false;
    let told = Date.now();
    const missing = latest.current.wants;
    void (async () => {
      for (let at = 0; at < missing.length; at += TOGETHER) {
        await whenInFront();
        if (stopped) return;
        await Promise.all(missing.slice(at, at + TOGETHER).map(learn));
        if (stopped) return;
        if (Date.now() - told >= PACE_MS) {
          told = Date.now();
          latest.current.onWave();
        }
      }
      if (missing.length > 0) latest.current.onWave();
    })();
    return () => { stopped = true; };
  }, [active, run]);
}
