import { AppState, NativeModules } from "react-native";
import { bootIntroGate } from "@tentacle-tv/brand-intro-native";
import {
  LAUNCH_GUARD_KEY,
  LAUNCH_SETTLED_MS,
  beginLaunch,
  bootIntroOutcome,
  endLaunch,
  parseLaunchRecord,
  reachStage,
  type LaunchRecord,
} from "@tentacle-tv/tv-core/boot";
import { setSoberLaunch } from "../../redesign/motion/calm";
import { IS_TVOS, tvStorage } from "../../storage/RNStorageAdapter";

/**
 * Le lancement sobre, branché (la règle et son histoire : tv-core `boot/launchGuard`). Au chargement du module, avant
 * tout rendu : la note du lancement d'avant est relue, celle de celui-ci écrite. Puis elle suit l'ouverture
 * (`bootIntroGate`) — première page posée, page seule à l'écran — et s'efface dix secondes plus tard, ou quand l'app
 * passe en arrière-plan : elle est alors quittée, pas tombée.
 *
 * tvOS relit et écrit son stockage aussitôt. Android TV le précharge : la note vient avec lui, avant l'app (`App.tsx`
 * attend le même préchargement) ; seule l'ouverture, plus pressée, ne l'attend qu'un instant (`soberLaunchKnown`).
 *
 * Jamais en développement : un rechargement du JavaScript, un banc qui tue l'app y passeraient pour des chutes.
 */

/** Ce que l'ouverture attend au plus la réponse d'un stockage lent. */
const KNOWN_WITHIN_MS = 250;

const TV_VERSION: string = require("../../../../../versions.json").tv ?? "0.0.0";

/** La version installée. Deux envois du même numéro sont deux versions : l'app change de dossier à chaque mise à jour (Apple TV). */
function installedBuild(): string {
  const source = NativeModules.SourceCode as { scriptURL?: string; getConstants?: () => { scriptURL?: string } } | undefined;
  const url = source?.getConstants?.().scriptURL ?? source?.scriptURL ?? "";
  const folder = /\/([0-9a-f-]{36})\/[^/]+\.app\//i.exec(url)?.[1];
  return folder ? `${TV_VERSION} ${folder}` : TV_VERSION;
}

let record: LaunchRecord | null = null;

function keep(next: LaunchRecord): void {
  if (next === record) return;
  record = next;
  tvStorage.setItem(LAUNCH_GUARD_KEY, JSON.stringify(next));
}

function open(): boolean {
  const launch = beginLaunch(parseLaunchRecord(tvStorage.getItem(LAUNCH_GUARD_KEY)), installedBuild(), Date.now());
  keep(launch);
  setSoberLaunch(launch.sober);
  follow();
  return launch.sober;
}

/** Suit le lancement jusqu'à ce qu'il soit réussi, ou quitté. */
function follow(): void {
  let settle: ReturnType<typeof setTimeout> | null = null;
  const done = () => {
    if (settle) clearTimeout(settle);
    stopReport();
    background.remove();
    if (record) keep(endLaunch(record));
  };
  const look = () => {
    const { route, screens, blocked, playing } = bootIntroGate.snapshot();
    const posed = bootIntroOutcome({ route, screen: route === null ? null : screens[route] ?? null, blocked, heldMs: 0 }) === "go";
    if (!record || !posed) return;
    keep(reachStage(record, playing ? "firstPage" : "alive"));
    if (!playing) settle ??= setTimeout(done, LAUNCH_SETTLED_MS);
  };
  const stopReport = bootIntroGate.subscribe(look);
  const background = AppState.addEventListener("change", (state) => {
    if (state === "background") done();
  });
}

/** Ce lancement est-il sobre ? Connu aussitôt sur Apple TV ; un stockage trop lent : lancement normal. */
const known: Promise<boolean> = __DEV__
  ? Promise.resolve(false)
  : IS_TVOS
    ? Promise.resolve(open())
    : tvStorage.hydrate().then(open, () => false);

export function soberLaunchKnown(): Promise<boolean> {
  return Promise.race([known, new Promise<boolean>((resolve) => setTimeout(() => resolve(false), KNOWN_WITHIN_MS))]);
}
