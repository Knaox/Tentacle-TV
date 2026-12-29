import { useEffect } from "react";
import { usePathname } from "expo-router";
import { crashProblem } from "./crash";
import { noteProblem, setProblemScreen } from "./problemJournal";

interface ErrorUtilsLike {
  getGlobalHandler(): (error: unknown, isFatal?: boolean) => void;
  setGlobalHandler(handler: (error: unknown, isFatal?: boolean) => void): void;
}

let handlerInstalled = false;

/**
 * Une erreur JavaScript qui n'a été attrapée nulle part (une promesse d'un
 * geste, un minuteur) entre au journal avant que le gestionnaire de React
 * Native ne la traite comme avant. Rien ne change pour l'utilisateur : ce qui
 * se voit passe par les limites d'erreur des écrans.
 */
function installGlobalHandler(): void {
  const errorUtils = (globalThis as { ErrorUtils?: ErrorUtilsLike }).ErrorUtils;
  if (handlerInstalled || !errorUtils) return;
  handlerInstalled = true;
  const previous = errorUtils.getGlobalHandler();
  errorUtils.setGlobalHandler((error, isFatal) => {
    const model = crashProblem(error);
    noteProblem(isFatal ? model : { ...model, code: "screen/unknown" });
    previous(error, isFatal);
  });
}

/** L'écran courant, que le journal des erreurs note avec chaque message. Monté une fois, sous les fournisseurs. */
export function ProblemJournalBinding() {
  const pathname = usePathname();
  useEffect(installGlobalHandler, []);
  useEffect(() => setProblemScreen(pathname), [pathname]);
  return null;
}
