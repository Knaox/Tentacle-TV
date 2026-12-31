/** Le fuseau de l'appareil, tel que le moteur le demande : le décalage d'aujourd'hui, et le changement d'heure s'il approche. */
import type { ZoneSpec } from "@tentacle-tv/core/generated/ZoneSpec";

const HOUR = 3_600_000;
/** La réouverture la plus lointaine que le serveur annonce : huit jours. */
const HORIZON_HOURS = 9 * 24;

export type OffsetAt = (atMs: number) => number;
const systemOffset: OffsetAt = (atMs) => -new Date(atMs).getTimezoneOffset();

export function deviceZone(now: number, offsetAt: OffsetAt = systemOffset): ZoneSpec {
  const offsetMinutes = offsetAt(now);
  const changed = (hours: number) => offsetAt(now + hours * HOUR) !== offsetMinutes;
  if (!changed(HORIZON_HOURS)) return { offsetMinutes, changes: [] };
  let [before, after] = [0, HORIZON_HOURS];
  while (after - before > 1) {
    const middle = Math.floor((before + after) / 2);
    if (changed(middle)) after = middle;
    else before = middle;
  }
  // L'heure change à une heure ronde : la première d'après.
  const at = Math.floor((now + after * HOUR) / HOUR) * HOUR;
  return { offsetMinutes, changes: [{ at, offsetMinutes: offsetAt(at) }] };
}
