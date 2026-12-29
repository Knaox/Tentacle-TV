/**
 * L'écran de plantage parle même quand le moteur est mort : ses mots sont ici, et ne lui demandent rien. Les mêmes que ceux du
 * moteur pour cette cause (`renderCrash`), vérifiés par `crash.test.ts`.
 */
import type { ProblemModel } from "@tentacle-tv/core/generated/ProblemModel";

const MESSAGE_MAX = 300;

/** Un message brut sans secret : la requête d'une adresse, un jeton, un en-tête s'en vont. */
export function cleanMessage(message: string): string {
  const flat = message
    .replace(/\?[^\s"']*/g, "?•••")
    .replace(/\b(bearer|basic)\s+\S+/gi, "$1 •••")
    .replace(/\b(\w*token|authorization|password|api_?key)(\s*[:=]\s*)("[^"]*"|[^\s,;]+)/gi, "$1$2•••")
    .replace(/\s+/g, " ")
    .trim();
  return flat.length > MESSAGE_MAX ? `${flat.slice(0, MESSAGE_MAX - 3)}…` : flat;
}

const messageOf = (error: unknown): string => (error instanceof Error ? `${error.name}: ${error.message}` : String(error));

/** Cet écran n'a pas pu se dessiner. `canGoBack` : un écran d'avant existe. */
export function crashProblem(error: unknown, canGoBack = true): ProblemModel {
  return {
    cause: "renderCrash", context: "screen", icon: "alert",
    titleKey: "errors:titleScreen", reasonKey: "errors:reasonRenderCrash", hintKey: "errors:hintRenderCrash", values: {},
    actions: [
      { key: "retry", labelKey: "errors:actionRetry" },
      ...(canGoBack ? [{ key: "back", labelKey: "errors:actionBack" } as const] : []),
    ],
    details: [{ key: "errors:detailMessage", values: { message: cleanMessage(messageOf(error)) } }],
    transient: false, code: "screen/renderCrash", severity: "error", presentation: "screen",
  };
}
