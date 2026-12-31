import { NativeModules, processColor } from "react-native";

/**
 * L'ouverture jouée par le NATIF (Apple TV : `TentacleOpening.m` ; Android TV :
 * `opening/OpeningOverlay.kt`) : elle part avec la fenêtre, avant le JavaScript, et le
 * montage de la première page ne la retient pas. Le JavaScript dit seulement
 * QUAND elle part. Sans ce module (le banc, une app d'avant), ou quand elle ne
 * s'est pas jouée, `OpeningView` la dessine.
 */
interface NativeOpening {
  elapsed(): number;
  wear(ground: unknown, ink: unknown): void;
  leave(fadeMs: number, soundLeadMs: number, soundAheadMs: number, imagesMs: number): Promise<void>;
}

const native = (NativeModules as { TentacleOpening?: NativeOpening }).TentacleOpening ?? null;

export const nativeOpening = {
  /** Depuis combien de ms elle se joue ; `null` : elle ne se joue pas. */
  elapsed(): number | null {
    const ms = native?.elapsed() ?? -1;
    return ms >= 0 ? ms : null;
  },
  /** Le fond et l'encre de la page, pour elle et pour l'ouverture du prochain lancement (le thème se lit trop tard). */
  wear(ground: string, ink: string): void {
    native?.wear(processColor(ground), processColor(ink));
  },
  /**
   * Partir, au plus tôt une fois tout posé. `soundLeadMs` : du début du fichier
   * au « ta » (-1 : en silence) ; `soundAheadMs` : ce que la sortie du son demande
   * d'avance ; `imagesMs` : ce qu'on attend au plus les images encore vides de la
   * page. Résolue une fois la page seule à l'écran.
   */
  leave({ fadeMs, soundLeadMs = -1, soundAheadMs = 0, imagesMs = 0 }: { fadeMs: number; soundLeadMs?: number; soundAheadMs?: number; imagesMs?: number }): Promise<void> {
    return native ? native.leave(fadeMs, soundLeadMs, soundAheadMs, imagesMs).catch(() => undefined) : Promise.resolve();
  },
};
