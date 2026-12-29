/**
 * Octave mobile — IMPORTER un lien ou une liste collée : le moteur le mène au bout (`octave.import` › `follow`) et dit chaque étape
 * (`octave.importChanged`). La feuille peut se fermer, Octave aussi : rouverte, elle montre où il en est.
 */
import { useCallback, useEffect, useState } from "react";
import { useCoreEvent, useCoreFeature } from "@tentacle-tv/api-client";
import type { ImportUserInput } from "@tentacle-tv/core/generated/octave/ImportUserInput";
import type { ImportView } from "@tentacle-tv/core/generated/octave/ImportView";
import type { PastedImport } from "@tentacle-tv/core/generated/octave/PastedImport";
import { octaveAsk } from "../../gestures/octaveAsk";

export interface LinkImport {
  /** Le serveur sait importer : sinon, aucune entrée. */
  available: boolean;
  /** L'extension prendra-t-elle les titres absents de la bibliothèque ? */
  takesAbsent: boolean;
  /** Où en est l'import ; `null` : aucun. */
  view: ImportView | null;
  start: (input: ImportUserInput) => void;
  /** Le bilan est lu : la feuille repart de rien. */
  reset: () => void;
}

export function useLinkImport(): LinkImport {
  const available = useCoreFeature("octave.playlistImport");
  const [view, setView] = useState<ImportView | null>(null);
  const [takesAbsent, setTakesAbsent] = useState(false);
  useCoreEvent("octave", "importChanged", (event) => setView(event.view));
  useEffect(() => {
    if (!available) return undefined;
    let shown = true;
    void octaveAsk({ type: "import", op: "state" }).then((told) => {
      if (!shown || !told) return;
      setTakesAbsent(told.takesAbsent);
      setView(told.view);
    });
    return () => { shown = false; };
  }, [available]);
  const start = useCallback((input: ImportUserInput) => void octaveAsk({ type: "import", op: "follow", input, name: null }), []);
  const reset = useCallback(() => {
    setView(null);
    void octaveAsk({ type: "import", op: "forget" });
  }, []);
  return { available, takesAbsent, view, start, reset };
}

const EMPTY: PastedImport = { kind: "empty" };

/** Ce que le moteur comprend d'un collage. */
export const pastedOf = async (raw: string): Promise<PastedImport> => (await octaveAsk({ type: "import", op: "pasted", raw, extensionSources: [] }))?.pasted ?? EMPTY;

/** Le même, pour ce qui est dans le champ ; la réponse d'avant reste le temps d'une nouvelle. */
export function usePasted(text: string): PastedImport {
  const [pasted, setPasted] = useState(EMPTY);
  useEffect(() => {
    let shown = true;
    if (text.trim() === "") setPasted(EMPTY);
    else void pastedOf(text).then((told) => { if (shown) setPasted(told); });
    return () => { shown = false; };
  }, [text]);
  return pasted;
}
