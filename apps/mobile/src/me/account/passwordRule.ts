/** La règle du serveur (`shortest` : dite par le moteur, `usePasswordMin`) avant d'envoyer, et la faute de frappe : le reste est à lui. */
export function passwordProblem(next: string, again: string, shortest: number): "short" | "different" | null {
  if (next.length < shortest) return "short";
  return next === again ? null : "different";
}
