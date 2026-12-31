import { NativeModules, processColor } from "react-native";

/**
 * L'ouverture jouée par le NATIF (Apple TV, `TentacleOpening.m`) : elle part avec
 * la fenêtre, avant le JavaScript, et le serveur de rendu l'anime — le montage
 * de la première page ne la retient jamais. Le JavaScript dit seulement QUAND
 * elle part. Sans ce module (Android TV, le banc, une app d'avant), ou quand elle
 * ne s'est pas jouée, `OpeningView` la dessine.
 */
interface NativeOpening {
  elapsed(): number;
  wear(ground: unknown, ink: unknown): void;
  leave(fadeMs: number, soundLeadMs: number, imagesMs: number): Promise<void>;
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
   * au « ta » (-1 : en silence) ; `imagesMs` : ce qu'on attend au plus les images
   * encore vides de la page. Résolue une fois la page seule à l'écran.
   */
  leave({ fadeMs, soundLeadMs, imagesMs }: { fadeMs: number; soundLeadMs: number; imagesMs: number }): Promise<void> {
    return native ? native.leave(fadeMs, soundLeadMs, imagesMs).catch(() => undefined) : Promise.resolve();
  },
};
