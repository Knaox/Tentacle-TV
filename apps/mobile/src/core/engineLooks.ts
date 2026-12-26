/**
 * Les couleurs du moteur, branchées au kit une fois au démarrage (`setLookSource`) : il choisit et retient
 * (`appearance.looks`, `appearance.learn`), l'app lui prête les pixels qu'il demande. L'image passe par `expo-image` :
 * son cache et ses formats. Sans moteur, ou s'il refuse, l'écran garde les couleurs qu'il porte.
 */
import { askCore, whenCoreDoorSettled } from "@tentacle-tv/api-client";
import { setLookSource, type LookAsk } from "@/kit";
import { picturePixels } from "./picturePixels";

/** De quoi lire 64 × 64 pixels sans décoder une affiche entière. */
const SIDE = 192;

export function bindEngineLooks(): void {
  setLookSource({
    looks: async (asks: readonly LookAsk[]) => {
      const door = await whenCoreDoorSettled();
      if (!door) return null;
      const reply = await askCore(door, {
        domain: "appearance", type: "looks",
        asks: asks.map(({ place = "page", pictures = [] }) => ({ place, pictures: [...pictures] })),
      });
      return reply.ok ? reply.data : null;
    },
    learn: async (url, pixels) => {
      const door = await whenCoreDoorSettled();
      if (door) await askCore(door, { domain: "appearance", type: "learn", url, pixels, width: 64, height: 64 });
    },
    readPixels: (url) => picturePixels(url, SIDE),
  });
}
