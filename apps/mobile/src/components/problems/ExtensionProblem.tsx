import { memo, useMemo } from "react";
import { useCoreQuery } from "@tentacle-tv/api-client";
import type { ExtensionTrouble } from "@tentacle-tv/core/generated/ExtensionTrouble";
import type { ProblemActionKey } from "@tentacle-tv/core/generated/ProblemActionKey";
import { crashProblem } from "@/problems/crash";
import { ProblemState } from "./ProblemState";

interface Props {
  /**
   * `crashed` : la page de l'extension a planté (pont, processus de rendu) ;
   * `missing` : l'extension n'est plus active ; `load` : son code n'a pas pu
   * être chargé (l'erreur dit pourquoi).
   */
  kind: "crashed" | "missing" | "load";
  error?: unknown;
  /** Le message brut du plantage, pour « Détails ». */
  detail?: string;
  onRetry?: () => void;
  /** Un écran empilé : « Retour » est offert, et passe par `onAction`. */
  canGoBack?: boolean;
  onAction?: (key: ProblemActionKey) => void;
}

function troubleOf({ kind, error, detail }: Pick<Props, "kind" | "error" | "detail">): ExtensionTrouble {
  if (kind === "missing") return { kind: "missing" };
  if (kind === "crashed") return { kind: "crashed", detail: detail ?? "" };
  return { kind: "unloaded", message: error instanceof Error ? error.message : String(error ?? "") };
}

/**
 * Une page d'extension qui ne s'affiche pas — le modèle commun, comme toute
 * page : « Cette extension ne s'affiche pas », pourquoi (plantage, désactivée,
 * serveur muet), Réessayer quand c'est possible, et le message brut replié.
 * Le moteur choisit la cause et les gestes ; sans lui, les mots du plantage.
 */
export const ExtensionProblem = memo(function ExtensionProblem({ kind, error, detail, onRetry, canGoBack = false, onAction }: Props) {
  const trouble = useMemo(() => troubleOf({ kind, error, detail }), [kind, error, detail]);
  const { data, status } = useCoreQuery({ domain: "playback", type: "extensionProblem", trouble, canGoBack });
  const model = useMemo(
    () => data ?? (status === "refused" ? crashProblem(error ?? detail ?? kind, canGoBack) : null),
    [data, status, error, detail, kind, canGoBack],
  );
  if (!model) return null;
  return <ProblemState model={model} onAction={(key) => (key === "retry" ? onRetry?.() : onAction?.(key))} />;
});
