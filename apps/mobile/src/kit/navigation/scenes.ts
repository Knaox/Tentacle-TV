/**
 * Ce que la pile montre pendant un changement, sans React : les écrans de l'état d'expo-router, plus
 * ceux qui n'y sont déjà plus mais n'ont pas fini de partir. Un écran qui se referme reste au-dessus le
 * temps de son retour ; un écran remplacé reste dessous le temps que le nouveau le couvre, et s'en va avec lui si le nouveau
 * se referme avant d'avoir fini.
 */

export interface SceneRoute {
  key: string;
  name: string;
}

/** `live` : dans l'état. `leaving` : se referme, au-dessus. `covered` : remplacé, attend dessous. */
export type SceneRole = "live" | "leaving" | "covered";

export interface Scene<R extends SceneRoute> {
  route: R;
  role: SceneRole;
}

export interface SceneChange {
  opening: string | null;
  /** L'écran ouvert prend la place d'un autre (`router.replace`) : pas une étape de plus. */
  replaces: boolean;
  closing: string | null;
}

export const STILL: SceneChange = { opening: null, replaces: false, closing: null };

/** Le premier écran de l'état qui n'est ni parti ni remplacé : celui qu'on regarde. */
export function topScene<R extends SceneRoute>(scenes: readonly Scene<R>[]): Scene<R> | undefined {
  return scenes.filter((s) => s.role === "live").at(-1);
}

export function reconcileScenes<R extends SceneRoute>(
  previous: readonly Scene<R>[],
  routes: readonly R[],
): { scenes: Scene<R>[]; change: SceneChange } {
  const live = routes.map((route): Scene<R> => ({ route, role: "live" }));
  const before = topScene(previous);
  const after = routes.at(-1);
  if (!before || !after) return { scenes: live, change: STILL };

  const staying = new Set(routes.map((r) => r.key));
  const wasLive = new Set(previous.filter((s) => s.role === "live").map((s) => s.route.key));
  const moved = before.route.key !== after.key;
  const opening = moved && !wasLive.has(after.key) ? after.key : null;
  const gone = moved && !staying.has(before.route.key);
  const closing = gone && opening === null ? before.route.key : null;

  /** Celui qui le couvrait est-il encore là pour le couvrir, puis le retirer ? Sinon l'écran remplacé resterait peint. */
  const stillCovered = (at: number) => {
    const over = previous.slice(at + 1).find((s) => s.role === "live");
    return opening !== null || (over !== undefined && staying.has(over.route.key));
  };

  const ghosts = previous.flatMap((s, at): Scene<R>[] => {
    if (staying.has(s.route.key)) return [];
    if (s.route.key === closing) return [{ route: s.route, role: "leaving" }];
    if (gone && s.route.key === before.route.key) return [{ route: s.route, role: "covered" }];
    if (s.role === "covered") return stillCovered(at) ? [s] : [];
    return s.role === "live" ? [] : [s];
  });

  // Un fantôme garde sa profondeur : juste au-dessus de ce qui était dessous lui.
  const scenes = [...live];
  for (const ghost of ghosts) {
    const at = previous.findIndex((s) => s.route.key === ghost.route.key);
    const below = previous.slice(0, at).reverse().find((s) => scenes.some((x) => x.route.key === s.route.key));
    const index = below ? scenes.findIndex((x) => x.route.key === below.route.key) + 1 : 0;
    scenes.splice(index, 0, ghost);
  }
  return { scenes, change: { opening, replaces: gone && opening !== null, closing } };
}

/** L'ouverture est finie : ce qu'elle a remplacé peut partir. La fermeture est finie : l'écran aussi. */
export function dropScenes<R extends SceneRoute>(scenes: readonly Scene<R>[], finished: string): Scene<R>[] {
  const at = scenes.findIndex((s) => s.route.key === finished);
  if (at < 0) return [...scenes];
  const opened = scenes[at].role === "live";
  return scenes.filter((s, i) => (opened ? !(s.role === "covered" && i < at) : i !== at));
}
