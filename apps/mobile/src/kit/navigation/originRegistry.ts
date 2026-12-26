/**
 * D'où part l'image, et où elle revient. Chaque `<Origin>` monté s'inscrit ici ; le doigt posé dessus le
 * désigne. La pile lui demande sa place au moment d'ouvrir, puis au moment de refermer : même si la rangée
 * a changé entre-temps, l'image retrouve SA carte.
 */
import type { ImageSource } from "expo-image";
import type { Rect, Stage } from "./zoomGeometry";
import { isReachable } from "./zoomGeometry";

/** Une adresse, ou une image embarquée. */
export type OriginImage = string | number | ImageSource;

export interface OriginHandle {
  /** Unique par montage. */
  uid: number;
  /** Ce qu'il montre : `media:<id>`, `album:<id>`… Deux rangées peuvent montrer le même titre. */
  id: string | null;
  /** L'écran (l'onglet) où il vit : on ne revient jamais vers une carte d'un onglet caché. */
  scope: string | null;
  image: OriginImage | null;
  radius: number;
  measure: () => Rect | null;
  setHidden: (hidden: boolean) => void;
}

/** Au-delà, le doigt posé sur une image n'explique plus l'écran qui s'ouvre. */
export const TOUCH_MEMORY_MS = 1200;

export class OriginRegistry {
  private readonly handles = new Map<number, OriginHandle>();
  private touched: { uid: number; at: number } | null = null;
  private nextUid = 1;

  claimUid(): number {
    return this.nextUid++;
  }

  add(handle: OriginHandle): () => void {
    this.handles.set(handle.uid, handle);
    return () => {
      if (this.handles.get(handle.uid) === handle) this.handles.delete(handle.uid);
    };
  }

  touch(uid: number, now: number): void {
    this.touched = { uid, at: now };
  }

  /** Désigne une image par son nom, comme si le doigt s'y était posé. */
  touchNamed(id: string, now: number): void {
    const handle = [...this.handles.values()].find((h) => h.id === id);
    if (handle) this.touch(handle.uid, now);
  }

  /**
   * L'image d'où part l'écran `id`. D'abord celle qu'on vient de toucher si c'est la sienne ; sinon, une
   * qui le montre à l'écran (« Voir la fiche » dans une feuille) ; sinon, l'image touchée à l'instant.
   */
  departure(id: string | null, scope: string | null, stage: Stage, now: number): { origin: OriginHandle; rect: Rect } | null {
    const touched = this.touched ? this.handles.get(this.touched.uid) : undefined;
    const fresh = this.touched !== null && now - this.touched.at < TOUCH_MEMORY_MS;
    const inScope = (h: OriginHandle) => scope === null || h.scope === scope;
    const named = id === null ? [] : [...this.handles.values()].filter((h) => h.id === id && inScope(h));
    const candidates = [
      ...(touched && id !== null && touched.id === id ? [touched] : []),
      ...named,
      ...(touched && fresh && (id === null || touched.id === null) ? [touched] : []),
    ];
    return this.firstReachable(candidates, stage);
  }

  /** Où ranger l'image : la carte d'où elle est partie, sinon une autre qui montre la même chose. */
  arrival(from: { uid: number; id: string | null; scope: string | null } | null, scope: string | null, id: string | null, stage: Stage) {
    const same = from ? this.handles.get(from.uid) : undefined;
    const usable = same && (scope === null || same.scope === scope) ? [same] : [];
    const twins = id === null ? [] : [...this.handles.values()].filter((h) => h.id === id && (scope === null || h.scope === scope));
    return this.firstReachable([...usable, ...twins], stage);
  }

  get(uid: number): OriginHandle | undefined {
    return this.handles.get(uid);
  }

  private firstReachable(candidates: readonly OriginHandle[], stage: Stage): { origin: OriginHandle; rect: Rect } | null {
    for (const origin of candidates) {
      const rect = origin.measure();
      if (isReachable(rect, stage)) return { origin, rect };
    }
    return null;
  }
}

export const origins = new OriginRegistry();
