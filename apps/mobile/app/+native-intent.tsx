import { store } from "expo-router/build/global-state/router-store";
import { releaseFileImportPath } from "@tentacle-tv/shared/octave/mode";
import { clearTentacleAbove, isOctaveLink } from "@/octave/launch/octaveArrival";
import { sealImportPath } from "@/octave/share/sealedShare";
import { keepWidgetAsk } from "@/octave/widget/widgetLink";
import { quickConnectIntentPath } from "@/quickConnect/quickConnectIntent";

/**
 * Les adresses que le SYSTÈME remet à l'app, avant qu'expo-router ne les route. Deux gestes :
 * - iOS remet un document audio ouvert « dans Tentacle TV » (types de documents de l'app) par son adresse
 *   `file://` — elle devient la route de l'import des sorties (`releaseFileImportPath`) ;
 * - un lien d'OCTAVE reçu app déjà ouverte (partage de Shazam, d'une playlist…) : ce que Tentacle a empilé —
 *   une modale comprise — est fermé d'abord, Octave n'arrive jamais dans sa feuille (`octaveArrival.ts`).
 * - un lien de QR de la connexion rapide (`tentacle://quick-connect#…`) ouvre « Connexion rapide » ; ce qu'il porte reste en mémoire, jamais dans la route.
 * - le lien d'un widget d'Octave (reprendre, lancer une playlist) se retient ; la musique, une fois prête, y répond
 *   (`octave/widget/WidgetHost.tsx`). App ouverte, il ne mène nulle part de lui-même : on reste où l'on est.
 * Ce qu'on partage vers l'app voyage scellé (`sealedShare.ts`) : expo-router le décode trop. Toute autre adresse passe telle quelle.
 */
export function redirectSystemPath({ path, initial }: { path: string; initial: boolean }): string {
  const quickConnect = quickConnectIntentPath(path, initial);
  if (quickConnect) return quickConnect;
  if (keepWidgetAsk(path)) return initial ? "/" : "";
  const next = sealImportPath(releaseFileImportPath(path) ?? path);
  if (!initial && isOctaveLink(next)) {
    try {
      clearTentacleAbove(store.navigationRef as never);
    } catch {
      /* La navigation n'est pas prête : le lien s'ouvre comme avant. */
    }
  }
  return next;
}
