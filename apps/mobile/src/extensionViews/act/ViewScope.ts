/** Ce que tout nœud d'une vue peut lire : son extension, ses gestes, son état. Stable tant que la vue est ouverte. */
import { createContext, useContext } from "react";
import type { ViewAction, ViewDocument, ViewState, ViewValue } from "../types";
import { usePane, type PaneStore } from "../view/paneStore";
import { isOffer } from "./offers";
import type { Seed } from "./seeds";

export interface ActOptions {
  /** La place du geste dans la vue : ce qui dit « en cours », ce qui se rend si l'extension refuse. */
  at?: string;
  /** Ce que l'utilisateur a saisi. */
  values?: Record<string, ViewValue>;
  /** Les éléments choisis d'un geste groupé. */
  ids?: string[];
  /** L'élément touché, et le titre qu'il montre : la vue qu'il ouvre part de lui. */
  from?: { seed: Seed; subject: string | null };
}

export interface ViewScope {
  pluginId: string;
  /** Où vit la vue : une page, une feuille, un emplacement de l'app. */
  place: "page" | "sheet" | "slot";
  pane: PaneStore;
  act: (action: ViewAction, options?: ActOptions) => void;
  /** Le doigt se pose sur un élément : la vue qu'il ouvre se lit déjà, et la page qui s'ouvre la trouve prête. */
  aim: (open: ViewAction | null, picture?: string) => void;
  restate: (set: ViewState, values?: Record<string, ViewValue>) => void;
  /** La vue entière, telle que montrée. */
  latest: () => ViewDocument | null;
  /** Un état voisin déjà lu, et comment le lire d'avance (`useView`). */
  peek: (set: ViewState) => ViewDocument | null;
  alias: (set: ViewState) => void;
  warm: (set: ViewState) => void;
  /** La page suivante d'une collection. */
  more: (at: string, next: NonNullable<Extract<ViewDocument["body"][number], { kind: "list" }>["more"]>, kind: "list" | "grid") => void;
}

const Context = createContext<ViewScope | null>(null);
export const ViewScopeProvider = Context.Provider;

export function useViewScope(): ViewScope {
  const scope = useContext(Context);
  if (!scope) throw new Error("Un nœud d'extension se dessine dans sa vue.");
  return scope;
}

export const runKey = (at: string | undefined, id: string): string => `${at ?? ""}/${id}`;

export function useRunning(at: string | undefined, id: string): boolean {
  const { pane } = useViewScope();
  const key = runKey(at, id);
  return usePane(pane, (now) => now.running.has(key));
}

/** Ce que l'extension offre dépend de ce qu'elle dira : tant qu'on ne montre que ce qu'on en savait, l'offre attend. */
export function useUnsure(action: ViewAction): boolean {
  const { pane } = useViewScope();
  const fresh = usePane(pane, (now) => now.fresh);
  return !fresh && isOffer(action);
}

/** La valeur montrée d'une clé de l'état : celle qu'on vient de choisir, sans attendre la réponse. */
export function useWanted(param: string, served: string | null): string | null {
  const { pane } = useViewScope();
  return usePane(pane, (now) => (now.wanted && param in now.wanted ? now.wanted[param] : served));
}

/** Déplié ou replié : le choix de l'utilisateur, sinon celui de la vue. */
export function useFold(at: string, served: boolean): [boolean, () => void] {
  const { pane } = useViewScope();
  const open = usePane(pane, (now) => now.open[at] ?? served);
  return [open, () => pane.set({ open: { ...pane.get().open, [at]: !open } })];
}
