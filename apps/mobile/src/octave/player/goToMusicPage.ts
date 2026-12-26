/**
 * Aller à une page d'Octave depuis la musique (son album, sa playlist). « À l'écoute » se referme d'abord : la page se pose
 * sur celles d'Octave, jamais par-dessus lui. Depuis les films, c'est entrer dans Octave, à cette page.
 */
import { router, type Href } from "expo-router";
import { isOctaveMode, setOctaveMode } from "../mode/octaveModeStore";
import { LISTENING_PATH } from "./openListening";

/** L'adresse montrée, dite par `MusicHost` ; sous « À l'écoute », celle d'où on l'a ouvert. */
const shown = { listening: false, page: "" };

export function noteMusicPath(path: string): void {
  shown.listening = path === LISTENING_PATH;
  if (!shown.listening) shown.page = decodeURIComponent(path);
}

export function goToMusicPage(path: string): void {
  const inside = isOctaveMode();
  if (shown.listening) router.back();
  // Déjà sur cette page : la retrouver suffit, sans l'empiler une seconde fois.
  if (inside && decodeURIComponent(path) === shown.page) return;
  requestAnimationFrame(() => {
    if (inside) router.push(path as Href);
    else {
      setOctaveMode(true);
      router.replace(path as Href);
    }
  });
}
