/**
 * CE QUE LA TV MONTRE d'un code de connexion rapide — la suite des états, module pur.
 *
 * Demandé → affiché → autorisé (l'écran s'en va), refusé (un autre code arrive seul, et l'écran le dit), expiré (il
 * attend un appui) ou en échec (« Réessayer »).
 */

export interface CodeView {
  phase: "loading" | "active" | "expired" | "failed";
  /** Le code affiché en clair. */
  code: string | null;
  /** Le texte du QR code. */
  link: string | null;
  /** Sa durée de vie, en secondes. */
  lifetimeS: number;
  /** Le code d'avant a été refusé sur le téléphone. */
  denied: boolean;
}

export const NO_CODE: CodeView = { phase: "loading", code: null, link: null, lifetimeS: 0, denied: false };

export type CodeEvent =
  /** Un code est demandé : au premier affichage, ou d'un appui (« Générer un nouveau code », « Réessayer »). */
  | { type: "asked" }
  | { type: "shown"; code: string; link: string; lifetimeS: number }
  | { type: "failed" }
  | { type: "elapsed" }
  /** Refusée sur le téléphone : un autre code est déjà demandé. */
  | { type: "denied" };

export function codeViewAfter(view: CodeView, event: CodeEvent): CodeView {
  switch (event.type) {
    case "asked":
      return NO_CODE;
    case "denied":
      return { ...NO_CODE, denied: true };
    case "shown":
      return { phase: "active", code: event.code, link: event.link, lifetimeS: event.lifetimeS, denied: view.denied };
    case "failed":
      return { ...NO_CODE, phase: "failed" };
    case "elapsed":
      // Seul un code affiché expire ; une réponse en retard ne ressort rien.
      return view.phase === "active" ? { ...view, phase: "expired", link: null, denied: false } : view;
  }
}
