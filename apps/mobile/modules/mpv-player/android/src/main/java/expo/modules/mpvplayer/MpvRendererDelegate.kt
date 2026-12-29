// Dérivé de Streamyfin — https://github.com/streamyfin/streamyfin
// (modules/mpv-player/android/src/main/java/expo/modules/mpvplayer/MPVLayerRenderer.kt,
// révision 4faddc5f du 2026-09-12), publié sous Mozilla Public License 2.0. Ce
// fichier reste couvert par la MPL-2.0 (https://mozilla.org/MPL/2.0/) ;
// adaptation Tentacle TV : découpage en extensions, contrat d'événements.
package expo.modules.mpvplayer

/** Ce que le rendu remonte à la vue. Tous les appels arrivent sur le thread principal. */
interface MpvRendererDelegate {
    fun rendererDidLoad(duration: Double, width: Int, height: Int, tracks: List<Map<String, Any>>)
    fun rendererDidUpdateTracks(tracks: List<Map<String, Any>>)
    fun rendererDidUpdatePicture(width: Int, height: Int)
    /** `inputBps` : ce que le flux reçoit, en bits par seconde ; 0 quand la réserve est pleine. */
    fun rendererDidProgress(position: Double, duration: Double, cacheSeconds: Double, inputBps: Double)
    /** L'image est là : la première d'un fichier, ou celle d'un saut. */
    fun rendererDidRestart(position: Double)
    /** mpv s'est arrêté ou a repris sans qu'on le lui demande (le bout du film). */
    fun rendererDidPauseByItself(isPaused: Boolean)
    fun rendererDidChangeBuffering(isBuffering: Boolean)
    /** [born] : faux, le lecteur lui-même n'a pas pu naître ; [message] : ce que mpv a écrit de l'échec. */
    fun rendererDidFail(born: Boolean, message: String?)
    fun rendererDidEnd()
}
