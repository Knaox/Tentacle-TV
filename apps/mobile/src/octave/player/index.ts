/**
 * La musique de l'app (Octave) : ses gestes, sa vue, son écran. Elle vit au moteur et en natif, au-dessus des deux modes —
 * voir `music.ts`. Un écran n'importe que d'ici.
 */
export { canPlayMusic, music, musicPosition, musicView, openMusic, tellMusic, type MusicPosition, type MusicView } from "./music";
export { useMusic, useMusicHere, useMusicKey, useMusicPosition, positionNow } from "./useMusic";
export { LISTENING_PATH, openListening } from "./openListening";
