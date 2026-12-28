// Le son d'Octave sur le mobile — mpv (MPVKit) sur iOS, Media3 sur Android. Le moteur Tentacle (`core/`) le mène en natif,
// JavaScript endormi ou non : lecture en arrière-plan, écran verrouillé, enchaînement sans blanc, transition douce. Ici, ce
// que la page a encore à lui demander. Voir README.md.
export { attachOctaveAudio, isOctaveAudioAvailable, octaveAudioDebug, octaveAudioLevel, octaveWidget, onOctavePosition, type OctavePositionEvent, type WidgetPlaylist } from "./src/OctaveAudioModule";
