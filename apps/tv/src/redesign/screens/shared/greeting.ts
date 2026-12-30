/** Dix-huit heures : on dit bonsoir. */
const EVENING = 18;
/** Cinq heures : on ne le dit plus. */
const MORNING = 5;

/** « Bonjour Nora » ou « Bonsoir Nora », selon l'heure du téléviseur : la clé de la phrase. */
export function greetingKey(now: Date): "settingsMobile:me.evening" | "settingsMobile:me.morning" {
  const hour = now.getHours();
  return hour >= EVENING || hour < MORNING ? "settingsMobile:me.evening" : "settingsMobile:me.morning";
}
