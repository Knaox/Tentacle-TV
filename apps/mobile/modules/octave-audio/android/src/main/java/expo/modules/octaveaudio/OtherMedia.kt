package expo.modules.octaveaudio

import android.media.AudioAttributes
import android.media.AudioManager
import android.media.AudioPlaybackConfiguration
import android.os.Handler

/**
 * Qui a pris le son « pour un moment » ? Android ne le dit pas : il annonce la même perte pour un appel et pour une
 * vidéo d'Instagram. Mais il liste ce qui sonne en ce moment, avec son USAGE : le temps de la coupure, un son de média
 * ou de jeu venu d'ailleurs veut dire « une autre app joue » ([onMedia]) ; une sonnerie, une voix, une alarme, non.
 *
 * Notre propre son est en pause pendant ce temps : la liste ne porte que ce qui sonne, il n'y est plus après
 * [SETTLE_MS]. Rien n'est écouté hors d'une coupure. Fil principal.
 */
internal class OtherMedia(
    private val audioManager: AudioManager,
    private val handler: Handler,
    private val onMedia: () -> Unit,
) {
    private var watching = false
    private var registered = false
    private val firstLook = Runnable { look(audioManager.activePlaybackConfigurations) }

    private val callback = object : AudioManager.AudioPlaybackCallback() {
        override fun onPlaybackConfigChanged(configs: MutableList<AudioPlaybackConfiguration>?) = look(configs.orEmpty())
    }

    fun watch() {
        if (watching) return
        watching = true
        // Le temps que nos platines, qu'on vient de mettre en pause, quittent la liste.
        handler.postDelayed(firstLook, SETTLE_MS)
    }

    fun stop() {
        if (!watching) return
        watching = false
        handler.removeCallbacks(firstLook)
        if (registered) audioManager.unregisterAudioPlaybackCallback(callback)
        registered = false
    }

    private fun look(configs: List<AudioPlaybackConfiguration>) {
        if (!watching) return
        if (configs.any { it.audioAttributes.usage in MEDIA_USAGES }) {
            stop()
            onMedia()
        } else if (!registered) {
            // Rien encore : prévenu dès que quelque chose se met à sonner.
            registered = true
            audioManager.registerAudioPlaybackCallback(callback, handler)
        }
    }

    private companion object {
        const val SETTLE_MS = 400L
        val MEDIA_USAGES = setOf(AudioAttributes.USAGE_MEDIA, AudioAttributes.USAGE_GAME, AudioAttributes.USAGE_UNKNOWN)
    }
}
