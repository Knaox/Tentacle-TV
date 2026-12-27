/** La règle du serveur (six caractères) dite avant d'envoyer, et la faute de frappe : le reste est à lui. */
const SHORTEST = 6;

export function passwordProblem(next: string, again: string): "short" | "different" | null {
  if (next.length < SHORTEST) return "short";
  return next === again ? null : "different";
}
