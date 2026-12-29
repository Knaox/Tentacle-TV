/** « Bonsoir » plutôt que « bonjour » : de 18 h à 5 h, à l'heure de l'appareil. */
export function isEvening(now = new Date()): boolean {
  const hour = now.getHours();
  return hour >= 18 || hour < 5;
}
